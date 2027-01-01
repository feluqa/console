//! Resolve the consumer crate facade.

use crate::proc_macro_crate::{FoundCrate, crate_name};
use crate::proc_macro2::{
    Ident, Span, TokenStream as TokenStream2,
};
use crate::quote::quote;
use ::std::result::Result::{Err, Ok};

/// Resolve the console crate or its public facade.
pub(super) fn console_path() -> TokenStream2 {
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
