//! Parse command paths and aliases.

use crate::{
    CommandDescriptor, CommandRegistry, RegistryError,
};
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

/// Parse a command path by selecting the longest
/// registered path prefix.
pub fn parse<'a>(
    registry: &CommandRegistry,
    profile: &str,
    words: &'a [String],
) -> Result<ParsedCommand<'a>, RegistryError> {
    parse_descriptors(
        registry.commands(profile, true),
        words,
    )
}

/// Parse only commands available in the selected
/// product context.
pub fn parse_in_context<'a>(
    registry: &CommandRegistry,
    profile: &str,
    words: &'a [String],
    context: &str,
) -> Result<ParsedCommand<'a>, RegistryError> {
    match parse_descriptors(
        registry.commands_in_context(
            profile, true, context,
        ),
        words,
    ) {
        Ok(parsed) => Ok(parsed),
        Err(error) => {
            match parse_descriptors(
                registry.commands(profile, true),
                words,
            ) {
                Ok(parsed) => {
                    Err(RegistryError::UnavailableInContext {
                        path: parsed.descriptor.name.to_string(),
                        required: parsed
                            .descriptor
                            .context
                            .to_string(),
                        active: context.to_string(),
                    })
                }
                Err(_) => Err(error),
            }
        }
    }
}

/// Match the longest command path and retain arguments.
fn parse_descriptors<'a>(
    commands: Vec<&'static CommandDescriptor>,
    words: &'a [String],
) -> Result<ParsedCommand<'a>, RegistryError> {
    let mut best: Option<(
        &'static CommandDescriptor,
        usize,
    )> = None;
    for descriptor in commands {
        for path in core::iter::once(descriptor.name)
            .chain(
                descriptor
                    .aliases
                    .iter()
                    .copied(),
            )
        {
            let parts: Vec<&str> = path
                .split(' ')
                .collect();
            if parts.len() <= words.len()
                && parts
                    .iter()
                    .zip(words.iter())
                    .all(|(part, word)| {
                        *part == word.as_str()
                    })
                && best
                    .map(|(_, length)| {
                        parts.len() > length
                    })
                    .unwrap_or(true)
            {
                best = Some((descriptor, parts.len()));
            }
        }
    }
    match best {
        Some((descriptor, consumed)) => {
            Ok(ParsedCommand {
                descriptor,
                arguments: &words[consumed..],
            })
        }
        None => Err(RegistryError::UnknownCommand(
            words.join(" "),
        )),
    }
}

/// Parsed command and untouched argument tail.
pub struct ParsedCommand<'a> {
    /// Resolved canonical command.
    pub descriptor: &'static CommandDescriptor,
    /// Arguments after the longest command path.
    pub arguments: &'a [String],
}
