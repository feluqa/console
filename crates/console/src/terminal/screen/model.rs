//! Retained presentation state, independent of the TTY.

use ::std::clone::Clone;
use ::std::option::Option;
use ::std::string::{String, ToString};
use ::std::vec::Vec;

/// The visible state of one field.
#[derive(Clone)]
pub(in crate::terminal) struct FieldView {
    pub(in crate::terminal) label: String,
    pub(in crate::terminal) hint: Option<String>,
    pub(in crate::terminal) value: String,
    pub(in crate::terminal) choices: Vec<Choice>,
    pub(in crate::terminal) cursor: Option<usize>,
    pub(in crate::terminal) error: Option<String>,
    pub(in crate::terminal) accepted: bool,
    pub(in crate::terminal) multiple: bool,
}

#[derive(Clone)]
pub(in crate::terminal) struct Choice {
    pub(in crate::terminal) label: String,
    pub(in crate::terminal) focused: bool,
    pub(in crate::terminal) checked: bool,
    pub(in crate::terminal) disabled: bool,
}

pub(super) enum Content {
    Text(String),
    Help(crate::command::HelpDocument),
    Status(String, crate::terminal::OutputStyle),
    Field(FieldView),
}

impl FieldView {
    pub(in crate::terminal) fn new(
        label: &str,
        hint: Option<&str>,
        value: String,
    ) -> Self {
        Self {
            label: label.to_string(),
            hint: hint.map(ToString::to_string),
            value,
            choices: Vec::new(),
            cursor: ::std::option::Option::None,
            error: ::std::option::Option::None,
            accepted: false,
            multiple: false,
        }
    }

    pub(in crate::terminal) fn choice(
        &mut self,
        label: &str,
        focused: bool,
        checked: bool,
        disabled: bool,
    ) {
        self.choices
            .push(Choice {
                label: label.to_string(),
                focused,
                checked,
                disabled,
            });
    }

    pub(in crate::terminal) fn complete(
        mut self,
    ) -> Self {
        self.accepted = true;
        self.choices
            .clear();
        self.cursor = ::std::option::Option::None;
        self.error = ::std::option::Option::None;
        self
    }
}
