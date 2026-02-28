//! Derive macro for envconfig.
//!
//! This crate provides the `#[derive(EnvConfig)]` macro for automatically
//! implementing environment configuration parsing.
//!
//! See the main `envconfig` crate for usage documentation.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{
    parse_macro_input, Attribute, Data, DeriveInput, Expr, ExprLit, Field, Fields, Lit, Meta,
};

/// Derive macro for implementing `FromEnv` trait.
///
/// # Attributes
///
/// - `#[envconfig(name = "ENV_VAR")]` - Set the environment variable name
/// - `#[envconfig(default = "value")]` - Set a default value
/// - `#[envconfig(optional)]` - Mark field as optional (must be Option<T>)
/// - `#[envconfig(secret)]` - Mark as secret (masked in Debug output)
/// - `#[envconfig(nested)]` - Mark as nested configuration struct
/// - `#[envconfig(skip)]` - Skip this field (must have Default)
/// - `#[envconfig(prefix = "PREFIX_")]` - Add prefix to env var name
///
/// # Example
///
/// ```ignore
/// use envconfig::EnvConfig;
///
/// #[derive(EnvConfig)]
/// struct Config {
///     #[envconfig(name = "DATABASE_URL")]
///     database_url: String,
///
///     #[envconfig(default = "8080")]
///     port: u16,
///
///     #[envconfig(secret)]
///     api_key: String,
///
///     #[envconfig(optional)]
///     debug: Option<bool>,
/// }
/// ```
#[proc_macro_derive(EnvConfig, attributes(envconfig))]
pub fn derive_env_config(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    match impl_env_config(&input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn impl_env_config(input: &DeriveInput) -> Result<TokenStream2, syn::Error> {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return Err(syn::Error::new_spanned(
                    input,
                    "EnvConfig can only be derived for structs with named fields",
                ))
            }
        },
        _ => {
            return Err(syn::Error::new_spanned(
                input,
                "EnvConfig can only be derived for structs",
            ))
        }
    };

    // Parse struct-level attributes for prefix
    let struct_prefix = get_struct_prefix(&input.attrs)?;

    // Generate field initialization code
    let field_inits: Vec<TokenStream2> = fields
        .iter()
        .map(|f| generate_field_init(f, &struct_prefix))
        .collect::<Result<Vec<_>, _>>()?;

    // Generate field descriptors
    let field_descriptors: Vec<TokenStream2> = fields
        .iter()
        .filter_map(|f| generate_field_descriptor(f, &struct_prefix).transpose())
        .collect::<Result<Vec<_>, _>>()?;

    let expanded = quote! {
        impl #impl_generics ::envconfig::FromEnv for #name #ty_generics #where_clause {
            fn init() -> ::std::result::Result<Self, ::envconfig::Error> {
                Self::init_with_options(::envconfig::LoadOptions::default())
            }

            fn init_with_env(env: &str) -> ::std::result::Result<Self, ::envconfig::Error> {
                Self::init_with_options(
                    ::envconfig::LoadOptions::default().with_environment(env)
                )
            }

            fn init_from_path(path: impl AsRef<::std::path::Path>) -> ::std::result::Result<Self, ::envconfig::Error> {
                Self::init_with_options(
                    ::envconfig::LoadOptions::default().with_directory(path)
                )
            }

            fn init_with_options(options: ::envconfig::LoadOptions) -> ::std::result::Result<Self, ::envconfig::Error> {
                let loader = ::envconfig::EnvLoader::load_with_options(options)?;
                Self::init_from_loader(&loader)
            }

            fn init_from_hashmap(map: &::std::collections::HashMap<String, String>) -> ::std::result::Result<Self, ::envconfig::Error> {
                Self::init_with_options(
                    ::envconfig::LoadOptions::default().with_hashmap(map.clone())
                )
            }

            fn init_from_loader(loader: &::envconfig::EnvLoader) -> ::std::result::Result<Self, ::envconfig::Error> {
                Ok(Self {
                    #(#field_inits,)*
                })
            }

            fn describe() -> ::std::vec::Vec<::envconfig::FieldDescriptor> {
                vec![
                    #(#field_descriptors,)*
                ]
            }
        }
    };

    Ok(expanded)
}

/// Get struct-level prefix attribute
fn get_struct_prefix(attrs: &[Attribute]) -> Result<Option<String>, syn::Error> {
    for attr in attrs {
        if attr.path().is_ident("envconfig") {
            let nested = attr.parse_args_with(
                syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated,
            )?;

            for meta in nested {
                if let Meta::NameValue(nv) = meta {
                    if nv.path.is_ident("prefix") {
                        if let Some(s) = get_lit_str(&nv.value) {
                            return Ok(Some(s));
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}

/// Helper to extract string literal from an expression
fn get_lit_str(expr: &Expr) -> Option<String> {
    if let Expr::Lit(ExprLit {
        lit: Lit::Str(s), ..
    }) = expr
    {
        Some(s.value())
    } else {
        None
    }
}

/// Parsed field attributes
#[derive(Default)]
struct FieldAttrs {
    env_name: Option<String>,
    default: Option<String>,
    optional: bool,
    secret: bool,
    nested: bool,
    skip: bool,
    prefix: Option<String>,
}

fn parse_field_attrs(attrs: &[Attribute]) -> Result<FieldAttrs, syn::Error> {
    let mut result = FieldAttrs::default();

    for attr in attrs {
        if !attr.path().is_ident("envconfig") {
            continue;
        }

        let nested = attr.parse_args_with(
            syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated,
        )?;

        for meta in nested {
            match meta {
                Meta::NameValue(nv) => {
                    if nv.path.is_ident("name") {
                        if let Some(s) = get_lit_str(&nv.value) {
                            result.env_name = Some(s);
                        }
                    } else if nv.path.is_ident("default") {
                        if let Some(s) = get_lit_str(&nv.value) {
                            result.default = Some(s);
                        }
                    } else if nv.path.is_ident("prefix") {
                        if let Some(s) = get_lit_str(&nv.value) {
                            result.prefix = Some(s);
                        }
                    }
                }
                Meta::Path(path) => {
                    if path.is_ident("optional") {
                        result.optional = true;
                    } else if path.is_ident("secret") {
                        result.secret = true;
                    } else if path.is_ident("nested") {
                        result.nested = true;
                    } else if path.is_ident("skip") {
                        result.skip = true;
                    }
                }
                _ => {}
            }
        }
    }

    Ok(result)
}

fn generate_field_init(
    field: &Field,
    struct_prefix: &Option<String>,
) -> Result<TokenStream2, syn::Error> {
    let field_name = field.ident.as_ref().unwrap();
    let field_type = &field.ty;
    let attrs = parse_field_attrs(&field.attrs)?;

    // Handle skip
    if attrs.skip {
        return Ok(quote! {
            #field_name: ::std::default::Default::default()
        });
    }

    // Handle nested
    if attrs.nested {
        return Ok(quote! {
            #field_name: <#field_type as ::envconfig::FromEnv>::init_from_loader(&loader)?
        });
    }

    // Determine environment variable name
    let prefix = attrs.prefix.as_ref().or(struct_prefix.as_ref());
    let env_name = if let Some(name) = &attrs.env_name {
        if let Some(p) = prefix {
            format!("{}{}", p, name)
        } else {
            name.clone()
        }
    } else {
        let base_name = field_name.to_string().to_uppercase();
        if let Some(p) = prefix {
            format!("{}{}", p, base_name)
        } else {
            base_name
        }
    };

    let field_name_str = field_name.to_string();
    let type_name = quote!(#field_type).to_string();

    // Generate initialization code based on attributes
    if attrs.optional {
        Ok(quote! {
            #field_name: {
                match loader.get(#env_name) {
                    Some(val) if !val.is_empty() => {
                        <#field_type as ::envconfig::ValueParser>::parse_env_value(
                            &val,
                            #env_name,
                            #field_name_str,
                        )?
                    }
                    _ => None,
                }
            }
        })
    } else if let Some(default_val) = &attrs.default {
        Ok(quote! {
            #field_name: {
                let val = loader.get(#env_name).unwrap_or_else(|| #default_val.to_string());
                <#field_type as ::envconfig::ValueParser>::parse_env_value(
                    &val,
                    #env_name,
                    #field_name_str,
                )?
            }
        })
    } else {
        Ok(quote! {
            #field_name: {
                let val = loader.get(#env_name).ok_or_else(|| {
                    ::envconfig::Error::missing_field(#env_name, #field_name_str, #type_name)
                })?;
                <#field_type as ::envconfig::ValueParser>::parse_env_value(
                    &val,
                    #env_name,
                    #field_name_str,
                )?
            }
        })
    }
}

fn generate_field_descriptor(
    field: &Field,
    struct_prefix: &Option<String>,
) -> Result<Option<TokenStream2>, syn::Error> {
    let field_name = field.ident.as_ref().unwrap();
    let field_type = &field.ty;
    let attrs = parse_field_attrs(&field.attrs)?;

    if attrs.skip || attrs.nested {
        return Ok(None);
    }

    // Get env name
    let prefix = attrs.prefix.as_ref().or(struct_prefix.as_ref());
    let env_name = if let Some(name) = &attrs.env_name {
        if let Some(p) = prefix {
            format!("{}{}", p, name)
        } else {
            name.clone()
        }
    } else {
        let base_name = field_name.to_string().to_uppercase();
        if let Some(p) = prefix {
            format!("{}{}", p, base_name)
        } else {
            base_name
        }
    };

    let field_name_str = field_name.to_string();
    let type_name = quote!(#field_type).to_string().replace(' ', "");

    // Extract doc comment
    let doc_comment = extract_doc_comment(&field.attrs);

    let mut descriptor = quote! {
        ::envconfig::FieldDescriptor::new(#env_name, #field_name_str, #type_name)
    };

    if let Some(doc) = doc_comment {
        descriptor = quote! {
            #descriptor.with_description(#doc)
        };
    }

    if let Some(default) = &attrs.default {
        descriptor = quote! {
            #descriptor.with_default(#default)
        };
    }

    if attrs.optional {
        descriptor = quote! {
            #descriptor.as_optional()
        };
    }

    if attrs.secret {
        descriptor = quote! {
            #descriptor.as_secret()
        };
    }

    Ok(Some(descriptor))
}

fn extract_doc_comment(attrs: &[Attribute]) -> Option<String> {
    let mut docs = Vec::new();

    for attr in attrs {
        if attr.path().is_ident("doc") {
            if let Meta::NameValue(nv) = &attr.meta {
                if let Some(s) = get_lit_str(&nv.value) {
                    docs.push(s.trim().to_string());
                }
            }
        }
    }

    if docs.is_empty() {
        None
    } else {
        Some(docs.join(" "))
    }
}
