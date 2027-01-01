//! Interactive components and prompt state.

mod fields;
mod frame;
pub(super) mod options;
pub(super) mod session;
mod theme;
use self::frame::Frame;
use self::options::{
    Confirm, MultiSelect, Select, TextInput,
};
use self::theme::PromptTheme;
use crate::Error;
use crate::terminal::{Color, paint_error};
use ::std::iter::Iterator;
use ::std::option::Option;
use ::std::result::Result;
use ::std::string::{String, ToString};
use ::std::sync::atomic::{AtomicBool, Ordering};
use ::std::vec::Vec;

/// Remember accepted fields, not cancelled ones.
fn finish<T>(
    answer: Result<T, Error>,
) -> Result<T, Error> {
    if answer.is_ok() {
        CONTINUING.store(true, Ordering::Relaxed);
    }
    answer
}

/// Track whether the next prompt continues a sequence.
static CONTINUING: AtomicBool = AtomicBool::new(false);

/// Close the prompt sequence before ordinary output.
pub(super) fn reset_sequence() {
    CONTINUING.store(false, Ordering::Relaxed);
}

/// Draw the first margin or a connecting rail.
fn begin_prompt(
    disabled: &[&str],
    hint: Option<&str>,
) -> PromptTheme {
    let frame = Frame::current();
    if CONTINUING.swap(false, Ordering::Relaxed) {
        // Only now is the preceding frame a junction.
        // Reopen its corner and keep the rail continuous.
        if frame.junction != frame.bottom_left {
            ::std::eprint!(
                "\x1b[1A\r{}\x1b[1B\r",
                paint_error(
                    frame.junction,
                    Color::Muted
                )
            );
        }
        ::std::eprintln!(
            "{}",
            paint_error(frame.rail, Color::Muted)
        );
    } else {
        ::std::eprintln!();
    }
    PromptTheme {
        frame,
        hint: hint.map(ToString::to_string),
        disabled: disabled
            .iter()
            .map(|value| value.to_string())
            .collect(),
    }
}

/// Read a text field.
pub(crate) fn text(
    config: TextInput<'_>,
) -> Result<String, Error> {
    let theme = begin_prompt(&[], config.hint);
    let label = config.label;
    finish(session::run(
        label,
        &theme,
        fields::TextField::new(config),
    ))
}

/// Read a confirmation.
pub(crate) fn confirm(
    config: Confirm<'_>,
) -> Result<bool, Error> {
    let theme = begin_prompt(&[], config.hint);
    let label = config.label;
    finish(session::run(
        label,
        &theme,
        fields::ConfirmField::new(config),
    ))
}

/// Read a single selection.
pub(crate) fn select(
    config: Select<'_>,
) -> Result<usize, Error> {
    let theme =
        begin_prompt(config.disabled, config.hint);
    let label = config.label;
    finish(session::run(
        label,
        &theme,
        fields::SelectField::new(config),
    ))
}

/// Read multiple selections.
pub(crate) fn multiselect(
    config: MultiSelect<'_>,
) -> Result<Vec<usize>, Error> {
    let theme = begin_prompt(&[], config.hint);
    let label = config.label;
    finish(session::run(
        label,
        &theme,
        fields::MultiField::new(config),
    ))
}
