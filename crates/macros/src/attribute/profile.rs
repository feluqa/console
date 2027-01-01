//! Expand the profile registry.

use crate::syn;

use crate::proc_macro2::TokenStream as TokenStream2;
use crate::quote::quote;
use crate::syn::ItemConst;
use ::std::result::Result::{Err, Ok};

/// Generate the compiled profile module include.
pub(crate) fn expand(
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
