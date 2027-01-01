//! Interactive components and prompt state.

mod frame;
mod theme;
use self::theme::PromptTheme;
use crate::{Error, cliclack};
use ::std::io;
use ::std::iter::Iterator;
use ::std::option::Option::{self, Some};
use ::std::result::Result::{self, Err, Ok};
use ::std::string::{String, ToString};
use ::std::vec::Vec;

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
    cliclack::set_theme(PromptTheme {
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
    select_with_disabled(label, options, &[], default)
}

/// Display unavailable items without making them choices.
pub(crate) fn select_with_disabled(
    label: &str,
    options: &[&str],
    disabled: &[&str],
    default: usize,
) -> Result<usize, Error> {
    ::std::eprintln!();
    cliclack::set_theme(PromptTheme {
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
