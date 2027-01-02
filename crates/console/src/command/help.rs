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
use ::core::iter::{Extend, IntoIterator, Iterator};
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

    fn parts(&self) -> Vec<HelpSpan> {
        let mut parts = alloc::vec![HelpSpan::colored(
            &self.label,
            Color::Cyan
        )];
        if !self
            .arguments
            .is_empty()
        {
            parts.push(HelpSpan::plain(
                &alloc::format!(" {}", self.arguments),
            ));
        }
        parts
    }
}

/// A semantic help fragment shared by both renderers.
pub(crate) struct HelpSpan {
    pub(crate) text: String,
    pub(crate) color: Option<Color>,
}
impl HelpSpan {
    fn plain(text: &str) -> Self {
        Self {
            text: text.to_string(),
            color: None,
        }
    }
    fn colored(text: &str, color: Color) -> Self {
        Self {
            text: text.to_string(),
            color: Some(color),
        }
    }
}

enum HelpBlock {
    Blank,
    Section(String),
    Text(String, usize),
    Usage(String),
    Rows(Vec<Row>),
}

/// A retained document; layout is recomputed at each width.
pub(crate) struct HelpDocument {
    blocks: Vec<HelpBlock>,
}
impl HelpDocument {
    fn new() -> Self {
        Self { blocks: Vec::new() }
    }
    fn blank(&mut self) {
        self.blocks
            .push(HelpBlock::Blank);
    }
    fn section(&mut self, title: &str) {
        self.blocks
            .push(HelpBlock::Section(
                title.to_string(),
            ));
    }
    fn lines(&mut self, text: &str, indent: usize) {
        self.blocks
            .push(HelpBlock::Text(
                text.to_string(),
                indent,
            ));
    }
    fn usage(&mut self, text: &str) {
        self.blocks
            .push(HelpBlock::Usage(text.to_string()));
    }
    fn rows(&mut self, rows: Vec<Row>) {
        self.blocks
            .push(HelpBlock::Rows(rows));
    }
    pub(crate) fn render(
        &self,
        width: usize,
    ) -> Vec<Vec<HelpSpan>> {
        let mut lines = Vec::new();
        for block in &self.blocks {
            match block {
                HelpBlock::Blank => {
                    lines.push(Vec::new())
                }
                HelpBlock::Section(title) => {
                    lines.push(Vec::new());
                    lines.push(alloc::vec![
                        HelpSpan::colored(
                            title,
                            Color::Accent
                        )
                    ]);
                }
                HelpBlock::Text(text, indent) => {
                    append_lines(
                        &mut lines, text, *indent,
                        width,
                    )
                }
                HelpBlock::Usage(text) => {
                    let wrapped = terminal::wrap(
                        text,
                        width.saturating_sub(7),
                    );
                    if let Some(first) = wrapped.first()
                    {
                        let (binary, rest) = first
                            .split_once(' ')
                            .unwrap_or((
                                first.as_str(),
                                "",
                            ));
                        let mut line = alloc::vec![
                            HelpSpan::colored(
                                "Usage:",
                                Color::Cyan
                            ),
                            HelpSpan::plain(" "),
                            HelpSpan::colored(
                                binary,
                                Color::Cyan
                            )
                        ];
                        if !rest.is_empty() {
                            line.push(HelpSpan::plain(
                                &alloc::format!(
                                    " {rest}"
                                ),
                            ));
                        }
                        lines.push(line);
                    }
                    for line in wrapped
                        .iter()
                        .skip(1)
                    {
                        lines.push(alloc::vec![
                            HelpSpan::plain(
                                &alloc::format!(
                                    "       {line}"
                                )
                            )
                        ]);
                    }
                }
                HelpBlock::Rows(rows) => {
                    let column = rows
                        .iter()
                        .map(Row::width)
                        .max()
                        .unwrap_or(0)
                        .min(width.saturating_sub(20));
                    for row in rows {
                        let mut parts = alloc::vec![
                            HelpSpan::plain("  ")
                        ];
                        parts.extend(row.parts());
                        if row.width() > column {
                            lines.push(parts);
                            append_lines(
                                &mut lines,
                                &row.description,
                                6,
                                width,
                            );
                            continue;
                        }
                        let indent = column + 4;
                        let wrapped = terminal::wrap(
                            &row.description,
                            width
                                .saturating_sub(indent),
                        );
                        parts.push(HelpSpan::plain(
                            &" ".repeat(
                                column - row.width()
                                    + 2,
                            ),
                        ));
                        parts.push(HelpSpan::plain(
                            wrapped
                                .first()
                                .map(String::as_str)
                                .unwrap_or(""),
                        ));
                        lines.push(parts);
                        for line in wrapped
                            .iter()
                            .skip(1)
                        {
                            lines.push(alloc::vec![
                                HelpSpan::plain(
                                    &alloc::format!(
                                        "{}{line}",
                                        " ".repeat(
                                            indent
                                        )
                                    )
                                )
                            ]);
                        }
                    }
                }
            }
        }
        lines
    }

    pub(crate) fn write(
        &self,
        output: &mut dyn Write,
        width: usize,
    ) -> io::Result<()> {
        for line in self.render(width) {
            for span in line {
                if let Some(color) = span.color {
                    ::core::write!(
                        output,
                        "{}",
                        terminal::paint(
                            &span.text, color
                        )
                    )?;
                } else {
                    ::core::write!(
                        output, "{}", span.text
                    )?;
                }
            }
            writeln!(output)?;
        }
        Ok(())
    }

    fn examples(
        &mut self,
        prefix: &str,
        examples: &[&str],
    ) {
        if examples.is_empty() {
            return;
        }
        self.section("Examples:");
        for example in examples {
            let line = if example.is_empty() {
                prefix.to_string()
            } else {
                alloc::format!("{prefix} {example}")
            };
            self.lines(&line, 2);
        }
    }

    fn command(
        &mut self,
        product: &str,
        command: &CommandDescriptor,
        context: &str,
    ) {
        self.lines(command.description, 0);
        self.blank();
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
        self.usage(&usage);
        if !context_matches(command.context, context) {
            self.section("Availability:");
            self.lines(
                &alloc::format!(
                    "Requires context: {}",
                    command.context
                ),
                2,
            );
        }
        if !command
            .aliases
            .is_empty()
        {
            self.section("Aliases:");
            self.lines(
                &command
                    .aliases
                    .join(", "),
                2,
            );
        }
        for (title, entries) in [
            ("Arguments:", command.arguments),
            ("Options:", command.options),
        ] {
            if entries.is_empty() {
                continue;
            }
            self.section(title);
            let rows = entries
                .iter()
                .map(|(token, description)| {
                    Row::new(token, description)
                })
                .collect::<Vec<_>>();
            self.rows(rows);
        }
        if !command
            .require_bin
            .is_empty()
        {
            self.section("Required executables:");
            self.lines(
                &command
                    .require_bin
                    .join(", "),
                2,
            );
        }
        self.examples(&prefix, command.examples)
    }
}

fn append_lines(
    lines: &mut Vec<Vec<HelpSpan>>,
    text: &str,
    indent: usize,
    width: usize,
) {
    let indent = indent.min(width.saturating_sub(1));
    for line in terminal::wrap(
        text,
        width.saturating_sub(indent),
    ) {
        lines.push(alloc::vec![HelpSpan::plain(
            &alloc::format!(
                "{}{line}",
                " ".repeat(indent)
            )
        )]);
    }
}

impl CommandRegistry {
    /// Render help from the selected profile metadata.
    fn help_document(
        &self,
        profile: &Profile,
        topic: Option<&str>,
        include_hidden: bool,
        context: &str,
    ) -> Result<HelpDocument, RegistryError> {
        let mut writer = HelpDocument::new();
        if let Some(topic) = topic {
            if let Ok(command) =
                self.resolve(profile.id, topic)
            {
                writer.command(
                    profile.binary_name,
                    command,
                    context,
                );
                return Ok(writer);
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
            writer.section(&alloc::format!(
                "Commands: {topic}"
            ));
            writer.rows(rows);
            return Ok(writer);
        }

        writer.usage(&alloc::format!(
            "{} <COMMAND> [ARGS]...",
            profile.binary_name
        ));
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
            writer.section(&alloc::format!("{group}:"));
            writer.rows(rows);
        }

        writer.section("Options:");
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
        writer.rows(options);
        writer.examples(
            profile.binary_name,
            profile.examples,
        );
        writer.blank();
        writer.lines(
            &alloc::format!(
                "Run {} help <command> for details.",
                profile.binary_name
            ),
            0,
        );
        if let Some(footer) = profile.footer {
            writer.lines(footer, 0);
        }
        Ok(writer)
    }

    pub(crate) fn write_help(
        &self,
        output: &mut dyn Write,
        profile: &Profile,
        topic: Option<&str>,
        include_hidden: bool,
        context: &str,
    ) -> Result<(), RegistryError> {
        let document = self.help_document(
            profile,
            topic,
            include_hidden,
            context,
        )?;
        document
            .write(output, terminal::columns())
            .map_err(io_error)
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
            let document = self.help_document(
                profile,
                topic,
                include_hidden,
                context,
            )?;
            return terminal::screen::help(document)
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
