//! Parse and validate declarative attribute values.

use crate::syn;

use crate::syn::{
    Expr, ExprArray, ExprLit, ExprTuple, Lit,
};
use ::std::iter::Iterator;
use ::std::result::Result::{Err, Ok};
use ::std::string::String;
use ::std::vec::Vec;

/// Validate a string-valued metadata field.
pub(super) fn literal_string(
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
pub(super) fn literal_bool(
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
pub(super) fn literal_strings(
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

/// Validate pairs of help tokens and descriptions.
pub(super) fn literal_pairs(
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
