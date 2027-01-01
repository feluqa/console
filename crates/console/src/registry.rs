//! Linked command discovery and conflict handling.

use crate::{CommandDescriptor, inventory};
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

/// Error encountered while creating or querying a
/// command registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// Two commands or aliases resolve to the same
    /// path.
    DuplicatePath(String),
    /// No command matched the requested path.
    UnknownCommand(String),
    /// A command belongs to this profile but is
    /// unavailable in the current context.
    UnavailableInContext {
        /// Requested command path.
        path: String,
        /// Required command context.
        required: String,
        /// Detected product context.
        active: String,
    },
    /// A supplied profile is not configured by the
    /// product.
    UnknownProfile(String),
    /// A terminal output operation failed.
    Output(String),
    /// The output pipe has been closed by its reader.
    OutputClosed,
}

impl fmt::Display for RegistryError {
    /// Format a registry error for the terminal.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::DuplicatePath(path) => {
                write!(
                    formatter,
                    "duplicate console command path `{path}`"
                )
            }
            Self::UnknownCommand(path) => {
                write!(
                    formatter,
                    "unknown command `{path}`"
                )
            }
            Self::UnavailableInContext {
                path,
                required,
                active,
            } => {
                let required = match required.as_str() {
                    "app" => "an application directory",
                    "workspace" => {
                        "a Feluqa workspace root"
                    }
                    "app-or-workspace" => {
                        "an application directory or workspace root"
                    }
                    other => other,
                };
                let active = match active.as_str() {
                    "app" => "an application directory",
                    "workspace" => {
                        "a Feluqa workspace root"
                    }
                    "global" => {
                        "a directory outside a Feluqa app and workspace"
                    }
                    other => other,
                };
                write!(
                    formatter,
                    "command `{path}` requires {required}; current location is {active}"
                )
            }
            Self::UnknownProfile(profile) => {
                write!(
                    formatter,
                    "unknown console profile `{profile}`"
                )
            }
            Self::Output(message) => {
                write!(formatter, "{message}")
            }
            Self::OutputClosed => {
                write!(formatter, "output closed")
            }
        }
    }
}

/// Deterministic view over the linked command
/// inventory.
pub struct CommandRegistry {
    commands: Vec<&'static CommandDescriptor>,
}

impl CommandRegistry {
    /// Collect, sort and validate every linked command
    /// descriptor.
    pub fn discover() -> Result<Self, RegistryError> {
        let mut commands: Vec<
            &'static CommandDescriptor,
        > = inventory::iter::<CommandDescriptor>()
            .collect();
        commands.sort_by(|left, right| {
            left.name
                .cmp(right.name)
        });
        let mut paths: Vec<(&str, &CommandDescriptor)> =
            Vec::new();
        for command in &commands {
            for path in core::iter::once(command.name)
                .chain(
                    command
                        .aliases
                        .iter()
                        .copied(),
                )
            {
                if paths
                    .iter()
                    .any(|(existing, previous)| {
                        *existing == path
                            && commands_share_profile(
                                previous, command,
                            )
                    })
                {
                    return Err(
                        RegistryError::DuplicatePath(
                            path.to_string(),
                        ),
                    );
                }
                paths.push((path, command));
            }
        }
        Ok(Self { commands })
    }

    /// List commands visible in a profile, sorted by
    /// canonical name.
    pub fn commands(
        &self,
        profile: &str,
        include_hidden: bool,
    ) -> Vec<&'static CommandDescriptor> {
        self.commands
            .iter()
            .copied()
            .filter(|command| {
                (include_hidden || !command.hidden)
                    && command_belongs_to_profile(
                        command, profile,
                    )
            })
            .collect()
    }

    /// List commands available to a profile in a
    /// product-defined context.
    pub fn commands_in_context(
        &self,
        profile: &str,
        include_hidden: bool,
        context: &str,
    ) -> Vec<&'static CommandDescriptor> {
        self.commands(profile, include_hidden)
            .into_iter()
            .filter(|command| {
                context_matches(
                    command.context,
                    context,
                )
            })
            .collect()
    }

    /// Resolve a canonical path or alias for the
    /// selected profile.
    pub fn resolve(
        &self,
        profile: &str,
        path: &str,
    ) -> Result<&'static CommandDescriptor, RegistryError>
    {
        self.commands
            .iter()
            .copied()
            .find(|command| {
                command_belongs_to_profile(
                    command, profile,
                ) && (command.name == path
                    || command
                        .aliases
                        .contains(&path))
            })
            .ok_or_else(|| {
                RegistryError::UnknownCommand(
                    path.to_string(),
                )
            })
    }

    /// Resolve a command only when it is available in
    /// the detected context.
    pub fn resolve_in_context(
        &self,
        profile: &str,
        path: &str,
        context: &str,
    ) -> Result<&'static CommandDescriptor, RegistryError>
    {
        match self.resolve(profile, path) {
            Ok(command)
                if context_matches(
                    command.context,
                    context,
                ) =>
            {
                Ok(command)
            }
            Ok(command) => Err(
                RegistryError::UnavailableInContext {
                    path: command
                        .name
                        .to_string(),
                    required: command
                        .context
                        .to_string(),
                    active: context.to_string(),
                },
            ),
            Err(error) => Err(error),
        }
    }

    /// Suggest up to three nearby available commands.
    pub(crate) fn suggestions(
        &self,
        profile: &str,
        context: &str,
        query: &str,
    ) -> Vec<&'static str> {
        let limit = if query
            .chars()
            .count()
            <= 4
        {
            1
        } else {
            2
        };
        let mut candidates = self
            .commands_in_context(
                profile, false, context,
            )
            .into_iter()
            .filter_map(|command| {
                let distance =
                    core::iter::once(command.name)
                        .chain(
                            command
                                .aliases
                                .iter()
                                .copied(),
                        )
                        .map(|name| {
                            edit_distance(query, name)
                        })
                        .min()?;
                if distance <= limit {
                    Some((distance, command.name))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        candidates.sort();
        candidates
            .into_iter()
            .take(3)
            .map(|(_, name)| name)
            .collect()
    }
}

/// Return the Levenshtein distance between two names.
fn edit_distance(left: &str, right: &str) -> usize {
    let right = right
        .chars()
        .collect::<Vec<_>>();
    let mut row: Vec<usize> =
        (0..=right.len()).collect();
    for (i, a) in left
        .chars()
        .enumerate()
    {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, b) in right
            .iter()
            .enumerate()
        {
            let previous = row[j + 1];
            let replace =
                diagonal + if a == *b { 0 } else { 1 };
            row[j + 1] = core::cmp::min(
                replace,
                core::cmp::min(
                    row[j] + 1,
                    previous + 1,
                ),
            );
            diagonal = previous;
        }
    }
    row[right.len()]
}

/// Determine whether a command belongs to the profile.
fn command_belongs_to_profile(
    command: &CommandDescriptor,
    profile: &str,
) -> bool {
    let mut prefix = String::from("__feluqa_command_");
    prefix.push_str(
        &profile
            .chars()
            .count()
            .to_string(),
    );
    prefix.push('_');
    for character in profile.chars() {
        prefix.push(
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '_'
            },
        );
    }
    prefix.push('_');
    command
        .module_path
        .split("::")
        .any(|component| component.starts_with(&prefix))
}

/// Check whether two commands can conflict.
fn commands_share_profile(
    left: &CommandDescriptor,
    right: &CommandDescriptor,
) -> bool {
    match (
        command_profile(left),
        command_profile(right),
    ) {
        (Some(left), Some(right)) => left == right,
        _ => true,
    }
}

/// Extract the profile ID from the generated module.
fn command_profile(
    command: &CommandDescriptor,
) -> Option<String> {
    command
        .module_path
        .split("::")
        .find_map(|component| {
            component.strip_prefix("__feluqa_command_")
        })
        .and_then(|component| {
            let (length, rest) =
                component.split_once('_')?;
            let length = length
                .parse::<usize>()
                .ok()?;
            Some(
                rest.chars()
                    .take(length)
                    .collect(),
            )
        })
}

/// Check whether a command is allowed in the context.
pub(crate) fn context_matches(
    required: &str,
    active: &str,
) -> bool {
    required == "any" || required == active
}
