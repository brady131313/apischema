use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    FnArg, ItemFn, LitStr, ReturnType, Token, Type, TypePath,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

#[derive(Default)]
struct ApischemaConfig {
    name: Option<String>,
    response_schema: Option<Type>,
    path_schema: Option<Type>,
    query_schema: Option<Type>,
    body_schema: Option<Type>,
}

fn extract_param_ident_or_fallback(pat: &syn::Pat, index: usize) -> syn::Ident {
    match pat {
        syn::Pat::Ident(pat_ident) => pat_ident.ident.clone(),
        syn::Pat::TupleStruct(tuple_struct) => {
            // Try to extract identifier from first element
            if let Some(first_elem) = tuple_struct.elems.first()
                && let syn::Pat::Ident(pat_ident) = first_elem
            {
                return pat_ident.ident.clone();
            }
            // Fallback to param_index
            format_ident!("param_{}", index)
        }
        _ => {
            // Fallback for other pattern types
            format_ident!("param_{}", index)
        }
    }
}

impl Parse for ApischemaConfig {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut config = ApischemaConfig::default();

        while !input.is_empty() {
            let ident: syn::Ident = input.parse()?;
            let _: Token![=] = input.parse()?;

            match ident.to_string().as_str() {
                "name" => {
                    let lit: LitStr = input.parse()?;
                    config.name = Some(lit.value());
                }
                "response_schema" => {
                    let ty: Type = input.parse()?;
                    config.response_schema = Some(ty);
                }
                "path_schema" => {
                    let ty: Type = input.parse()?;
                    config.path_schema = Some(ty);
                }
                "query_schema" => {
                    let ty: Type = input.parse()?;
                    config.query_schema = Some(ty);
                }
                "body_schema" => {
                    let ty: Type = input.parse()?;
                    config.body_schema = Some(ty);
                }
                _ => {
                    return Err(syn::Error::new_spanned(
                        ident,
                        "unknown apischema configuration option",
                    ));
                }
            }

            if !input.is_empty() {
                let _: Token![,] = input.parse()?;
            }
        }

        Ok(config)
    }
}

#[proc_macro_attribute]
pub fn apischema(attr: TokenStream, item: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(item as ItemFn);
    let fn_name = &input_fn.sig.ident;

    let config = if attr.is_empty() {
        ApischemaConfig::default()
    } else {
        match syn::parse::<ApischemaConfig>(attr) {
            Ok(config) => config,
            Err(err) => return err.to_compile_error().into(),
        }
    };

    let endpoint_name = config.name.unwrap_or_else(|| fn_name.to_string());

    let mut param_schema_fns = vec![];
    let mut param_meta = vec![];

    for (index, arg) in input_fn.sig.inputs.iter().enumerate() {
        if let FnArg::Typed(pat_type) = arg
            && let Type::Path(TypePath { .. }) = &*pat_type.ty
        {
            let ty = &pat_type.ty;
            let param_ident = extract_param_ident_or_fallback(&pat_type.pat, index);
            let param_name = param_ident.to_string();

            let schema_fn_name = format_ident!("__{fn_name}_param_{index}_schema");

            // Generate match arms for each parameter type
            let path_arm = if let Some(path_schema) = &config.path_schema {
                quote! { ::apischema::schemars::schema_for!(#path_schema) }
            } else {
                quote! { ::apischema::schemars::schema_for!(<#ty as ::apischema::HandlerSchemaExtractor>::Inner) }
            };

            let query_arm = if let Some(query_schema) = &config.query_schema {
                quote! { ::apischema::schemars::schema_for!(#query_schema) }
            } else {
                quote! { ::apischema::schemars::schema_for!(<#ty as ::apischema::HandlerSchemaExtractor>::Inner) }
            };

            let body_arm = if let Some(body_schema) = &config.body_schema {
                quote! { ::apischema::schemars::schema_for!(#body_schema) }
            } else {
                quote! { ::apischema::schemars::schema_for!(<#ty as ::apischema::HandlerSchemaExtractor>::Inner) }
            };

            // Generate a concrete function that dispatches based on KIND
            let schema_fn = quote! {
                fn #schema_fn_name() -> ::apischema::schemars::Schema {
                    match <#ty as ::apischema::HandlerSchemaExtractor>::KIND {
                        ::apischema::HandlerParamKind::Path => #path_arm,
                        ::apischema::HandlerParamKind::Query => #query_arm,
                        ::apischema::HandlerParamKind::Body => #body_arm,
                    }
                }
            };
            param_schema_fns.push(schema_fn);

            let param_init = quote! {
                ::apischema::HandlerParam {
                    name: #param_name,
                    kind: <#ty as ::apischema::HandlerSchemaExtractor>::KIND,
                    schema: #schema_fn_name,
                }
            };
            param_meta.push(param_init);
        }
    }

    let response_schema_fn = format_ident!("__{fn_name}_resp_schema");
    let response_schema = if let Some(custom_response_schema) = &config.response_schema {
        quote! {
            fn #response_schema_fn() -> ::apischema::schemars::Schema {
                ::apischema::schemars::schema_for!(#custom_response_schema)
            }
        }
    } else if let ReturnType::Type(_, ty) = &input_fn.sig.output {
        if let Type::Path(_) = &**ty {
            quote! {
                fn #response_schema_fn() -> ::apischema::schemars::Schema {
                    ::apischema::schemars::schema_for!(<#ty as ::apischema::HandlerResponseSchemaExtractor>::Inner)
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
                name: #endpoint_name,
                params: &[#(#param_meta),*],
                response: #response_schema_fn,
            }
        }
    };

    expanded.into()
}
