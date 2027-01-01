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

mod attribute;

use ::std::convert::Into;
use ::std::result::Result::{Err, Ok};
use proc_macro::TokenStream;

/// Register a compiled command with its declarative
/// metadata.
#[proc_macro_attribute]
pub fn command(
    arguments: TokenStream,
    item: TokenStream,
) -> TokenStream {
    match attribute::expand_command(
        arguments.into(),
        item.into(),
    ) {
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
    arguments: TokenStream,
    item: TokenStream,
) -> TokenStream {
    if !arguments.is_empty() {
        return syn::Error::new(
            proc_macro2::Span::call_site(),
            "profile registry takes no arguments",
        )
        .into_compile_error()
        .into();
    }
    match attribute::expand_profile(item.into()) {
        Ok(expanded) => expanded.into(),
        Err(error) => error
            .into_compile_error()
            .into(),
    }
}
