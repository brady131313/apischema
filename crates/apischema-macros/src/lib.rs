use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{ItemFn, ReturnType, Type, parse_macro_input};

#[proc_macro_attribute]
pub fn apischema(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(item as ItemFn);
    let fn_name = &input_fn.sig.ident;
    let fn_name_str = fn_name.to_string();

    let mut query_schema = quote! { None };
    let mut path_schema = quote! { None };
    let mut body_schema = quote! { None };
    let mut response_schema = quote! { panic!("No reponse schema!") };

    if let ReturnType::Type(_, ty) = &input_fn.sig.output {
        if let Type::Path(_) = &**ty {
            let resp_fn_name = format_ident!("__{fn_name}_resp_schema");
            response_schema = quote! {
                fn #resp_fn_name() -> schemars::Schema {
                    schemars::schema_for!(<#ty as apischema_core::HandlerSchemaExtractor>::Inner)
                }
                #resp_fn_name
            }
        }
    };

    let expanded = quote! {
        #input_fn

        inventory::submit! {
            apischema_core::EndpointMeta {
                name: #fn_name_str,
                query: #query_schema,
                path: #path_schema,
                body: #body_schema,
                response: #response_schema,
            }
        }
    };

    expanded.into()
}
