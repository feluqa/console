//! Product host state and registration.

use crate::inventory;
use crate::{alloc, core, std};
use ::alloc::string::{String, ToString};
use ::alloc::vec::Vec;
use ::core::any::Any;
use ::core::clone::Clone;
use ::core::cmp::Ord;
use ::core::convert::From;
use ::core::fmt;
use ::core::iter::{IntoIterator, Iterator};
use ::core::matches;
use ::core::option::Option::{self, None, Some};
use ::core::result::Result::{self, Err, Ok};
use ::core::{write, writeln};

/// Register a concrete product host for one or more
/// console profiles.
///
/// The console runner creates the host only after
/// selecting a profile. This keeps product-specific
/// context construction out of `main`.
#[macro_export]
macro_rules! register_host {
    ($module:ident, $host:ty, $profiles:expr) => {
        mod $module {
            /// Initialize the selected product host.
            fn create(
                path: &::std::path::Path,
            ) -> ::core::result::Result<
                ::std::boxed::Box<dyn ::core::any::Any>,
                ::std::string::String,
            > {
                let host = <$host as $crate::ConsoleHost>::create(path)?;
                ::core::result::Result::Ok(::std::boxed::Box::new(host))
            }

            /// Read the selected exit code from the
            /// host.
            fn exit_code(
                host: &dyn ::core::any::Any,
            ) -> ::std::process::ExitCode {
                match host.downcast_ref::<$host>() {
                    ::core::option::Option::Some(host) => {
                        <$host as $crate::ConsoleHost>::exit_code(host)
                    }
                    ::core::option::Option::None => {
                        ::std::process::ExitCode::FAILURE
                    }
                }
            }

            /// Read the active command context from the
            /// host.
            fn command_context(host: &dyn ::core::any::Any) -> &'static str {
                match host.downcast_ref::<$host>() {
                    ::core::option::Option::Some(host) => {
                        <$host as $crate::ConsoleHost>::command_context(host)
                    }
                    ::core::option::Option::None => "any",
                }
            }

            /// Read the contextual notice from the
            /// host.
            fn context_notice(
                host: &dyn ::core::any::Any,
                profile: &str,
            ) -> ::core::option::Option<&'static str> {
                match host.downcast_ref::<$host>() {
                    ::core::option::Option::Some(host) => {
                        <$host as $crate::ConsoleHost>::context_notice(
                            host, profile,
                        )
                    }
                    ::core::option::Option::None => {
                        ::core::option::Option::None
                    }
                }
            }

            /// Check whether the host supports the
            /// selected profile.
            fn supports_profile(profile: &str) -> bool {
                let mut declared_profiles = $profiles.iter();
                ::core::iter::Iterator::any(
                    &mut declared_profiles,
                    |declared| declared.id == profile,
                )
            }

            $crate::inventory::submit! {
                $crate::ConsoleHostDescriptor {
                    supports_profile: supports_profile,
                    create,
                    exit_code,
                    command_context,
                    context_notice,
                }
            }
        }
    };
}

/// Product-provided state initialized once before
/// dispatching a console command.
pub trait ConsoleHost: Any {
    /// Create host state for the current working
    /// directory.
    fn create(
        current_directory: &std::path::Path,
    ) -> Result<Self, String>
    where
        Self: core::marker::Sized;

    /// Process status selected by the dispatched
    /// command.
    fn exit_code(&self) -> std::process::ExitCode;

    /// Context used to filter commands and contextual
    /// help.
    fn command_context(&self) -> &'static str {
        "any"
    }

    /// Optional product-defined startup/help notice for
    /// the selected profile.
    fn context_notice(
        &self,
        _profile: &str,
    ) -> Option<&'static str> {
        None
    }
}

/// Erased host factory submitted by a product for
/// selected profiles.
pub struct ConsoleHostDescriptor {
    /// Check whether the declared profile table uses
    /// this host factory.
    pub supports_profile: fn(&str) -> bool,
    /// Create this profile's host from the working
    /// directory.
    pub create:
        fn(
            &std::path::Path,
        )
            -> Result<std::boxed::Box<dyn Any>, String>,
    /// Read the process status selected by a command.
    pub exit_code:
        fn(&dyn Any) -> std::process::ExitCode,
    /// Read the product-defined command context from a
    /// host instance.
    pub command_context: fn(&dyn Any) -> &'static str,
    /// Product-defined notice for the profile and
    /// detected host context.
    pub context_notice:
        fn(&dyn Any, &str) -> Option<&'static str>,
}

inventory::collect!(ConsoleHostDescriptor);
