//! Console profiles and executable selection.

use crate::RegistryError;
use ::alloc::string::{String, ToString};
use ::alloc::vec::Vec;
use ::core::clone::Clone;
use ::core::convert::From;
use ::core::iter::{self, Iterator};
use ::core::option::Option::{self};
use ::core::result::Result::{self, Err, Ok};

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
    /// Application-specific global options.
    pub options:
        &'static [(&'static str, &'static str)],
    /// Example invocations, without the executable name.
    pub examples: &'static [&'static str],
    /// Optional guidance after the help sections.
    pub footer: Option<&'static str>,
    /// Optional executable alias that selects this
    /// profile.
    pub launch_aliases: &'static [&'static str],
}

/// Configured profile registry shared by products built
/// on Feluqa Console.
pub(crate) struct Profiles {
    entries: &'static [Profile],
}

impl Profiles {
    /// Create a profile set and verify unique IDs and
    /// aliases.
    pub(crate) fn new(
        entries: &'static [Profile],
    ) -> Result<Self, RegistryError> {
        if entries.is_empty() {
            return Err(RegistryError::UnknownProfile(
                String::from(
                    "no profiles are configured",
                ),
            ));
        }
        let mut identifiers = Vec::new();
        let mut binaries = Vec::new();
        for profile in entries {
            if profile
                .id
                .is_empty()
                || profile
                    .binary_name
                    .is_empty()
                || profile
                    .name
                    .is_empty()
            {
                return Err(
                    RegistryError::UnknownProfile(
                        String::from(
                            "profile fields must not be empty",
                        ),
                    ),
                );
            }
            if identifiers.contains(&profile.id) {
                return Err(
                    RegistryError::DuplicatePath(
                        profile
                            .id
                            .to_string(),
                    ),
                );
            }
            identifiers.push(profile.id);
            // All executable names resolve
            // unambiguously.
            for name in iter::once(profile.binary_name)
                .chain(
                    profile
                        .launch_aliases
                        .iter()
                        .copied(),
                )
            {
                if name.is_empty()
                    || binaries.contains(&name)
                {
                    return Err(
                        RegistryError::DuplicatePath(
                            name.to_string(),
                        ),
                    );
                }
                binaries.push(name);
            }
        }
        Ok(Self { entries })
    }

    /// Resolve an ID or executable alias; `default` is
    /// the first entry.
    pub(crate) fn select(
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

#[cfg(test)]
mod tests {
    use super::{Profile, Profiles};
    use ::core::option::Option::None;
    use ::std::assert;

    const MAIN: Profile = Profile {
        id: "main",
        name: "Main",
        binary_name: "main",
        commands_directory: "commands",
        header: None,
        options: &[],
        examples: &[],
        footer: None,
        launch_aliases: &[],
    };

    #[test]
    fn rejects_duplicate_executable_names() {
        static PROFILES: [Profile; 2] = [
            MAIN,
            Profile {
                id: "second",
                ..MAIN
            },
        ];
        assert!(Profiles::new(&PROFILES).is_err());
    }

    #[test]
    fn rejects_alias_conflicts() {
        static PROFILES: [Profile; 2] = [
            MAIN,
            Profile {
                id: "second",
                binary_name: "second",
                launch_aliases: &["main"],
                ..MAIN
            },
        ];
        assert!(Profiles::new(&PROFILES).is_err());
    }
}
