//! Generated, width-aware help for every profile.

use super::registry::context_matches;
use crate::alloc;
use crate::{
    CommandDescriptor, CommandRegistry, Profile,
    RegistryError, terminal,
};
use ::alloc::string::{String, ToString};
use ::alloc::vec::Vec;
use ::core::cmp::Ord;
use ::core::convert::From;
use ::core::iter::{IntoIterator, Iterator};
use ::core::option::Option::{self, None, Some};
use ::core::result::Result::{self, Err, Ok};
use ::core::writeln;
use ::std::io::{self, Write};
use terminal::Color;

/// A help row with separately styled arguments.
struct Row {
    label: String,
    arguments: String,
    description: String,
}

impl Row {
    fn new(label: &str, description: &str) -> Self {
        Self {
            label: label.to_string(),
            arguments: String::new(),
            description: description.to_string(),
        }
    }

    fn command(command: &CommandDescriptor) -> Self {
        let mut row = Self::new(
            command.name,
            command.description,
        );
        // Alternative forms are detailed in command help.
        row.arguments = if command
            .usage
            .is_some_and(|usage| usage.contains(" | "))
        {
            String::from("[ARGS]...")
        } else {
            command
                .arguments
                .iter()
                .map(|(token, _)| *token)
                .collect::<Vec<_>>()
                .join(" ")
        };
        row
    }

    fn width(&self) -> usize {
        self.label
            .chars()
            .count()
            + if self
                .arguments
                .is_empty()
            {
                0
            } else {
                1 + self
                    .arguments
                    .chars()
                    .count()
            }
    }

    fn styled(&self) -> String {
        let mut label =
            terminal::paint(&self.label, Color::Cyan);
        if !self
            .arguments
            .is_empty()
        {
            label.push(' ');
            label.push_str(&self.arguments);
        }
        label
    }
}

/// All sections share the same spacing and alignment.
struct HelpWriter<'a> {
    output: &'a mut dyn Write,
    width: usize,
}

impl HelpWriter<'_> {
    fn section(
        &mut self,
        title: &str,
    ) -> io::Result<()> {
        writeln!(
            self.output,
            "\n{}",
            terminal::paint(title, Color::Accent)
        )
    }

    fn lines(
        &mut self,
        text: &str,
        indent: usize,
    ) -> io::Result<()> {
        for line in terminal::wrap(
            text,
            self.width
                .saturating_sub(indent),
        ) {
            writeln!(
                self.output,
                "{}{line}",
                " ".repeat(indent)
            )?;
        }
        Ok(())
    }

    fn usage(&mut self, text: &str) -> io::Result<()> {
        let lines = terminal::wrap(
            text,
            self.width
                .saturating_sub(7),
        );
        if let Some(first) = lines.first() {
            let (binary, rest) = first
                .split_once(' ')
                .unwrap_or((first.as_str(), ""));
            writeln!(
                self.output,
                "{} {}{}",
                terminal::paint("Usage:", Color::Cyan),
                terminal::paint(binary, Color::Cyan),
                if rest.is_empty() {
                    String::new()
                } else {
                    alloc::format!(" {rest}")
                }
            )?;
        }
        for line in lines
            .iter()
            .skip(1)
        {
            writeln!(self.output, "       {line}")?;
        }
        Ok(())
    }

    fn rows(&mut self, rows: &[Row]) -> io::Result<()> {
        let maximum = self
            .width
            .saturating_sub(20);
        let column = rows
            .iter()
            .map(Row::width)
            .max()
            .unwrap_or(0)
            .min(maximum);
        for row in rows {
            if row.width() > column {
                writeln!(
                    self.output,
                    "  {}",
                    row.styled()
                )?;
                self.lines(&row.description, 6)?;
                continue;
            }
            let indent = column + 4;
            let lines = terminal::wrap(
                &row.description,
                self.width
                    .saturating_sub(indent),
            );
            writeln!(
                self.output,
                "  {}{}  {}",
                row.styled(),
                " ".repeat(column - row.width()),
                lines
                    .first()
                    .map(String::as_str)
                    .unwrap_or("")
            )?;
            for line in lines
                .iter()
                .skip(1)
            {
                writeln!(
                    self.output,
                    "{}{line}",
                    " ".repeat(indent)
                )?;
            }
        }
        Ok(())
    }

    fn examples(
        &mut self,
        prefix: &str,
        examples: &[&str],
    ) -> io::Result<()> {
        if examples.is_empty() {
            return Ok(());
        }
        self.section("Examples:")?;
        for example in examples {
            let line = if example.is_empty() {
                prefix.to_string()
            } else {
                alloc::format!("{prefix} {example}")
            };
            self.lines(&line, 2)?;
        }
        Ok(())
    }

    fn command(
        &mut self,
        product: &str,
        command: &CommandDescriptor,
        context: &str,
    ) -> io::Result<()> {
        self.lines(command.description, 0)?;
        writeln!(self.output)?;
        let prefix = alloc::format!(
            "{product} {}",
            command.name
        );
        let usage = command
            .usage
            .unwrap_or("");
        let usage = if usage == product
            || usage.starts_with(&alloc::format!(
                "{product} "
            )) {
            usage.to_string()
        } else if usage.is_empty() {
            prefix.to_string()
        } else {
            alloc::format!("{prefix} {usage}")
        };
        self.usage(&usage)?;
        if !context_matches(command.context, context) {
            self.section("Availability:")?;
            self.lines(
                &alloc::format!(
                    "Requires context: {}",
                    command.context
                ),
                2,
            )?;
        }
        if !command
            .aliases
            .is_empty()
        {
            self.section("Aliases:")?;
            self.lines(
                &command
                    .aliases
                    .join(", "),
                2,
            )?;
        }
        for (title, entries) in [
            ("Arguments:", command.arguments),
            ("Options:", command.options),
        ] {
            if entries.is_empty() {
                continue;
            }
            self.section(title)?;
            let rows = entries
                .iter()
                .map(|(token, description)| {
                    Row::new(token, description)
                })
                .collect::<Vec<_>>();
            self.rows(&rows)?;
        }
        if !command
            .require_bin
            .is_empty()
        {
            self.section("Required executables:")?;
            self.lines(
                &command
                    .require_bin
                    .join(", "),
                2,
            )?;
        }
        self.examples(&prefix, command.examples)
    }
}

impl CommandRegistry {
    /// Render help from the selected profile metadata.
    pub(crate) fn write_help(
        &self,
        output: &mut dyn Write,
        profile: &Profile,
        topic: Option<&str>,
        include_hidden: bool,
        context: &str,
    ) -> Result<(), RegistryError> {
        let mut writer = HelpWriter {
            output,
            width: terminal::columns(),
        };
        if let Some(topic) = topic {
            if let Ok(command) =
                self.resolve(profile.id, topic)
            {
                return writer
                    .command(
                        profile.binary_name,
                        command,
                        context,
                    )
                    .map_err(io_error);
            }
            let rows = self
                .commands_in_context(
                    profile.id,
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
                .map(Row::command)
                .collect::<Vec<_>>();
            if rows.is_empty() {
                return Err(
                    RegistryError::UnknownCommand(
                        topic.to_string(),
                    ),
                );
            }
            writer
                .section(&alloc::format!(
                    "Commands: {topic}"
                ))
                .map_err(io_error)?;
            return writer
                .rows(&rows)
                .map_err(io_error);
        }

        writer
            .usage(&alloc::format!(
                "{} <COMMAND> [ARGS]...",
                profile.binary_name
            ))
            .map_err(io_error)?;
        let commands = self.commands_in_context(
            profile.id,
            include_hidden,
            context,
        );
        let mut groups = alloc::collections::BTreeMap::<
            String,
            Vec<Row>,
        >::new();
        for command in commands {
            groups
                .entry(command_group(command))
                .or_default()
                .push(Row::command(command));
        }
        groups
            .entry(String::from("Commands"))
            .or_default()
            .push(Row::new(
                "help",
                "Show help for a command",
            ));
        for (group, rows) in groups {
            writer
                .section(&alloc::format!("{group}:"))
                .map_err(io_error)?;
            writer
                .rows(&rows)
                .map_err(io_error)?;
        }

        writer
            .section("Options:")
            .map_err(io_error)?;
        let mut options = Vec::new();
        for (label, description) in [
            ("-h, --help", "Print help"),
            (
                "--agent",
                "Agent mode or command catalogue",
            ),
            ("-i, --interactive", "Choose a command"),
            ("--profile <name>", "Select a profile"),
        ]
        .iter()
        .chain(
            profile
                .options
                .iter(),
        ) {
            options.push(Row::new(label, description));
        }
        writer
            .rows(&options)
            .map_err(io_error)?;
        writer
            .examples(
                profile.binary_name,
                profile.examples,
            )
            .map_err(io_error)?;
        writeln!(writer.output).map_err(io_error)?;
        writer.lines(
            &alloc::format!(
                "Run {} help <command> for details.",
                profile.binary_name
            ), 0,
        ).map_err(io_error)?;
        if let Some(footer) = profile.footer {
            writer
                .lines(footer, 0)
                .map_err(io_error)?;
        }
        Ok(())
    }

    /// Render complete commands without terminal styling.
    pub(crate) fn print_agent_help(
        &self,
        profile: &Profile,
        context: &str,
    ) -> Result<(), RegistryError> {
        let mut output = io::stdout().lock();
        writeln!(
            output,
            "{} command catalogue",
            profile.binary_name
        )
        .map_err(io_error)?;
        writeln!(
            output,
            "Global options: --agent --help"
        )
        .map_err(io_error)?;
        for (flag, description) in profile.options {
            writeln!(output, "  {flag}: {description}")
                .map_err(io_error)?;
        }
        for command in self.commands_in_context(
            profile.id, false, context,
        ) {
            let usage = command
                .usage
                .unwrap_or("");
            writeln!(
                output,
                "\n{} {} {}",
                profile.binary_name,
                command.name,
                usage
            )
            .map_err(io_error)?;
            writeln!(
                output,
                "  {}",
                command.description
            )
            .map_err(io_error)?;
            for (token, text) in command
                .arguments
                .iter()
                .chain(
                    command
                        .options
                        .iter(),
                )
            {
                writeln!(output, "  {token}: {text}")
                    .map_err(io_error)?;
            }
            if !command
                .require_bin
                .is_empty()
            {
                writeln!(
                    output,
                    "  Requires: {}",
                    command
                        .require_bin
                        .join(", ")
                )
                .map_err(io_error)?;
            }
            for example in command.examples {
                writeln!(
                    output,
                    "  Example: {} {} {}",
                    profile.binary_name,
                    command.name,
                    example
                )
                .map_err(io_error)?;
            }
        }
        Ok(())
    }

    /// Print the application header and generated help.
    pub(crate) fn print_profile_help(
        &self,
        profile: &Profile,
        topic: Option<&str>,
        include_hidden: bool,
        context: &str,
        notice: Option<&str>,
    ) -> Result<(), RegistryError> {
        if let Some(notice) = notice {
            terminal::info(notice);
        }
        if terminal::screen::active() {
            let mut bytes = Vec::new();
            self.write_help(
                &mut bytes,
                profile,
                topic,
                include_hidden,
                context,
            )?;
            return terminal::output(
                &String::from_utf8_lossy(&bytes),
            )
            .map_err(|error| {
                io_error(io::Error::other(
                    error.to_string(),
                ))
            });
        }
        let mut output = io::stdout().lock();
        if topic.is_none()
            && let Some(header) = profile.header
        {
            let header = header();
            if !header.is_empty() {
                match writeln!(output, "{header}\n") {
                    Ok(()) => {}
                    Err(error) => {
                        return match io_error(error) {
                            RegistryError::OutputClosed => Ok(()),
                            other => Err(other),
                        };
                    }
                }
            }
        }
        match self.write_help(
            &mut output,
            profile,
            topic,
            include_hidden,
            context,
        ) {
            Err(RegistryError::OutputClosed) => Ok(()),
            other => other,
        }
    }
}

/// Recover the descriptive group from its module path.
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

/// Convert an I/O error without losing pipe semantics.
fn io_error(error: io::Error) -> RegistryError {
    if error.kind() == io::ErrorKind::BrokenPipe {
        RegistryError::OutputClosed
    } else {
        RegistryError::Output(error.to_string())
    }
}
