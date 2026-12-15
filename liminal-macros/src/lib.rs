use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Data, DeriveInput, Fields};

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
        #[derive(Clone)]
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

            fn view(committed: &Self, draft: &Self) -> Self::View {
                #view_name {
                    #(#names: ::liminal::Tracked::new(draft.#names.clone(), committed.#names != draft.#names),)*
                }
            }
        }
    };

    expanded.into()
}
