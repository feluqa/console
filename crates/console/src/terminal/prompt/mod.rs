//! Interactive components and prompt state.

mod frame;
pub(super) mod options;
mod theme;
use self::frame::Frame;
use self::options::{
    Confirm, MultiSelect, Select, TextInput,
};
use self::theme::PromptTheme;
use crate::terminal::{Color, paint_error};
use crate::{Error, cliclack};
use ::std::io;
use ::std::iter::Iterator;
use ::std::option::Option::{self, Some};
use ::std::result::Result::{self, Err, Ok};
use ::std::string::{String, ToString};
use ::std::sync::atomic::{AtomicBool, Ordering};
use ::std::vec::Vec;

/// Convert interrupted prompts into typed cancellation.
fn answer<T>(value: io::Result<T>) -> Result<T, Error> {
    match value {
        Ok(value) => {
            CONTINUING.store(true, Ordering::Relaxed);
            Ok(value)
        }
        Err(error)
            if error.kind()
                == io::ErrorKind::Interrupted =>
        {
            // Console owns the sole cancellation
            // diagnostic.
            Err(Error::cancelled("Cancelled"))
        }
        Err(error) => {
            Err(Error::failure(error.to_string()))
        }
    }
}

/// Track whether the next prompt continues a sequence.
static CONTINUING: AtomicBool = AtomicBool::new(false);

/// Close the prompt sequence before ordinary output.
pub(super) fn reset_sequence() {
    CONTINUING.store(false, Ordering::Relaxed);
}

/// Draw the first margin or a connecting rail.
fn begin_prompt(disabled: &[&str], hint: Option<&str>) {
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
    cliclack::set_theme(PromptTheme {
        frame,
        hint: hint.map(ToString::to_string),
        disabled: disabled
            .iter()
            .map(|value| value.to_string())
            .collect(),
    });
}

/// Ask for a value with default and validation.
pub(crate) fn text(
    config: TextInput<'_>,
) -> Result<String, Error> {
    let TextInput {
        label,
        placeholder,
        default,
        required,
        hint,
    } = config;
    begin_prompt(&[], hint);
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
    config: Confirm<'_>,
) -> Result<bool, Error> {
    let Confirm {
        label,
        default,
        hint,
    } = config;
    begin_prompt(&[], hint);
    answer(
        cliclack::confirm(label)
            .initial_value(default)
            .interact(),
    )
}

/// Navigate enabled choices and display unavailable ones.
pub(crate) fn select(
    config: Select<'_>,
) -> Result<usize, Error> {
    let Select {
        label,
        options,
        disabled,
        default,
        hint,
    } = config;
    begin_prompt(disabled, hint);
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
    config: MultiSelect<'_>,
) -> Result<Vec<usize>, Error> {
    let MultiSelect {
        label,
        options,
        defaults,
        hint,
    } = config;
    begin_prompt(&[], hint);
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
