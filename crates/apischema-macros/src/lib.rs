use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, ItemFn, ReturnType, Type, TypePath, parse_macro_input};

#[proc_macro_attribute]
pub fn apischema(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(item as ItemFn);
    let fn_name = &input_fn.sig.ident;
    let fn_name_str = fn_name.to_string();

    let mut param_schema_fns = vec![];
    let mut param_meta = vec![];

    for arg in &input_fn.sig.inputs {
        if let FnArg::Typed(pat_type) = arg {
            if let Type::Path(TypePath { .. }) = &*pat_type.ty {
                let ty = &pat_type.ty;

                let pat_ident = match &*pat_type.pat {
                    syn::Pat::Ident(pat_ident) => &pat_ident.ident,
                    // syn::Pat::TupleStruct(tuple_struct) => match tuple_struct.elems.first() {
                    //     Some(elem) => elem.,
                    //     _ => continue,
                    // },
                    _ => continue,
                };

                let schema_fn_name = format_ident!("__{fn_name}_{pat_ident}_schema");

                let schema_fn = quote! {
                    fn #schema_fn_name() -> ::apischema::schemars::Schema {
                        ::apischema::schemars::schema_for!(<#ty as ::apischema::HandlerSchemaExtractor>::Inner)
                    }
                };
                param_schema_fns.push(schema_fn);

                let param_init = quote! {
                    ::apischema::HandlerParam {
                        name: stringify!(#pat_ident),
                        kind: <#ty as ::apischema::HandlerSchemaExtractor>::KIND,
                        schema: #schema_fn_name,
                    }
                };
                param_meta.push(param_init);
            }
        }
    }

    let response_schema_fn = format_ident!("__{fn_name}_resp_schema");
    let response_schema = if let ReturnType::Type(_, ty) = &input_fn.sig.output {
        if let Type::Path(_) = &**ty {
            quote! {
                fn #response_schema_fn() -> ::apischema::schemars::Schema {
                    ::apischema::schemars::schema_for!(<#ty as ::apischema::HandlerSchemaExtractor>::Inner)
                }
            }
        } else {
            return syn::Error::new_spanned(
                fn_name,
                "Response must be a type implementing HandlerSchemaExtractor",
            )
            .to_compile_error()
            .into();
        }
    } else {
        return syn::Error::new_spanned(
            fn_name,
            "Handler must have a return type implementing HandlerSchemaExtractor",
        )
        .to_compile_error()
        .into();
    };

    let expanded = quote! {
        #input_fn

        #(#param_schema_fns)*

        #response_schema

        ::apischema::inventory::submit! {
            ::apischema::EndpointMeta {
                name: #fn_name_str,
                params: vec![#(#param_meta),*],
                response: #response_schema_fn,
            }
        }
    };

    expanded.into()
}
