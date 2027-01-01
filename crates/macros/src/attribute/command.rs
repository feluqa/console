//! Expand command attributes.

use crate::syn;

use crate::proc_macro2::TokenStream as TokenStream2;
use crate::quote::quote;
use crate::syn::parse::Parser;
use crate::syn::punctuated::Punctuated;
use crate::syn::{ItemFn, Meta, Token};
use ::std::clone::Clone;
use ::std::convert::From;
use ::std::iter::Iterator;
use ::std::option::Option::{None, Some};
use ::std::result::Result::{Err, Ok};
use ::std::string::String;
use ::std::string::ToString;
use ::std::vec::Vec;

use super::metadata::{
    literal_bool, literal_pairs, literal_string,
    literal_strings,
};
use super::resolve::console_path;
/// A fully validated command declaration.
struct Metadata {
    name: String,
    description: String,
    usage: ::std::option::Option<String>,
    aliases: Vec<String>,
    parameters: Vec<(String, String)>,
    options: Vec<(String, String)>,
    examples: Vec<String>,
    require_bin: Vec<String>,
    context: String,
    hidden: bool,
}

impl Metadata {
    /// Validate metadata before emitting any tokens.
    fn parse(
        arguments: TokenStream2,
        identifier: &crate::proc_macro2::Ident,
    ) -> syn::Result<Self> {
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

        let mut seen = Vec::new();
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
            if seen.contains(&key) {
                return Err(syn::Error::new_spanned(
                    &value.path,
                    "duplicate command metadata key",
                ));
            }
            seen.push(key.clone());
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
                    return Err(
                        syn::Error::new_spanned(
                            value.path,
                            "unknown command metadata key",
                        ),
                    );
                }
            }
        }

        let name = name.ok_or_else(|| {
            syn::Error::new_spanned(
                identifier,
                "command name is required",
            )
        })?;
        let description =
            description.ok_or_else(|| {
                syn::Error::new_spanned(
                    identifier,
                    "command description is required",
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
                identifier,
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
                    let words = usage
                        .split_whitespace()
                        .collect::<Vec<_>>();
                    let declaration = token
                        .split_whitespace()
                        .collect::<Vec<_>>();
                    !declaration.is_empty()
                        && words
                            .windows(declaration.len())
                            .any(|words| {
                                words == declaration
                            })
                })
            {
                return Err(syn::Error::new_spanned(
                    identifier,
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
                    identifier,
                    "invalid required executable name",
                ));
            }
        }
        Ok(Self {
            name,
            description,
            usage,
            aliases,
            parameters,
            options,
            examples,
            require_bin,
            context,
            hidden,
        })
    }
}

/// Expand metadata into a registered command handler.
pub(crate) fn expand(
    arguments: TokenStream2,
    item: TokenStream2,
) -> syn::Result<TokenStream2> {
    let function: ItemFn = syn::parse2(item)?;
    let identifier = function
        .sig
        .ident
        .clone();
    let Metadata {
        name,
        description,
        usage,
        aliases,
        parameters,
        options,
        examples,
        require_bin,
        context,
        hidden,
    } = Metadata::parse(arguments, &identifier)?;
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

#[cfg(test)]
mod tests {
    use super::Metadata;
    use crate::quote::quote;
    use crate::syn;
    use ::std::assert;

    #[test]
    fn rejects_duplicate_keys() {
        let name = syn::parse_quote!(demo);
        assert!(
            Metadata::parse(
                quote!(name = "one", name = "two"),
                &name,
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_executable_paths() {
        let name = syn::parse_quote!(demo);
        assert!(
            Metadata::parse(
                quote!(
                    name = "demo",
                    description = "Example",
                    require_bin = ["../git"]
                ),
                &name,
            )
            .is_err()
        );
    }

    #[test]
    fn accepts_required_binary_names() {
        let name = syn::parse_quote!(demo);
        assert!(
            Metadata::parse(
                quote!(
                    name = "demo",
                    description = "Example",
                    require_bin = ["git", "cargo"]
                ),
                &name,
            )
            .is_ok()
        );
    }
}
