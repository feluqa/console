#![no_implicit_prelude]

use crate::error::Error;
use crate::std::clone::Clone;
use crate::std::cmp::Ord;
use crate::std::convert::From;
use crate::std::io::{self, IsTerminal, Write};
use crate::std::iter::{IntoIterator, Iterator};
use crate::std::option::Option;
use crate::std::option::Option::{None, Some};
use crate::std::result::Result;
use crate::std::result::Result::{Err, Ok};
use crate::std::string::{String, ToString};
use crate::std::vec::Vec;
use crate::std::{
    eprint, eprintln, matches, println, writeln,
};

/// ANSI style used by Feluqa Console output.
#[derive(Clone, Copy)]
pub enum Color {
    /// Bright blue title or primary command.
    Accent,
    /// Cyan command or informational label.
    Cyan,
    /// Green success output.
    Green,
    /// Yellow warning output.
    Yellow,
    /// Red error output.
    Red,
    /// Dim secondary text.
    Muted,
}

/// Styling for the console's compact message output.
#[derive(Clone, Copy)]
pub enum OutputStyle {
    /// Blue informational badge.
    Info,
    /// Green success badge.
    Success,
    /// Yellow warning badge.
    Warning,
    /// Red error badge.
    Error,
    /// Plain message without a badge.
    Plain,
}

impl From<&str> for OutputStyle {
    /// Map a status name to its presentation style.
    fn from(value: &str) -> Self {
        match value
            .to_ascii_lowercase()
            .as_str()
        {
            "success" | "ok" => Self::Success,
            "warning" | "warn" => Self::Warning,
            "error" | "danger" => Self::Error,
            "plain" | "line" => Self::Plain,
            _ => Self::Info,
        }
    }
}

/// Whether stdin and stdout are interactive terminals.
pub fn interactive() -> bool {
    io::stdin().is_terminal()
        && io::stderr().is_terminal()
        && !ci()
}

/// Whether an automation environment is active.
fn ci() -> bool {
    crate::std::env::var("CI")
        .map(|value| {
            !value.is_empty()
                && value != "false"
                && value != "0"
        })
        .unwrap_or(false)
}

/// Check whether cursor controls are available.
fn cursor_controls_enabled() -> bool {
    interactive()
        && crate::std::env::var("TERM")
            .map(|value| value != "dumb")
            .unwrap_or(true)
}

/// Whether stdout supports color.
pub fn colors_enabled() -> bool {
    colors(io::stdout().is_terminal())
}

/// Determine color independently for each stream.
pub(crate) fn colors(terminal: bool) -> bool {
    terminal
        && !ci()
        && !crate::std::env::var_os("NO_COLOR")
            .is_some_and(|value| !value.is_empty())
        && crate::std::env::var("CLICOLOR")
            .map(|value| value != "0")
            .unwrap_or(true)
        && crate::std::env::var("TERM")
            .map(|value| value != "dumb")
            .unwrap_or(true)
}

/// Colorize only the diagnostic stream.
pub(crate) fn paint_error(
    value: &str,
    color: Color,
) -> String {
    paint_stream(
        value,
        color,
        colors(io::stderr().is_terminal()),
    )
}

/// Apply a terminal color when output is interactive
/// and colors are enabled.
pub fn paint(value: &str, color: Color) -> String {
    paint_stream(value, color, colors_enabled())
}

/// Render a color only when the stream permits it.
fn paint_stream(
    value: &str,
    color: Color,
    enabled: bool,
) -> String {
    if !enabled {
        return String::from(value);
    }
    let code = match color {
        Color::Accent => "1;94",
        Color::Cyan => "1;36",
        Color::Green => "1;32",
        Color::Yellow => "1;33",
        Color::Red => "1;31",
        Color::Muted => "2;37",
    };
    crate::std::format!(
        "\u{1b}[{code}m{value}\u{1b}[0m"
    )
}

/// Write a labeled diagnostic with a hanging indent.
pub(crate) fn diagnostic(
    mark: &str,
    color: Color,
    message: &str,
) {
    let label = paint_error(mark, color);
    let mut lines =
        wrap(message, columns().saturating_sub(5))
            .into_iter();
    eprintln!(
        "{}{}{}",
        label,
        " ".repeat(5usize.saturating_sub(mark.len())),
        lines
            .next()
            .unwrap_or_default()
    );
    for line in lines {
        eprintln!("     {line}");
    }
}

/// Write a wrapped diagnostic detail.
pub(crate) fn detail(label: &str, message: &str) {
    let prefix = crate::std::format!("     {label}: ");
    let mut lines = wrap(
        message,
        columns().saturating_sub(prefix.len()),
    )
    .into_iter();
    eprintln!(
        "{prefix}{}",
        lines
            .next()
            .unwrap_or_default()
    );
    for line in lines {
        eprintln!("{}{line}", " ".repeat(prefix.len()));
    }
}

/// Format a diagnostic with an ASCII status mark.
pub fn status_block(
    message: &str,
    style: OutputStyle,
) -> String {
    let label = match style {
        OutputStyle::Info => "[i]",
        OutputStyle::Success => "[OK]",
        OutputStyle::Warning => "[!]",
        OutputStyle::Error => "[X]",
        OutputStyle::Plain => {
            return crate::std::format!("{message}\n");
        }
    };
    let width = columns().saturating_sub(5);
    let lines = wrap(message, width);
    let mut text = crate::std::format!(
        "{}{}",
        badge(label, style),
        " ".repeat(5usize.saturating_sub(label.len()))
    );
    for (index, line) in lines
        .iter()
        .enumerate()
    {
        if index > 0 {
            text.push_str("\n     ");
        }
        text.push_str(line);
    }
    text.push('\n');
    text
}

/// Return a colored ASCII status label.
pub fn badge(
    label: &str,
    style: OutputStyle,
) -> String {
    let color = match style {
        OutputStyle::Info => Color::Cyan,
        OutputStyle::Success => Color::Green,
        OutputStyle::Warning => Color::Yellow,
        OutputStyle::Error => Color::Red,
        OutputStyle::Plain => {
            return String::from(label);
        }
    };
    paint_error(label, color)
}

/// Write a command result to stdout, safely on pipes.
pub fn output(message: &str) -> Result<(), Error> {
    let result =
        writeln!(io::stdout().lock(), "{message}");
    match result {
        Ok(()) => Ok(()),
        Err(error)
            if error.kind()
                == io::ErrorKind::BrokenPipe =>
        {
            Ok(())
        }
        Err(error) => {
            Err(Error::failure(error.to_string()))
        }
    }
}

/// Write a status or plain command result.
pub fn echo(message: &str, style: OutputStyle) {
    if matches!(style, OutputStyle::Plain) {
        let _ = output(message);
    } else {
        emit_status(message, style);
    }
}

/// Write diagnostics to stderr, never to stdout.
fn emit_status(message: &str, style: OutputStyle) {
    eprint!("{}", status_block(message, style));
    let _ = io::stderr().flush();
}

/// Write a message using a built-in style name (`info`,
/// `success`, `warning`, `error`, `plain`).
pub fn echo_kind(message: &str, style: &str) {
    echo(message, OutputStyle::from(style));
}

/// Write a blank line.
pub fn blankline() {
    println!();
}

/// Alias for [`blankline`].
pub fn blank_line() {
    blankline();
}

/// Format a command and description with
/// terminal-width-aware dotted leaders.
pub fn command_entry(
    name: &str,
    description: &str,
) -> String {
    help_entry(name, description, 14)
}

/// Align help labels without truncating command names.
pub(crate) fn help_entry(
    name: &str,
    description: &str,
    label_width: usize,
) -> String {
    let width = columns();
    let name_width = name
        .chars()
        .count();
    if name_width <= label_width
        && width >= label_width + 20
    {
        let indent = label_width + 4;
        let words = wrap(
            description,
            width.saturating_sub(indent),
        );
        let mut out = crate::std::format!(
            "  {}{}  {}",
            paint(name, Color::Cyan),
            " ".repeat(label_width - name_width),
            paint(
                words
                    .first()
                    .map(String::as_str)
                    .unwrap_or(""),
                Color::Muted
            )
        );
        for line in words
            .iter()
            .skip(1)
        {
            out.push_str(&crate::std::format!(
                "\n{}{}",
                " ".repeat(indent),
                paint(line, Color::Muted)
            ));
        }
        return out;
    }
    let words =
        wrap(description, width.saturating_sub(6));
    let mut out = crate::std::format!(
        "  {}",
        paint(name, Color::Cyan)
    );
    for line in words {
        out.push_str(&crate::std::format!(
            "\n      {}",
            paint(&line, Color::Muted)
        ));
    }
    out
}

/// Current terminal width, honoring the conventional
/// `COLUMNS` setting.
pub fn columns() -> usize {
    let terminal_width = if io::stdout().is_terminal()
        || io::stderr().is_terminal()
    {
        crate::crossterm::terminal::size()
            .ok()
            .map(|(width, _)| usize::from(width))
            .filter(|width| (40..=100).contains(width))
    } else {
        None
    };
    terminal_width
        .or_else(configured_columns)
        .unwrap_or(80)
        .clamp(40, 100)
}

/// Read the terminal width from its environment.
fn configured_columns() -> Option<usize> {
    crate::std::env::var("COLUMNS")
        .ok()
        .and_then(|value| {
            value
                .parse::<usize>()
                .ok()
        })
        .filter(|width| (40..=100).contains(width))
}

/// Wrap terminal text to the available width.
fn wrap(value: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in value.split_whitespace() {
        let added = word
            .chars()
            .count()
            + if line.is_empty() { 0 } else { 1 };
        if !line.is_empty()
            && line
                .chars()
                .count()
                + added
                > width
        {
            lines.push(line);
            line = String::new();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Write a green success line.
pub fn success(message: &str) {
    echo(message, OutputStyle::Success);
}

/// Write a cyan informational line.
pub fn info(message: &str) {
    emit_status(message, OutputStyle::Info);
}

/// Write a yellow warning line to stderr.
pub fn warning(message: &str) {
    emit_status(message, OutputStyle::Warning);
}

/// Write a red error line to stderr.
pub fn error(message: &str) {
    emit_status(message, OutputStyle::Error);
}

/// Display a titled callout using portable terminal
/// formatting.
pub fn callout(label: &str, content: &str) {
    let width = columns();
    eprintln!(
        "{}\n{}\n{content}",
        paint(label, Color::Accent),
        paint(
            &"-".repeat(
                width.min(
                    label
                        .chars()
                        .count()
                        .max(
                            content
                                .chars()
                                .count()
                        )
                )
            ),
            Color::Muted
        )
    );
}

/// Ask for a required or optional text value with a
/// default.
pub fn text(
    label: &str,
    placeholder: Option<&str>,
    default: Option<&str>,
    required: bool,
) -> Result<String, Error> {
    if !interactive() {
        return Err(Error::usage(
            "Interactive terminal required.",
        ));
    }
    if cursor_controls_enabled() {
        return crate::prompt::text(
            label,
            placeholder,
            default,
            required,
        );
    }
    let hint = placeholder.unwrap_or("");
    let fallback = default.unwrap_or("");
    eprint!(
        "{}{}{}: ",
        paint_error(label, Color::Cyan),
        if hint.is_empty() { "" } else { " (" },
        if hint.is_empty() {
            String::new()
        } else {
            crate::std::format!(
                "{}{}",
                paint_error(hint, Color::Muted),
                ")"
            )
        }
    );
    if !fallback.is_empty() {
        eprint!(
            "[{}] ",
            paint_error(fallback, Color::Muted)
        );
    }
    io::stderr()
        .flush()
        .map_err(|error| error.to_string())?;
    let mut value = String::new();
    let read = io::stdin()
        .read_line(&mut value)
        .map_err(|error| error.to_string())?;
    if read == 0 {
        return Err(Error::cancelled("Cancelled"));
    }
    let value = value
        .trim()
        .to_string();
    let resolved = if value.is_empty() {
        fallback.to_string()
    } else {
        value
    };
    if required && resolved.is_empty() {
        return Err(Error::usage(
            "a value is required",
        ));
    }
    Ok(resolved)
}

/// Ask a yes/no question.
pub fn confirm(
    label: &str,
    default: bool,
) -> Result<bool, Error> {
    if cursor_controls_enabled() {
        return crate::prompt::confirm(label, default);
    }
    let marker = if default { "Y/n" } else { "y/N" };
    let answer = text(
        &crate::std::format!(
            "{label} [{}]",
            paint_error(marker, Color::Muted)
        ),
        None,
        None,
        false,
    )?;
    match answer
        .to_lowercase()
        .as_str()
    {
        "y" | "yes" => Ok(true),
        "n" | "no" => Ok(false),
        "q" => Err(Error::cancelled("Cancelled")),
        "" => Ok(default),
        _ => Err(Error::usage("answer with yes or no")),
    }
}

/// Choose one option with arrow keys, or by number in a
/// non-interactive terminal.
pub fn select(
    label: &str,
    options: &[&str],
    default: usize,
) -> Result<usize, Error> {
    if !interactive() {
        return Err(Error::usage(
            "Interactive terminal required.",
        ));
    }
    if options.is_empty() {
        return Err(Error::usage(
            "select requires at least one option",
        ));
    }
    if default >= options.len() {
        return Err(Error::usage(
            "default choice is outside the available range",
        ));
    }
    if cursor_controls_enabled() {
        return crate::prompt::select(
            label, options, default,
        );
    }
    eprintln!("{}", paint_error(label, Color::Accent));
    for (index, option) in options
        .iter()
        .enumerate()
    {
        eprintln!(
            "  {}  {option}",
            paint_error(
                &crate::std::format!("{}.", index + 1),
                Color::Cyan
            )
        );
    }
    let answer = text(
        "Choice",
        Some("enter a number"),
        Some(&crate::std::format!("{}", default + 1)),
        true,
    )?;
    if answer == "q" {
        return Err(Error::cancelled("Cancelled"));
    }
    let selected = answer
        .parse::<usize>()
        .map_err(|_| {
            Error::usage(
                "Expected a valid choice number.",
            )
        })?;
    if selected == 0 || selected > options.len() {
        return Err(Error::usage(
            "choice is outside the available range",
        ));
    }
    Ok(selected - 1)
}

/// Select an enabled choice and show disabled rows.
pub fn select_with_disabled(
    label: &str,
    options: &[&str],
    disabled: &[&str],
    default: usize,
) -> Result<usize, Error> {
    if !interactive()
        || options.is_empty()
        || default >= options.len()
    {
        return Err(Error::usage(
            "Valid interactive choices required",
        ));
    }
    if cursor_controls_enabled() {
        return crate::prompt::select_with_disabled(
            label, options, disabled, default,
        );
    }
    for item in disabled {
        eprintln!(
            "{}",
            paint_error(
                &crate::std::format!("(-) {item}"),
                Color::Muted
            )
        );
    }
    select(label, options, default)
}

/// Choose any number of options with arrows and the
/// space bar.
pub fn multiselect(
    label: &str,
    options: &[&str],
    defaults: &[usize],
) -> Result<Vec<usize>, Error> {
    if !interactive() {
        return Err(Error::usage(
            "Interactive terminal required.",
        ));
    }
    if options.is_empty() {
        return Err(Error::usage(
            "multiselect requires at least one option",
        ));
    }
    if !cursor_controls_enabled() {
        return Err(Error::usage(
            "multiselect requires an interactive terminal with cursor controls",
        ));
    }
    if defaults
        .iter()
        .any(|index| *index >= options.len())
    {
        return Err(Error::usage(
            "a default selection is outside the available range",
        ));
    }
    crate::prompt::multiselect(label, options, defaults)
}

/// Display a simple aligned table.
pub fn table(headers: &[&str], rows: &[Vec<String>]) {
    if headers.is_empty() || rows.is_empty() {
        info("No results.");
        return;
    }
    let count = headers.len();
    let mut widths = headers
        .iter()
        .map(|header| {
            header
                .chars()
                .count()
        })
        .collect::<Vec<_>>();
    for row in rows {
        for (index, width) in widths
            .iter_mut()
            .enumerate()
            .take(count.saturating_sub(1))
        {
            if let Some(value) = row.get(index) {
                *width = (*width).max(
                    value
                        .chars()
                        .count(),
                );
            }
        }
    }
    let fixed = widths
        .iter()
        .take(count - 1)
        .sum::<usize>()
        + 2 * (count - 1);
    let available = columns().saturating_sub(fixed);
    if available < widths[count - 1].max(10) {
        for (index, row) in rows
            .iter()
            .enumerate()
        {
            if index != 0 {
                let _ = output("");
            }
            for (field, value) in headers
                .iter()
                .zip(row.iter())
            {
                let _ = output(&crate::std::format!(
                    "{field}: {value}"
                ));
            }
        }
        return;
    }
    widths[count - 1] = available;
    let header = headers
        .iter()
        .map(|v| String::from(*v))
        .collect::<Vec<_>>();
    for row in crate::core::iter::once(&header)
        .chain(rows.iter())
    {
        let mut line = String::new();
        for (index, width) in widths
            .iter()
            .enumerate()
            .take(count - 1)
        {
            let value = row
                .get(index)
                .map(String::as_str)
                .unwrap_or("");
            line.push_str(value);
            line.push_str(
                &" ".repeat(
                    width.saturating_sub(
                        value
                            .chars()
                            .count(),
                    ) + 2,
                ),
            );
        }
        let last = row
            .get(count - 1)
            .map(String::as_str)
            .unwrap_or("");
        let mut wrapped =
            wrap(last, available).into_iter();
        line.push_str(
            &wrapped
                .next()
                .unwrap_or_default(),
        );
        let _ = output(&line);
        for continuation in wrapped {
            let _ = output(&crate::std::format!(
                "{}{continuation}",
                " ".repeat(fixed)
            ));
        }
    }
}
