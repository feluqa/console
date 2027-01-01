#![no_implicit_prelude]

use crate::error::Error;
#[cfg(feature = "graphics")]
mod graphics;
#[cfg(feature = "graphics")]
pub use graphics::{
    ImageBanner, ImageSource, TerminalImage, banner,
    image,
};
mod prompt;
pub(crate) mod screen;
pub mod stepper;
mod timer;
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
pub use prompt::options::{
    Confirm, Input, MultiSelect, Select, TextInput,
    input,
};
pub use timer::Timer;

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
    /// Readable secondary text.
    Muted,
    /// Application-specific RGB foreground color.
    Rgb(u8, u8, u8),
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

/// Interaction policy selected when a console starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Interactive menus and visual presentation.
    Human,
    /// Explicit arguments and plain output.
    Agent,
}

static AGENT: ::std::sync::atomic::AtomicBool =
    ::std::sync::atomic::AtomicBool::new(false);

/// Read the current interaction policy.
pub fn mode() -> Mode {
    if AGENT
        .load(::std::sync::atomic::Ordering::Relaxed)
    {
        Mode::Agent
    } else {
        Mode::Human
    }
}

/// Restore the previous policy when a console exits.
pub(crate) struct ModeGuard(bool);

impl ::std::ops::Drop for ModeGuard {
    fn drop(&mut self) {
        AGENT.store(
            self.0,
            ::std::sync::atomic::Ordering::Relaxed,
        );
    }
}

pub(crate) fn use_mode(mode: Mode) -> ModeGuard {
    ModeGuard(AGENT.swap(
        mode == Mode::Agent,
        ::std::sync::atomic::Ordering::Relaxed,
    ))
}

/// Whether stdin and stdout are interactive terminals.
pub fn interactive() -> bool {
    mode() == Mode::Human
        && io::stdin().is_terminal()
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
    mode() == Mode::Human
        && terminal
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
    if !enabled || screen::active() {
        return String::from(value);
    }
    let (rgb, indexed, legacy) = match color {
        Color::Accent => ((80, 175, 222), 75, 94),
        Color::Cyan => ((40, 200, 184), 43, 36),
        Color::Green => ((75, 205, 130), 78, 32),
        Color::Yellow => ((245, 190, 76), 215, 33),
        Color::Red => ((241, 111, 111), 203, 31),
        Color::Muted => ((165, 170, 178), 248, 37),
        Color::Rgb(r, g, b) => {
            let cube = |value: u8| {
                (u16::from(value) * 5 + 127) / 255
            };
            let indexed = 16
                + 36 * cube(r)
                + 6 * cube(g)
                + cube(b);
            let legacy = 30
                + u16::from(r >= 128)
                + 2 * u16::from(g >= 128)
                + 4 * u16::from(b >= 128);
            ((r, g, b), indexed, legacy)
        }
    };
    let term = crate::std::env::var("TERM")
        .unwrap_or_default();
    let truecolor = crate::std::env::var("COLORTERM")
        .is_ok_and(|value| {
            value == "truecolor" || value == "24bit"
        })
        || crate::std::env::var_os("KONSOLE_VERSION")
            .is_some()
        || term.contains("kitty");
    let code = if truecolor {
        let (r, g, b) = rgb;
        crate::std::format!("38;2;{r};{g};{b}")
    } else if term.contains("256color") {
        crate::std::format!("38;5;{indexed}")
    } else {
        legacy.to_string()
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
fn status_block(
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
fn badge(label: &str, style: OutputStyle) -> String {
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
    if screen::active() {
        return screen::append(message);
    }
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
    if screen::active() {
        let _ = screen::status(message, style);
        return;
    }
    eprint!("{}", status_block(message, style));
    let _ = io::stderr().flush();
}

/// Write a blank line.
pub fn blank_line() {
    if screen::active() {
        let _ = screen::append("");
        return;
    }
    println!();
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
            .filter(|width| *width > 0)
    } else {
        None
    };
    terminal_width
        .or_else(configured_columns)
        .unwrap_or(80)
        .clamp(6, 160)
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
        .filter(|width| *width > 0)
}

/// Wrap terminal text to the available width.
pub(crate) fn wrap(
    value: &str,
    width: usize,
) -> Vec<String> {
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
    if screen::active() {
        let _ = screen::append(&crate::std::format!(
            "{label}\n{content}"
        ));
        return;
    }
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
pub(crate) fn text(
    config: TextInput<'_>,
) -> Result<String, Error> {
    if !interactive() {
        return Err(Error::usage(
            "Interactive terminal required.",
        ));
    }
    if cursor_controls_enabled() {
        return prompt::text(config);
    }
    let TextInput {
        label,
        placeholder,
        default,
        required,
        hint,
    } = config;
    if let Some(hint) = hint {
        eprintln!(
            "{}",
            paint_error(hint, Color::Muted)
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
pub(crate) fn confirm(
    config: Confirm<'_>,
) -> Result<bool, Error> {
    if cursor_controls_enabled() {
        return prompt::confirm(config);
    }
    let Confirm {
        label,
        default,
        hint,
    } = config;
    let marker = if default { "Y/n" } else { "y/N" };
    let answer = text(TextInput {
        label: &crate::std::format!(
            "{label} [{}]",
            paint_error(marker, Color::Muted)
        ),
        placeholder: None,
        default: None,
        required: false,
        hint,
    })?;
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
pub(crate) fn select(
    config: Select<'_>,
) -> Result<usize, Error> {
    if !interactive() {
        return Err(Error::usage(
            "Interactive terminal required.",
        ));
    }
    if config
        .options
        .is_empty()
        || config.default
            >= config
                .options
                .len()
    {
        return Err(Error::usage(
            "Invalid choices or default selection",
        ));
    }
    if cursor_controls_enabled() {
        return prompt::select(config);
    }
    let Select {
        label,
        options,
        disabled,
        default,
        hint,
    } = config;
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
    for item in disabled {
        eprintln!(
            "{}",
            paint_error(
                &crate::std::format!("(-) {item}"),
                Color::Muted,
            )
        );
    }
    let answer = text(TextInput {
        label: "Choice",
        placeholder: Some("enter a number"),
        default: Some(&crate::std::format!(
            "{}",
            default + 1
        )),
        required: true,
        hint,
    })?;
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

/// Choose any number of options with arrows and the
/// space bar.
pub(crate) fn multiselect(
    config: MultiSelect<'_>,
) -> Result<Vec<usize>, Error> {
    if !interactive() {
        return Err(Error::usage(
            "Interactive terminal required.",
        ));
    }
    if config
        .options
        .is_empty()
    {
        return Err(Error::usage(
            "multiselect requires at least one option",
        ));
    }
    if !cursor_controls_enabled() {
        return Err(Error::usage(
            "multiselect requires an interactive terminal with cursor controls",
        ));
    }
    if config
        .defaults
        .iter()
        .any(|index| {
            *index
                >= config
                    .options
                    .len()
        })
    {
        return Err(Error::usage(
            "a default selection is outside the available range",
        ));
    }
    prompt::multiselect(config)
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

/// Temporarily give a native operation the terminal.
/// Interactive pages are restored when it returns.
pub fn with_terminal<T>(
    action: impl ::std::ops::FnOnce() -> Result<T, Error>,
) -> Result<T, Error> {
    screen::handoff(action)
}

/// Present a direct interactive command within its
/// declared product identity. Agent calls keep streams.
pub fn with_page<T>(
    welcome: &crate::Welcome,
    operation: impl ::std::ops::FnOnce() -> Result<T, Error>,
) -> Result<T, Error> {
    if !cursor_controls_enabled()
        || !io::stdout().is_terminal()
    {
        return operation();
    }
    screen::page(welcome, operation)
}
