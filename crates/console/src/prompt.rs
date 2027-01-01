//! Laravel-style interactive components using ASCII.
//!
//! The same prompt engine handles editing, selection,
//! validation, pagination and cancellation. Only the
//! presentation is customized for Feluqa Console.

use crate::cliclack::{
    self, StringCursor, Theme, ThemeState,
};
use crate::prompt_style::{self, Style};
use crate::{
    Error,
    terminal::{self, Color, paint_error},
};
use ::std::cmp::Ord;
use ::std::format;
use ::std::io::{self, IsTerminal};
use ::std::iter::Iterator;
use ::std::option::Option::{self, Some};
use ::std::result::Result::{self, Err, Ok};
use ::std::string::{String, ToString};
use ::std::vec::Vec;

/// Theme limited to printable ASCII frame characters.
struct AsciiTheme {
    disabled: Vec<String>,
}

/// Match Laravel's compact box size, adapting to width.
fn width() -> usize {
    terminal::columns()
        .min(68)
        .max(8)
}

/// Right-pad without counting ANSI control sequences.
fn pad(value: &str, size: usize) -> String {
    format!(
        "{value}{}",
        " ".repeat(size.saturating_sub(
            prompt_style::measure_text_width(value)
        ))
    )
}

/// Render one row inside the prompt frame.
fn row(value: &str) -> String {
    format!(
        "{}  {}{}\n",
        paint_error("|", Color::Muted),
        pad(value, width().saturating_sub(4)),
        paint_error("|", Color::Muted)
    )
}

/// Use the console's stream-specific color settings.
fn style() -> Style {
    Style::new().force_styling(terminal::colors(
        io::stderr().is_terminal(),
    ))
}

impl Theme for AsciiTheme {
    fn state_symbol(
        &self,
        state: &ThemeState,
    ) -> String {
        match state {
            ThemeState::Active => {
                paint_error("*", Color::Accent)
            }
            ThemeState::Submit => {
                paint_error("+", Color::Green)
            }
            ThemeState::Error(_) => {
                paint_error("!", Color::Yellow)
            }
            ThemeState::Cancel => {
                paint_error("x", Color::Red)
            }
        }
    }
    fn format_header(
        &self,
        state: &ThemeState,
        prompt: &str,
    ) -> String {
        let title = format!(
            "{}  {} ",
            self.state_symbol(state),
            paint_error(prompt, Color::Muted)
        );
        let n = width().saturating_sub(
            prompt_style::measure_text_width(&title)
                + 1,
        );
        format!(
            "{title}{}\n",
            paint_error(
                &format!("{}+", "-".repeat(n)),
                Color::Muted
            )
        )
    }
    fn format_footer_with_message(
        &self,
        state: &ThemeState,
        _message: &str,
    ) -> String {
        let disabled = if ::std::matches!(
            state,
            ThemeState::Active | ThemeState::Error(_)
        ) {
            self.disabled
                .iter()
                .map(|label| {
                    row(&paint_error(
                        &format!("  (-) {label}"),
                        Color::Muted,
                    ))
                })
                .collect::<String>()
        } else {
            String::new()
        };
        let bottom = paint_error(
            &format!(
                "+{}+",
                "-".repeat(width().saturating_sub(2))
            ),
            Color::Muted,
        );
        match state {
            ThemeState::Error(error)
                if !error.is_empty() =>
            {
                format!(
                    "{disabled}{bottom}\n|  {}\n",
                    paint_error(error, Color::Yellow)
                )
            }
            _ => format!("{disabled}{bottom}\n"),
        }
    }
    fn format_scroll_indicator(
        &self,
        _: &ThemeState,
        above: bool,
        below: bool,
    ) -> String {
        if !above && !below {
            return String::new();
        }
        format!(
            "{} / {}",
            if above { "^" } else { " " },
            if below { "v" } else { " " }
        )
    }
    fn input_style(&self, state: &ThemeState) -> Style {
        if ::std::matches!(state, ThemeState::Cancel) {
            style()
                .dim()
                .strikethrough()
        } else {
            style()
        }
    }
    fn placeholder_style(
        &self,
        _: &ThemeState,
    ) -> Style {
        style().dim()
    }
    fn cursor_with_style(
        &self,
        cursor: &StringCursor,
        tone: &Style,
    ) -> String {
        let (left, cursor, right) = cursor.split();
        format!(
            "{}{}{}",
            tone.apply_to(left),
            style()
                .reverse()
                .apply_to(cursor),
            tone.apply_to(right)
        )
    }
    fn format_input(
        &self,
        state: &ThemeState,
        cursor: &StringCursor,
    ) -> String {
        let tone = self.input_style(state);
        if ::std::matches!(
            state,
            ThemeState::Active | ThemeState::Error(_)
        ) {
            row(&self.cursor_with_style(cursor, &tone))
        } else {
            row(&tone
                .apply_to(cursor.to_string())
                .to_string())
        }
    }
    fn format_placeholder(
        &self,
        state: &ThemeState,
        cursor: &StringCursor,
    ) -> String {
        if ::std::matches!(
            state,
            ThemeState::Active | ThemeState::Error(_)
        ) {
            row(&self.cursor_with_style(
                cursor,
                &self.placeholder_style(state),
            ))
        } else {
            row("")
        }
    }
    fn format_confirm(
        &self,
        state: &ThemeState,
        confirm: bool,
    ) -> String {
        if ::std::matches!(
            state,
            ThemeState::Submit | ThemeState::Cancel
        ) {
            return row(if confirm {
                "Yes"
            } else {
                "No"
            });
        }
        let value = if confirm {
            format!(
                "{} / {}",
                paint_error("(*) Yes", Color::Accent),
                paint_error("( ) No", Color::Muted)
            )
        } else {
            format!(
                "{} / {}",
                paint_error("( ) Yes", Color::Muted),
                paint_error("(*) No", Color::Accent)
            )
        };
        row(&value)
    }
    fn format_select_item(
        &self,
        state: &ThemeState,
        selected: bool,
        label: &str,
        hint: &str,
    ) -> String {
        match state {
            ThemeState::Submit | ThemeState::Cancel
                if !selected =>
            {
                String::new()
            }
            ThemeState::Submit | ThemeState::Cancel => {
                row(label)
            }
            _ if selected => {
                let option = format!(
                    "{} {label}",
                    paint_error("> (*)", Color::Accent)
                );
                let room = width().saturating_sub(
                    prompt_style::measure_text_width(
                        &option,
                    ) + 6,
                );
                let hint = if hint.is_empty()
                    || prompt_style::measure_text_width(
                        hint,
                    ) > room
                {
                    String::new()
                } else {
                    format!("{}{}"," ".repeat(room-prompt_style::measure_text_width(hint)),paint_error(hint,Color::Muted))
                };
                row(&format!("{option}{hint}"))
            }
            _ => row(&paint_error(
                &format!("  ( ) {label}"),
                Color::Muted,
            )),
        }
    }
    fn format_multiselect_item(
        &self,
        state: &ThemeState,
        selected: bool,
        active: bool,
        label: &str,
        _hint: &str,
    ) -> String {
        if ::std::matches!(
            state,
            ThemeState::Submit | ThemeState::Cancel
        ) {
            return if selected {
                row(label)
            } else {
                String::new()
            };
        }
        let mark = if selected { "[x]" } else { "[ ]" };
        let value = format!(
            "{} {mark} {label}",
            if active { ">" } else { " " }
        );
        row(&paint_error(
            &value,
            if active {
                Color::Accent
            } else {
                Color::Muted
            },
        ))
    }
}

/// Convert interrupted prompts into typed cancellation.
fn answer<T>(value: io::Result<T>) -> Result<T, Error> {
    match value {
        Ok(value) => Ok(value),
        Err(error)
            if error.kind()
                == io::ErrorKind::Interrupted =>
        {
            // Console owns the sole cancellation diagnostic.
            Err(Error::cancelled("Cancelled"))
        }
        Err(error) => {
            Err(Error::failure(error.to_string()))
        }
    }
}

/// Separate successive prompts from preceding output.
fn begin_prompt() {
    ::std::eprintln!();
    cliclack::set_theme(AsciiTheme {
        disabled: Vec::new(),
    });
}

/// Ask for a value with default and validation.
pub(crate) fn text(
    label: &str,
    placeholder: Option<&str>,
    default: Option<&str>,
    required: bool,
) -> Result<String, Error> {
    begin_prompt();
    let mut input =
        cliclack::input(label).required(required);
    if let Some(default) = default {
        input = input.default_input(default);
    }
    if let Some(placeholder) = placeholder {
        input = input.placeholder(placeholder);
    }
    answer(input.interact())
}

/// Ask a yes or no question using the same engine.
pub(crate) fn confirm(
    label: &str,
    default: bool,
) -> Result<bool, Error> {
    begin_prompt();
    answer(
        cliclack::confirm(label)
            .initial_value(default)
            .interact(),
    )
}

/// Navigate a single-choice list with arrow keys.
pub(crate) fn select(
    label: &str,
    options: &[&str],
    default: usize,
) -> Result<usize, Error> {
    begin_prompt();
    let mut prompt =
        cliclack::select(label).initial_value(default);
    for (index, option) in options
        .iter()
        .enumerate()
    {
        prompt = prompt.item(index, *option, "");
    }
    answer(prompt.interact())
}

/// Display unavailable items without making them choices.
pub(crate) fn select_with_disabled(
    label: &str,
    options: &[&str],
    disabled: &[&str],
    default: usize,
) -> Result<usize, Error> {
    ::std::eprintln!();
    cliclack::set_theme(AsciiTheme {
        disabled: disabled
            .iter()
            .map(|value| value.to_string())
            .collect(),
    });
    // Disabled items are never registered as options.
    let mut prompt =
        cliclack::select(label).initial_value(default);
    for (index, option) in options
        .iter()
        .enumerate()
    {
        prompt = prompt.item(index, *option, "");
    }
    answer(prompt.interact())
}

/// Navigate and toggle multiple choices.
pub(crate) fn multiselect(
    label: &str,
    options: &[&str],
    defaults: &[usize],
) -> Result<Vec<usize>, Error> {
    begin_prompt();
    let mut prompt = cliclack::multiselect(label)
        .initial_values(defaults.to_vec())
        .required(false);
    for (index, option) in options
        .iter()
        .enumerate()
    {
        prompt = prompt.item(index, *option, "");
    }
    answer(prompt.interact())
}
