use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, parse_quote, Block, Data, DeriveInput, Expr, Fields, Stmt};
use syn::visit_mut::VisitMut;

struct ModelAssignmentRewriter;

impl VisitMut for ModelAssignmentRewriter {
    fn visit_expr_mut(&mut self, expression: &mut Expr) {
        if let Expr::Assign(assign) = expression {
            if let Expr::Field(field) = &*assign.left {
                if let Expr::Path(base) = &*field.base {
                    if base.path.is_ident("model") {
                        let member = field.member.clone();
                        let value = assign.right.clone();
                        *expression = parse_quote! {
                            model.#member.update(|value| *value = #value)
                        };
                        return;
                    }
                }
            }
        }
        syn::visit_mut::visit_expr_mut(self, expression);
    }
}

fn rewrite_assignments(statements: &[Stmt]) -> Vec<Stmt> {
    let mut statements = statements.to_vec();
    for statement in &mut statements {
        ModelAssignmentRewriter.visit_stmt_mut(statement);
    }
    statements
}

struct HasAwait(bool);

impl<'ast> syn::visit::Visit<'ast> for HasAwait {
    fn visit_expr_await(&mut self, _: &'ast syn::ExprAwait) {
        self.0 = true;
    }
}

fn has_await(statement: &syn::Stmt) -> bool {
    let mut visitor = HasAwait(false);
    syn::visit::Visit::visit_stmt(&mut visitor, statement);
    visitor.0
}

/// Build an async action whose synchronous sections are each one transaction.
///
/// The generated closure receives its store from `Store::action`, so callers do
/// not have to clone or pass the store through the action body.
fn expand(input: TokenStream, boxed: bool) -> TokenStream {
    let input: proc_macro2::TokenStream = input.into();
    let (_store, body) = if let Ok(parsed) = syn::parse2::<ExprComma>(input.clone()) {
        (Some(parsed.expr), parsed.rest)
    } else {
        (None, input)
    };
    let block: Block = syn::parse2(quote!({ #body }))
        .expect("liminal::action! expects a Rust block of statements");
    let mut sections: Vec<Vec<syn::Stmt>> = vec![Vec::new()];
    let mut awaits = Vec::new();

    for statement in block.stmts {
        if has_await(&statement) {
            awaits.push(statement);
            sections.push(Vec::new());
        } else if let Some(section) = sections.last_mut() {
            section.push(statement);
        }
    }

    let mut body = proc_macro2::TokenStream::new();
    for (index, section) in sections.iter().enumerate() {
        if !section.is_empty() {
            let section = rewrite_assignments(section);
            let produce = if awaits.get(index).is_some() {
                quote! { store.produce(|model| { #(#section)* }) }
            } else {
                quote! { store.produce_without_refresh(|model| { #(#section)* }) }
            };
            body.extend(quote! {
                let transaction = #produce;
                transactions.push(transaction);
            });
        }
        if let Some(await_statement) = awaits.get(index) {
            body.extend(quote! { #await_statement });
        }
    }

    let expanded = if boxed {
        quote! {
            ::liminal::ActionBody::<_>::from(Box::new(move |store, _| Box::pin(async move {
                let mut transactions = Vec::new();
                #body
                store.commit_transactions(transactions);
            })))
        }
    } else {
        quote! {
            move |store, _| async move {
                let mut transactions = Vec::new();
                #body
                store.commit_transactions(transactions);
            }
        }
    };

    expanded.into()
}

#[proc_macro]
pub fn action(input: TokenStream) -> TokenStream {
    expand(input, false)
}

#[proc_macro]
pub fn routine(input: TokenStream) -> TokenStream {
    expand(input, true)
}

struct ExprComma {
    expr: Expr,
    rest: proc_macro2::TokenStream,
}

impl syn::parse::Parse for ExprComma {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let expr = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        Ok(Self {
            expr,
            rest: input.parse()?,
        })
    }
}

#[proc_macro_derive(Liminal)]
pub fn derive_liminal(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let view_name = format_ident!("{}View", name);
    let draft_name = format_ident!("{}Draft", name);

    let fields = match input.data {
        Data::Struct(data) => match data.fields {
            Fields::Named(fields) => fields.named,
            _ => panic!("Liminal requires a struct with named fields"),
        },
        _ => panic!("Liminal requires a struct with named fields"),
    };

    let names: Vec<_> = fields
        .iter()
        .map(|field| field.ident.as_ref().unwrap())
        .collect();
    let types: Vec<_> = fields.iter().map(|field| &field.ty).collect();

    let expanded = quote! {
        #[derive(Clone, Copy)]
        pub struct #view_name {
            #(pub #names: ::liminal::Tracked<#types>,)*
        }

        #[derive(Clone)]
        pub struct #draft_name {
            #(pub #names: ::liminal::DraftField<#types>,)*
        }

        impl ::liminal::LiminalModel for #name {
            type View = #view_name;
            type Draft = #draft_name;

            fn draft(&self) -> Self::Draft {
                #draft_name {
                    #(#names: ::liminal::DraftField::new(self.#names.clone()),)*
                }
            }

            fn finish(draft: Self::Draft) -> Self {
                #name {
                    #(#names: draft.#names.into_value(),)*
                }
            }

            fn has_pending(draft: &Self::Draft) -> bool {
                false #(|| draft.#names.is_pending())*
            }

            fn view(committed: &Self, draft: &Self) -> Self::View {
                #view_name {
                    #(#names: ::liminal::Tracked::new(draft.#names.clone(), committed.#names != draft.#names),)*
                }
            }

            fn update_view(view: &Self::View, committed: &Self, draft: &Self) {
                #(view.#names.update(draft.#names.clone(), committed.#names != draft.#names);)*
            }
        }
    };

    expanded.into()
}
