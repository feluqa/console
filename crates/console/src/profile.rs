//! Console profiles and executable selection.

use crate::RegistryError;
pub use crate::feluqa_console_macros::profile_registry as registry;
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

/// A selected CLI profile and the command set it
/// enables.
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    /// Stable profile identifier.
    pub id: &'static str,
    /// Human-readable profile name.
    pub name: &'static str,
    /// Binary name that selects this profile
    /// automatically.
    pub binary_name: &'static str,
    /// Command folder relative to the source root
    /// passed to the build helper.
    pub commands_directory: &'static str,
    /// Optional application-owned header renderer.
    pub header: Option<fn() -> String>,
    /// Optional executable alias that selects this
    /// profile.
    pub launch_aliases: &'static [&'static str],
}

/// Configured profile registry shared by products built
/// on Feluqa Console.
pub struct Profiles {
    entries: &'static [Profile],
}

impl Profiles {
    /// Create a profile set and verify unique IDs and
    /// aliases.
    pub fn new(
        entries: &'static [Profile],
    ) -> Result<Self, RegistryError> {
        for (index, profile) in entries
            .iter()
            .enumerate()
        {
            if entries[..index]
                .iter()
                .any(|previous| {
                    previous.id == profile.id
                        || previous
                            .launch_aliases
                            .iter()
                            .any(|alias| {
                                profile
                                    .launch_aliases
                                    .contains(alias)
                            })
                })
            {
                return Err(
                    RegistryError::DuplicatePath(
                        profile
                            .id
                            .to_string(),
                    ),
                );
            }
        }
        Ok(Self { entries })
    }

    /// Resolve an ID or executable alias; `default` is
    /// the first entry.
    pub fn select(
        &self,
        requested: Option<&str>,
        executable: Option<&str>,
    ) -> Result<&'static Profile, RegistryError> {
        let selected = requested
            .or_else(|| {
                executable.and_then(|name| {
                    self.entries
                        .iter()
                        .find(|profile| {
                            profile.binary_name == name
                                || profile
                                    .launch_aliases
                                    .contains(&name)
                        })
                        .map(|profile| profile.id)
                })
            })
            .or_else(|| {
                self.entries
                    .first()
                    .map(|profile| profile.id)
            })
            .ok_or_else(|| {
                RegistryError::UnknownProfile(
                    String::from(
                        "no profiles are configured",
                    ),
                )
            })?;
        self.entries
            .iter()
            .find(|profile| profile.id == selected)
            .ok_or_else(|| {
                RegistryError::UnknownProfile(
                    selected.to_string(),
                )
            })
    }
}
