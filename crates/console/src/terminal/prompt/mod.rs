//! Typed fields shared by every interactive command.

mod editor;
mod fields;
pub(super) use fields::ConfirmField;
pub(super) mod options;
use self::options::{
    Confirm, MultiSelect, Select, TextInput,
};
use crate::Error;
use crate::terminal::screen::{self, FieldView};
use ::crossterm::event::KeyEvent;
use ::std::option::Option;
use ::std::result::Result;
use ::std::string::String;
use ::std::vec::Vec;

/// A transition of the field state.
pub(super) enum Action<T> {
    Edit,
    Submit(T),
    Invalid(String),
}

/// Editing state and its semantic presentation.
pub(super) trait Field {
    type Answer;
    fn snapshot(
        &self,
        label: &str,
        hint: Option<&str>,
    ) -> FieldView;
    fn key(
        &mut self,
        key: KeyEvent,
    ) -> Action<Self::Answer>;
}

pub(crate) fn text(
    config: TextInput<'_>,
) -> Result<String, Error> {
    screen::field(
        config.label,
        config.hint,
        fields::TextField::new(config),
    )
}

pub(crate) fn confirm(
    config: Confirm<'_>,
) -> Result<bool, Error> {
    screen::field(
        config.label,
        config.hint,
        fields::ConfirmField::new(config),
    )
}

pub(crate) fn select(
    config: Select<'_>,
) -> Result<usize, Error> {
    screen::field(
        config.label,
        config.hint,
        fields::SelectField::new(config),
    )
}

pub(crate) fn multiselect(
    config: MultiSelect<'_>,
) -> Result<Vec<usize>, Error> {
    screen::field(
        config.label,
        config.hint,
        fields::MultiField::new(config),
    )
}
