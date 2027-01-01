//! The prompt presentation, independent of interaction.

use super::frame::Frame;
use crate::{
    cliclack::{StringCursor, Theme, ThemeState},
    prompt_style::{self, Style},
    terminal::{self, Color, paint_error},
};
use ::std::cmp::Ord;
use ::std::format;
use ::std::io::{self, IsTerminal};
use ::std::iter::Iterator;
use ::std::option::Option;
use ::std::string::{String, ToString};
use ::std::vec::Vec;

/// Render prompts with the selected border palette.
pub(super) struct PromptTheme {
    pub(super) disabled: Vec<String>,
    pub(super) frame: Frame,
    pub(super) hint: Option<String>,
}

/// Match Laravel's compact box size, adapting to width.
fn width() -> usize {
    terminal::columns()
        .saturating_sub(1)
        .clamp(6, 68)
}

/// Right-pad without counting ANSI control sequences.
fn pad(value: &str, size: usize) -> String {
    let visible =
        prompt_style::truncate_str(value, size, "");
    format!(
        "{visible}{}",
        " ".repeat(size.saturating_sub(
            prompt_style::measure_text_width(&visible)
        ))
    )
}

/// Use the console's stream-specific color settings.
fn style() -> Style {
    Style::new().force_styling(terminal::colors(
        io::stderr().is_terminal(),
    ))
}

impl PromptTheme {
    /// Render one row inside the prompt frame.
    fn row(&self, value: &str) -> String {
        format!(
            "{}  {}{}\n",
            paint_error(
                self.frame
                    .rail,
                Color::Muted
            ),
            pad(value, width().saturating_sub(4)),
            paint_error(
                self.frame
                    .rail,
                Color::Muted
            )
        )
    }
}

impl Theme for PromptTheme {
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
            paint_error(
                &prompt_style::truncate_str(
                    prompt,
                    width().saturating_sub(5),
                    "",
                ),
                Color::Muted,
            )
        );
        let n = width().saturating_sub(
            prompt_style::measure_text_width(&title)
                + 1,
        );
        format!(
            "{title}{}\n",
            paint_error(
                &format!(
                    "{}{}",
                    self.frame
                        .rule
                        .repeat(n),
                    self.frame
                        .top_right
                ),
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
                    self.row(&paint_error(
                        &format!("  (-) {label}"),
                        Color::Muted,
                    ))
                })
                .collect::<String>()
        } else {
            String::new()
        };
        let hint = self
            .hint
            .as_deref()
            .map(|hint| {
                terminal::wrap(
                    hint,
                    width().saturating_sub(4),
                )
                .iter()
                .map(|line| {
                    self.row(&paint_error(
                        line,
                        Color::Muted,
                    ))
                })
                .collect::<String>()
            })
            .unwrap_or_default();
        let bottom = paint_error(
            &format!(
                "{}{}{}",
                self.frame
                    .bottom_left,
                self.frame
                    .rule
                    .repeat(width().saturating_sub(2)),
                self.frame
                    .bottom_right
            ),
            Color::Muted,
        );
        match state {
            ThemeState::Error(error)
                if !error.is_empty() =>
            {
                format!(
                    "{disabled}{hint}{bottom}\n{}  {}\n",
                    self.frame
                        .rail,
                    paint_error(error, Color::Yellow)
                )
            }
            _ => format!("{disabled}{hint}{bottom}\n"),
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
        style().color256(248)
    }
    fn cursor_with_style(
        &self,
        cursor: &StringCursor,
        tone: &Style,
    ) -> String {
        let (mut left, cursor, right) = cursor.split();
        let available = width().saturating_sub(5);
        while prompt_style::measure_text_width(&left)
            > available
        {
            let count = left
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(0);
            if count == 0 {
                break;
            }
            left.drain(..count);
        }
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
            self.row(
                &self.cursor_with_style(cursor, &tone),
            )
        } else {
            self.row(
                &tone
                    .apply_to(cursor.to_string())
                    .to_string(),
            )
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
            self.row(&self.cursor_with_style(
                cursor,
                &self.placeholder_style(state),
            ))
        } else {
            self.row("")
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
            return self.row(if confirm {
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
        self.row(&value)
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
                self.row(label)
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
                    let padding = room.saturating_sub(
                        prompt_style::measure_text_width(hint),
                    );
                    format!(
                        "{}{}",
                        " ".repeat(padding),
                        paint_error(hint, Color::Muted)
                    )
                };
                self.row(&format!("{option}{hint}"))
            }
            _ => self.row(&paint_error(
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
                self.row(label)
            } else {
                String::new()
            };
        }
        let mark = if selected { "[x]" } else { "[ ]" };
        let value = format!(
            "{} {mark} {label}",
            if active { ">" } else { " " }
        );
        self.row(&paint_error(
            &value,
            if active {
                Color::Accent
            } else {
                Color::Muted
            },
        ))
    }
}
