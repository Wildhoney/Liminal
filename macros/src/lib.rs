use proc_macro::TokenStream;
use quote::{format_ident, quote, ToTokens};
use syn::visit_mut::VisitMut;
use syn::{
    parse_macro_input, parse_quote, Block, Data, DeriveInput, Expr, Fields, Ident, ItemStruct, Stmt,
};

struct ModelAssignmentRewriter;

impl VisitMut for ModelAssignmentRewriter {
    fn visit_expr_mut(&mut self, expression: &mut Expr) {
        if let Expr::MethodCall(call) = expression {
            if call.method == "update" && call.args.len() == 2 {
                if let Expr::Field(field) = &*call.receiver {
                    if let Expr::Path(base) = &*field.base {
                        if base.path.is_ident("model") {
                            let member = field.member.clone();
                            let value = call.args.first().cloned().unwrap();
                            let predicate = call.args.iter().nth(1).cloned().unwrap();
                            *expression = parse_quote! {
                                model.#member.update_where(#value, #predicate)
                            };
                            return;
                        }
                    }
                }
            }
        }
        if let Expr::Macro(expression_macro) = expression {
            if expression_macro
                .mac
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "read")
            {
                if let Ok(value) = syn::parse2::<Expr>(expression_macro.mac.tokens.clone()) {
                    *expression = parse_quote!((#value).get());
                    return;
                }
            }
        }
        if let Expr::Assign(assign) = expression {
            if let Expr::Field(field) = &*assign.left {
                if let Expr::Path(base) = &*field.base {
                    if base.path.is_ident("model") {
                        let member = field.member.clone();
                        let mut value = assign.right.clone();
                        self.visit_expr_mut(&mut value);
                        *expression = parse_quote! {
                            model.#member.assign(#value)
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

struct UsesIdent<'a> {
    ident: &'a Ident,
    found: bool,
}

impl<'ast> syn::visit::Visit<'ast> for UsesIdent<'_> {
    fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
        if path.path.is_ident(self.ident) {
            self.found = true;
        }
        syn::visit::visit_expr_path(self, path);
    }
}

fn uses_ident(statement: &Stmt, ident: &Ident) -> bool {
    let mut visitor = UsesIdent {
        ident,
        found: false,
    };
    syn::visit::Visit::visit_stmt(&mut visitor, statement);
    visitor.found || tokens_use_ident(statement.to_token_stream(), ident)
}

fn tokens_use_ident(tokens: proc_macro2::TokenStream, ident: &Ident) -> bool {
    tokens.into_iter().any(|token| match token {
        proc_macro2::TokenTree::Ident(candidate) => candidate == *ident,
        proc_macro2::TokenTree::Group(group) => tokens_use_ident(group.stream(), ident),
        _ => false,
    })
}

/// Build an async action whose synchronous sections are each one transaction.
///
/// The generated closure receives its store from `Store::action`, so callers do
/// not have to clone or pass the store through the action body.
fn expand(input: TokenStream) -> TokenStream {
    let input: proc_macro2::TokenStream = input.into();
    let parsed = syn::parse2::<RoutineInput>(input).expect("liminal::routine! expects a block");
    let (argument, body) = (parsed.argument, parsed.body);
    let block: Block = syn::parse2(body.clone())
        .or_else(|_| syn::parse2(quote!({ #body })))
        .expect("liminal::routine! expects a Rust block of statements");
    let statements = block.stmts;
    let first_await = statements.iter().position(has_await);
    let mut hoisted = Vec::new();
    let mut hoisted_indices = Vec::new();

    if let Some(first_await) = first_await {
        for (index, statement) in statements.iter().enumerate().take(first_await) {
            let Some(local) = (match statement {
                Stmt::Local(local) => Some(local),
                _ => None,
            }) else {
                continue;
            };
            let syn::Pat::Ident(pattern) = &local.pat else {
                continue;
            };
            let redeclared = statements.iter().skip(index + 1).any(|candidate| {
                if let Stmt::Local(local) = candidate {
                    if let syn::Pat::Ident(candidate_pattern) = &local.pat {
                        return candidate_pattern.ident == pattern.ident;
                    }
                }
                false
            });
            let used_after_await = statements
                .iter()
                .skip(first_await + 1)
                .any(|candidate| uses_ident(candidate, &pattern.ident));
            if used_after_await && !redeclared {
                hoisted.push(statement.clone());
                hoisted_indices.push(index);
            }
        }
    }

    let mut sections: Vec<Vec<syn::Stmt>> = vec![Vec::new()];
    let mut awaits = Vec::new();

    for (index, statement) in statements.into_iter().enumerate() {
        if hoisted_indices.contains(&index) {
            continue;
        }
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
                quote! { store.produce_for(process, |model| { #(#section)* }) }
            } else {
                quote! { store.produce_for_without_refresh(process, |model| { #(#section)* }) }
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

    let expanded = quote! {
        ::liminal::ActionBody::<_>::from(Box::new(move |store, argument| {
            let #argument = argument;
            Box::pin(async move {
            #(#hoisted)*
            let mut transactions = Vec::new();
            let process = store.process();
            #body
            store.commit_transactions(transactions);
            })
        }))
    };

    expanded.into()
}

#[proc_macro]
/// Expands a segmented asynchronous Liminal action.
pub fn routine(input: TokenStream) -> TokenStream {
    expand(input)
}

struct RoutineInput {
    argument: Ident,
    body: proc_macro2::TokenStream,
}

impl syn::parse::Parse for RoutineInput {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        if input.peek(syn::Token![|]) {
            input.parse::<syn::Token![|]>()?;
            let argument = input.parse()?;
            input.parse::<syn::Token![|]>()?;
            Ok(Self {
                argument,
                body: input.parse()?,
            })
        } else {
            Ok(Self {
                argument: Ident::new("_argument", proc_macro2::Span::call_site()),
                body: input.parse()?,
            })
        }
    }
}

#[proc_macro_derive(Store)]
/// Derives the reactive view and draft machinery for a model struct.
pub fn derive_store(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let view_name = format_ident!("{}View", name);
    let draft_name = format_ident!("{}Draft", name);

    let fields = match input.data {
        Data::Struct(data) => match data.fields {
            Fields::Named(fields) => fields.named,
            _ => panic!("Store requires a struct with named fields"),
        },
        _ => panic!("Store requires a struct with named fields"),
    };

    let names: Vec<_> = fields
        .iter()
        .map(|field| field.ident.as_ref().unwrap())
        .collect();
    let types: Vec<_> = fields.iter().map(|field| &field.ty).collect();
    let rebase_fields = fields.iter().filter_map(|field| {
        let name = field.ident.as_ref()?;
        let syn::Type::Path(path) = &field.ty else {
            return None;
        };
        let segment = path.path.segments.last()?;
        (segment.ident == "IndexSet").then(|| {
            quote! {
                ::liminal::rebase_index_set(&committed.#name, &mut pending.#name);
            }
        })
    });
    let pending_fields = fields.iter().map(|field| {
        let name = field.ident.as_ref().unwrap();
        let is_collection = match &field.ty {
            syn::Type::Path(path) => path
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "IndexSet" || segment.ident == "Vec"),
            _ => false,
        };
        if is_collection {
            quote! {
                draft.#name.is_pending()
                    || draft.#name.get().iter().any(|item| {
                        ::liminal::LiminalItem::is_pending(item)
                    })
            }
        } else {
            quote! { draft.#name.is_pending() }
        }
    });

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
                false #(|| #pending_fields)*
            }

            fn view(committed: &Self, draft: &Self) -> Self::View {
                #view_name {
                    #(#names: ::liminal::Tracked::new(draft.#names.clone(), committed.#names != draft.#names),)*
                }
            }

            fn update_view(view: &Self::View, committed: &Self, draft: &Self) {
                #(view.#names.update(draft.#names.clone(), committed.#names != draft.#names);)*
            }

            fn rebase_pending(committed: &Self, pending: &mut Self) {
                #(#rebase_fields)*
            }
        }
    };

    expanded.into()
}

#[proc_macro_attribute]
/// Adds hidden operation metadata and item helpers to a collection entity.
pub fn entity(_attr: TokenStream, input: TokenStream) -> TokenStream {
    let mut item = parse_macro_input!(input as ItemStruct);
    let name = item.ident.clone();
    let (names, types) = match &item.fields {
        Fields::Named(fields) => (
            fields
                .named
                .iter()
                .map(|field| field.ident.clone().unwrap())
                .collect::<Vec<_>>(),
            fields
                .named
                .iter()
                .map(|field| field.ty.clone())
                .collect::<Vec<_>>(),
        ),
        _ => {
            return syn::Error::new_spanned(item, "liminal::entity requires named fields")
                .to_compile_error()
                .into()
        }
    };
    if let Fields::Named(fields) = &mut item.fields {
        fields.named.push(parse_quote! {
            #[doc(hidden)]
            pub __liminal_operations: ::liminal::OperationSet
        });
    }
    quote! {
        #item
        impl #name {
            #[doc(hidden)]
            pub fn new(#(#names: #types),*) -> Self {
                Self {
                    #(#names),*,
                    __liminal_operations: ::liminal::OperationSet::new(),
                }
            }
        }
        impl ::liminal::LiminalItem for #name {
            fn with_operation(mut self, operation: ::liminal::Op) -> Self {
                self.__liminal_operations.insert(operation);
                self
            }
            fn has_operation(&self, operation: ::liminal::Op) -> bool {
                self.__liminal_operations.contains(operation)
            }
            fn without_operations(mut self) -> Self {
                self.__liminal_operations = ::liminal::OperationSet::new();
                self
            }
        }
    }
    .into()
}

/// Backwards-compatible name for `#[liminal::entity]`.
#[proc_macro_attribute]
/// Backwards-compatible alias for [`entity`].
pub fn item(attr: TokenStream, input: TokenStream) -> TokenStream {
    entity(attr, input)
}
