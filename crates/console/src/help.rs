//! Generated help rendering and command groups.

use crate::registry::context_matches;
use crate::{
    CommandDescriptor, CommandRegistry, Profile,
    RegistryError, terminal,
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

impl CommandRegistry {
    /// Print context-filtered help with a notice
    /// supplied by the product host.
    fn print_help(
        &self,
        profile: &str,
        product: &str,
        topic: Option<&str>,
        include_hidden: bool,
        context: &str,
        notice: Option<&str>,
    ) -> Result<(), RegistryError> {
        use std::io;
        if let Some(notice) = notice {
            terminal::info(notice);
        }
        let mut output = io::stdout().lock();
        match self.write_help(
            &mut output,
            profile,
            product,
            topic,
            include_hidden,
            context,
        ) {
            Err(RegistryError::OutputClosed) => Ok(()),
            other => other,
        }
    }

    /// Render generated help to the selected stream.
    pub(crate) fn write_help(
        &self,
        output: &mut dyn std::io::Write,
        profile: &str,
        product: &str,
        topic: Option<&str>,
        include_hidden: bool,
        context: &str,
    ) -> Result<(), RegistryError> {
        if let Some(topic) = topic {
            if let Ok(command) =
                self.resolve(profile, topic)
            {
                writeln!(
                    output,
                    "{}\n",
                    command.description
                )
                .map_err(io_error)?;
                let usage = command
                    .usage
                    .unwrap_or("");
                if usage == product
                    || usage.starts_with(
                        &alloc::format!("{product} "),
                    )
                {
                    writeln!(output, "Usage: {usage}")
                        .map_err(io_error)?;
                } else if usage.is_empty() {
                    writeln!(
                        output,
                        "Usage: {product} {}",
                        command.name
                    )
                    .map_err(io_error)?;
                } else {
                    writeln!(
                        output,
                        "Usage: {product} {} {usage}",
                        command.name
                    )
                    .map_err(io_error)?;
                }
                if !context_matches(
                    command.context,
                    context,
                ) {
                    writeln!(output, "\nAvailability: not available in this context").map_err(io_error)?;
                    writeln!(
                        output,
                        "Required context: {}",
                        command.context
                    )
                    .map_err(io_error)?;
                }
                if !command
                    .aliases
                    .is_empty()
                {
                    writeln!(
                        output,
                        "\nAliases: {}",
                        command
                            .aliases
                            .join(", ")
                    )
                    .map_err(io_error)?;
                }
                for (title, entries) in [
                    ("Arguments", command.arguments),
                    ("Options", command.options),
                ] {
                    if entries.is_empty() {
                        continue;
                    }
                    writeln!(
                        output,
                        "\n{}",
                        terminal::paint(
                            &alloc::format!("{title}:"),
                            terminal::Color::Accent
                        )
                    )
                    .map_err(io_error)?;
                    for (token, explanation) in entries
                    {
                        let suffix = if token
                            .starts_with('<')
                        {
                            " (required)"
                        } else if token.starts_with('[')
                        {
                            " (optional)"
                        } else {
                            ""
                        };
                        writeln!(output, "{}", terminal::help_entry(token, &alloc::format!("{explanation}{suffix}"), 14)).map_err(io_error)?;
                    }
                }
                if !command
                    .require_bin
                    .is_empty()
                {
                    writeln!(
                        output,
                        "\nRequired executables:"
                    )
                    .map_err(io_error)?;
                    for name in command.require_bin {
                        writeln!(output, "  {name}")
                            .map_err(io_error)?;
                    }
                }
                if !command
                    .examples
                    .is_empty()
                {
                    writeln!(
                        output,
                        "\n{}",
                        terminal::paint(
                            "Examples:",
                            terminal::Color::Accent
                        )
                    )
                    .map_err(io_error)?;
                    for args in command.examples {
                        writeln!(
                            output,
                            "  {}",
                            terminal::paint(&alloc::format!("{product} {} {args}", command.name), terminal::Color::Muted)
                        )
                        .map_err(io_error)?;
                    }
                }
                return Ok(());
            }
            let children = self
                .commands_in_context(
                    profile,
                    include_hidden,
                    context,
                )
                .into_iter()
                .filter(|command| {
                    command
                        .name
                        .starts_with(&alloc::format!(
                            "{topic} "
                        ))
                })
                .collect::<Vec<_>>();
            if children.is_empty() {
                return Err(
                    RegistryError::UnknownCommand(
                        topic.to_string(),
                    ),
                );
            }
            writeln!(output, "Commands: {topic}")
                .map_err(io_error)?;
            for command in children {
                writeln!(
                    output,
                    "{}",
                    terminal::command_entry(
                        command.name,
                        command.description
                    )
                )
                .map_err(io_error)?;
            }
            return Ok(());
        }
        writeln!(output, "{}", terminal::paint(&alloc::format!("Usage: {product} <command> [args...]"), terminal::Color::Muted)).map_err(io_error)?;
        let commands = self.commands_in_context(
            profile,
            include_hidden,
            context,
        );
        let mut groups = alloc::collections::BTreeMap::<
            String,
            Vec<&CommandDescriptor>,
        >::new();
        for command in commands {
            groups
                .entry(command_group(command))
                .or_default()
                .push(command);
        }
        let width = groups
            .values()
            .flat_map(|list| list.iter())
            .map(|command| {
                command
                    .name
                    .chars()
                    .count()
            })
            .max()
            .unwrap_or(4)
            .max(4)
            .min(20);
        for (group, commands) in groups {
            writeln!(
                output,
                "\n{}",
                terminal::paint(
                    &alloc::format!("{group}:"),
                    terminal::Color::Accent
                )
            )
            .map_err(io_error)?;
            for command in commands {
                let description = if command
                    .aliases
                    .is_empty()
                {
                    command
                        .description
                        .to_string()
                } else {
                    alloc::format!(
                        "{} (aliases: {})",
                        command.description,
                        command
                            .aliases
                            .join(", ")
                    )
                };
                writeln!(
                    output,
                    "{}",
                    terminal::help_entry(
                        command.name,
                        &description,
                        width
                    )
                )
                .map_err(io_error)?;
            }
        }
        writeln!(
            output,
            "\n{}",
            terminal::command_entry(
                "help",
                "Show help for a command"
            )
        )
        .map_err(io_error)?;
        writeln!(output, "\nRun {product} help <command> for details.").map_err(io_error)?;
        Ok(())
    }

    /// Print profile help with a notice supplied by the
    /// product host.
    pub(crate) fn print_profile_help(
        &self,
        profile: &Profile,
        topic: Option<&str>,
        include_hidden: bool,
        context: &str,
        notice: Option<&str>,
    ) -> Result<(), RegistryError> {
        use std::io::{self, Write};
        if topic.is_none() {
            if let Some(header) = profile.header {
                let header = header();
                if !header.is_empty() {
                    match writeln!(io::stdout().lock(), "{header}\n") {
                        Ok(()) => {},
                        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => return Ok(()),
                        Err(error) => return Err(io_error(error)),
                    }
                }
            }
        }
        self.print_help(
            profile.id,
            profile.binary_name,
            topic,
            include_hidden,
            context,
            notice,
        )
    }
}

/// Recover the descriptive group from its source path.
fn command_group(
    command: &CommandDescriptor,
) -> String {
    let group = command
        .module_path
        .split("::")
        .find_map(|module| {
            module
                .rsplit_once("_group_")
                .map(|(_, name)| name)
        });
    let Some(group) = group else {
        return String::from("Commands");
    };
    group
        .split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => alloc::format!(
                    "{}{}",
                    first.to_ascii_uppercase(),
                    chars.as_str()
                ),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Convert an I/O error to a console error.
fn io_error(error: std::io::Error) -> RegistryError {
    if error.kind() == std::io::ErrorKind::BrokenPipe {
        RegistryError::OutputClosed
    } else {
        RegistryError::Output(error.to_string())
    }
}
