#![no_implicit_prelude]
#![deny(unsafe_code)]
#![deny(unused_must_use)]
#![deny(missing_docs)]

//! Procedural attributes for declarative console
//! applications.

extern crate proc_macro;
extern crate proc_macro2;
extern crate proc_macro_crate;
extern crate quote;
extern crate std;
extern crate syn;

use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{
    Ident, Span, TokenStream as TokenStream2,
};
use quote::quote;
use std::clone::Clone;
use std::convert::{From, Into};
use std::iter::Iterator;
use std::option::Option::{None, Some};
use std::result::Result::{Err, Ok};
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{
    Expr, ExprArray, ExprLit, ExprTuple, ItemConst,
    ItemFn, Lit, Meta, Token,
};

/// Register a compiled command with its declarative
/// metadata.
#[proc_macro_attribute]
pub fn command(
    arguments: TokenStream,
    item: TokenStream,
) -> TokenStream {
    match expand_command(arguments.into(), item.into())
    {
        Ok(expanded) => expanded.into(),
        Err(error) => error
            .into_compile_error()
            .into(),
    }
}

/// Attach the build-generated command modules to a
/// product's `PROFILES` declaration. This macro
/// performs no environment or filesystem access so
/// rust-analyzer can expand it safely.
#[proc_macro_attribute]
pub fn profile_registry(
    _arguments: TokenStream,
    item: TokenStream,
) -> TokenStream {
    match expand_profile_registry(item.into()) {
        Ok(expanded) => expanded.into(),
        Err(error) => error
            .into_compile_error()
            .into(),
    }
}

/// Generate the compiled profile module include.
fn expand_profile_registry(
    item: TokenStream2,
) -> syn::Result<TokenStream2> {
    let declaration: ItemConst = syn::parse2(item)?;
    if declaration.ident != "PROFILES" {
        return Err(syn::Error::new_spanned(
            declaration.ident,
            "`#[console::profile::registry]` belongs on the `PROFILES` constant",
        ));
    }

    Ok(quote! {
        #declaration
        // Cargo's build script creates this file before
        // the product is compiled.
        ::core::include!(::core::concat!(::core::env!("OUT_DIR"), "/profile_commands.rs"));
    })
}

/// Expand metadata into a registered command handler.
fn expand_command(
    arguments: TokenStream2,
    item: TokenStream2,
) -> syn::Result<TokenStream2> {
    let function: ItemFn = syn::parse2(item)?;
    let identifier = function
        .sig
        .ident
        .clone();
    let mut name = None;
    let mut description = None;
    let mut usage = None;
    let mut aliases = Vec::new();
    let mut parameters = Vec::new();
    let mut options = Vec::new();
    let mut examples = Vec::new();
    let mut require_bin = Vec::new();
    let mut context = String::from("any");
    let mut hidden = false;

    let parser =
        Punctuated::<Meta, Token![,]>::parse_terminated;
    for meta in parser.parse2(arguments)? {
        let Meta::NameValue(value) = meta else {
            return Err(syn::Error::new_spanned(
                meta,
                "expected `key = value` command metadata",
            ));
        };
        let key = value
            .path
            .get_ident()
            .ok_or_else(|| {
                syn::Error::new_spanned(
                    &value.path,
                    "metadata key must be an identifier",
                )
            })?
            .to_string();
        match key.as_str() {
            "name" => {
                name = Some(literal_string(
                    &value.value,
                    "name",
                )?)
            }
            "description" => {
                description = Some(literal_string(
                    &value.value,
                    "description",
                )?)
            }
            "usage" => {
                usage = Some(literal_string(
                    &value.value,
                    "usage",
                )?)
            }
            "context" => {
                context = literal_string(
                    &value.value,
                    "context",
                )?
            }
            "hidden" => {
                hidden = literal_bool(
                    &value.value,
                    "hidden",
                )?
            }
            "arguments" => {
                parameters = literal_pairs(
                    &value.value,
                    "arguments",
                )?
            }
            "options" => {
                options = literal_pairs(
                    &value.value,
                    "options",
                )?
            }
            "examples" => {
                examples = literal_strings(
                    &value.value,
                    "examples",
                )?
            }
            "require_bin" => {
                require_bin = literal_strings(
                    &value.value,
                    "require_bin",
                )?;
            }
            "aliases" => {
                aliases = literal_strings(
                    &value.value,
                    "aliases",
                )?
            }
            _ => {
                return Err(syn::Error::new_spanned(
                    value.path,
                    "unknown command metadata key",
                ));
            }
        }
    }

    let name = name.ok_or_else(|| {
        syn::Error::new_spanned(
            &identifier,
            "command metadata requires `name = \"...\"`",
        )
    })?;
    let description = description.ok_or_else(|| {
        syn::Error::new_spanned(
            &identifier,
            "command metadata requires `description = \"...\"`",
        )
    })?;
    if name
        .trim()
        .is_empty()
        || description
            .trim()
            .is_empty()
    {
        return Err(syn::Error::new_spanned(
            &identifier,
            "command name and description cannot be empty",
        ));
    }
    for (token, _) in parameters
        .iter()
        .chain(options.iter())
    {
        if !usage
            .as_ref()
            .is_some_and(|usage: &String| {
                usage
                    .split_whitespace()
                    .any(|word| word == token)
            })
        {
            return Err(syn::Error::new_spanned(
                &identifier,
                ::std::format!(
                    "help token `{token}` is absent from usage"
                ),
            ));
        }
    }
    for tool in &require_bin {
        if tool.is_empty()
            || !tool
                .bytes()
                .all(|byte| {
                    byte.is_ascii_alphanumeric()
                        || byte == b'-'
                        || byte == b'.'
                        || byte == b'_'
                })
            || tool == "."
            || tool == ".."
        {
            return Err(syn::Error::new_spanned(
                &identifier,
                "invalid required executable name",
            ));
        }
    }
    let required_tools = require_bin.iter();
    let argument_names = parameters
        .iter()
        .map(|(token, _)| token);
    let argument_help = parameters
        .iter()
        .map(|(_, help)| help);
    let option_names = options
        .iter()
        .map(|(token, _)| token);
    let option_help = options
        .iter()
        .map(|(_, help)| help);
    let example_literals = examples.iter();
    let alias_literals = aliases.iter();
    let usage_expression = match usage {
        Some(usage) => {
            quote!(::core::option::Option::Some(#usage))
        }
        None => quote!(::core::option::Option::None),
    };
    let console = console_path();
    let expanded = quote! {
        #function

         #console::inventory::submit! {
            #console::CommandDescriptor {
                name: #name,
                description: #description,
                usage: #usage_expression,
                aliases: &[#(#alias_literals),*],
                arguments: &[#((#argument_names, #argument_help)),*],
                options: &[#((#option_names, #option_help)),*],
                examples: &[#(#example_literals),*],
                require_bin: &[#(#required_tools),*],
                module_path: ::core::module_path!(),
                context: #context,
                hidden: #hidden,
                handler: #identifier,
            }
        }
    };
    Ok(expanded)
}

/// Validate a string-valued metadata field.
fn literal_string(
    expression: &Expr,
    name: &str,
) -> syn::Result<String> {
    match expression {
        Expr::Lit(ExprLit {
            lit: Lit::Str(value),
            ..
        }) => Ok(value.value()),
        _ => Err(syn::Error::new_spanned(
            expression,
            ::std::format!(
                "`{name}` must be a string literal"
            ),
        )),
    }
}

/// Validate a Boolean metadata field.
fn literal_bool(
    expression: &Expr,
    name: &str,
) -> syn::Result<bool> {
    match expression {
        Expr::Lit(ExprLit {
            lit: Lit::Bool(value),
            ..
        }) => Ok(value.value),
        _ => Err(syn::Error::new_spanned(
            expression,
            ::std::format!(
                "`{name}` must be a boolean literal"
            ),
        )),
    }
}

/// Validate an array of string metadata values.
fn literal_strings(
    expression: &Expr,
    name: &str,
) -> syn::Result<Vec<String>> {
    let Expr::Array(ExprArray { elems, .. }) =
        expression
    else {
        return Err(syn::Error::new_spanned(
            expression,
            ::std::format!(
                "`{name}` must be an array of string literals"
            ),
        ));
    };
    elems
        .iter()
        .map(|entry| literal_string(entry, name))
        .collect()
}

/// Resolve the console crate or its public facade.
fn console_path() -> TokenStream2 {
    match crate_name("feluqa-console") {
        Ok(FoundCrate::Itself) => {
            quote!(::feluqa_console)
        }
        Ok(FoundCrate::Name(name)) => {
            let identifier =
                Ident::new(&name, Span::call_site());
            quote!(::#identifier)
        }
        Err(_) => match crate_name("feluqa") {
            Ok(FoundCrate::Itself) => {
                quote!(crate::console)
            }
            Ok(FoundCrate::Name(name)) => {
                let identifier = Ident::new(
                    &name,
                    Span::call_site(),
                );
                quote!(::#identifier::console)
            }
            Err(_) => quote!(::feluqa_console),
        },
    }
}

/// Validate pairs of help tokens and descriptions.
fn literal_pairs(
    expression: &Expr,
    name: &str,
) -> syn::Result<Vec<(String, String)>> {
    let Expr::Array(ExprArray { elems, .. }) =
        expression
    else {
        return Err(syn::Error::new_spanned(
            expression,
            "expected an array of help pairs",
        ));
    };
    elems
        .iter()
        .map(|entry| {
            let Expr::Tuple(ExprTuple {
                elems, ..
            }) = entry
            else {
                return Err(syn::Error::new_spanned(
                    entry,
                    "expected a token and description",
                ));
            };
            if elems.len() != 2 {
                return Err(syn::Error::new_spanned(
                    entry,
                    "expected exactly two strings",
                ));
            }
            Ok((
                literal_string(&elems[0], name)?,
                literal_string(&elems[1], name)?,
            ))
        })
        .collect()
}
