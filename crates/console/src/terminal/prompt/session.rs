//! Resize-aware interaction and frame lifecycle.

use super::theme::PromptTheme;
use crate::{Error, cliclack, crossterm, terminal};
use ::crossterm::cursor::{Hide, MoveUp, Show};
use ::crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind,
    KeyModifiers,
};
use ::crossterm::terminal::{
    self as tty, Clear, ClearType,
};
use ::std::cmp::Ord;
use ::std::io::{self, Write};
use ::std::iter::Iterator;
use ::std::ops::Drop;
use ::std::result::Result::{self, Err, Ok};
use ::std::string::{String, ToString};
use ::std::time::Duration;
use cliclack::{Theme, ThemeState};

/// A field transition after a keyboard event.
pub(super) enum Action<T> {
    Edit,
    Submit(T),
    Invalid(String),
}

/// One field owns its state and typed result.
pub(super) trait Field {
    type Answer;

    fn body(
        &self,
        theme: &PromptTheme,
        state: &ThemeState,
    ) -> String;

    fn key(
        &mut self,
        key: KeyEvent,
    ) -> Action<Self::Answer>;
}

/// Restore the terminal even when rendering fails.
struct RawMode;

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = tty::disable_raw_mode();
        let _ = crossterm::execute!(io::stderr(), Show);
    }
}

fn io_error(error: io::Error) -> Error {
    Error::failure(error.to_string())
}

/// Count the reflowed lines at the new terminal width.
fn physical_lines(
    frame: &str,
    columns: usize,
) -> usize {
    frame
        .lines()
        .map(|line| {
            crate::prompt_style::measure_text_width(
                line,
            )
            .max(1)
            .div_ceil(columns.max(1))
        })
        .sum()
}

/// Remove only the current frame and render it anew.
fn redraw(
    output: &mut impl Write,
    previous: &str,
    frame: &str,
    columns: usize,
) -> io::Result<()> {
    let rows = physical_lines(previous, columns);
    if rows > 0 {
        crossterm::queue!(
            output,
            MoveUp(rows.min(u16::MAX as usize) as u16),
            Clear(ClearType::FromCursorDown)
        )?;
    }
    output.write_all(
        frame
            .replace('\n', "\r\n")
            .as_bytes(),
    )?;
    output.flush()
}

/// Draw a complete prompt without splitting its state.
fn frame<F: Field>(
    field: &F,
    theme: &PromptTheme,
    label: &str,
    state: &ThemeState,
) -> String {
    theme.format_header(state, label)
        + &field.body(theme, state)
        + &theme.format_footer(state)
}

/// Read keys and resize events using the same loop.
pub(super) fn run<F: Field>(
    label: &str,
    theme: &PromptTheme,
    mut field: F,
) -> Result<F::Answer, Error> {
    tty::enable_raw_mode().map_err(io_error)?;
    let _guard = RawMode;
    let mut output = io::stderr().lock();
    crossterm::execute!(output, Hide)
        .map_err(io_error)?;
    let mut previous = String::new();
    let mut previous_width = 0;
    let mut state = ThemeState::Active;
    loop {
        let columns = terminal::columns();
        let current =
            frame(&field, theme, label, &state);
        if columns != previous_width
            || current != previous
        {
            redraw(
                &mut output,
                &previous,
                &current,
                columns,
            )
            .map_err(io_error)?;
            previous = current;
            previous_width = columns;
        }
        // Check geometry even if a terminal misses a resize
        // event. No redraw occurs while the frame is unchanged.
        if !event::poll(Duration::from_millis(80))
            .map_err(io_error)?
        {
            continue;
        }
        match event::read().map_err(io_error)? {
            Event::Resize(_, _) => {}
            Event::Key(key)
                if key.kind
                    != KeyEventKind::Release =>
            {
                let cancelled = key.code
                    == KeyCode::Esc
                    || (key.code == KeyCode::Char('c')
                        && key
                            .modifiers
                            .contains(
                                KeyModifiers::CONTROL,
                            ));
                if cancelled {
                    state = ThemeState::Cancel;
                    let current = frame(
                        &field, theme, label, &state,
                    );
                    redraw(
                        &mut output,
                        &previous,
                        &current,
                        terminal::columns(),
                    )
                    .map_err(io_error)?;
                    return Err(Error::cancelled(
                        "Cancelled",
                    ));
                }
                match field.key(key) {
                    Action::Edit => {
                        state = ThemeState::Active
                    }
                    Action::Invalid(message) => {
                        state =
                            ThemeState::Error(message);
                    }
                    Action::Submit(answer) => {
                        state = ThemeState::Submit;
                        let current = frame(
                            &field, theme, label,
                            &state,
                        );
                        redraw(
                            &mut output,
                            &previous,
                            &current,
                            terminal::columns(),
                        )
                        .map_err(io_error)?;
                        return Ok(answer);
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::physical_lines;
    use ::std::assert_eq;

    #[test]
    fn counts_previous_frame_after_resize() {
        assert_eq!(
            physical_lines("1234567890\na\n", 5),
            3
        );
        assert_eq!(
            physical_lines("1234567890\na\n", 20),
            2
        );
    }
}
