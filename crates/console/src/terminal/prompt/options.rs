//! Named configuration for interactive inputs.

use crate::Error;
use ::std::option::Option;
use ::std::result::Result;
use ::std::string::String;
use ::std::vec::Vec;

/// Text field configuration.
pub struct TextInput<'a> {
    /// Field title.
    pub label: &'a str,
    /// Example displayed while the field is empty.
    pub placeholder: Option<&'a str>,
    /// Value accepted when the field is left empty.
    pub default: Option<&'a str>,
    /// Reject an empty answer.
    pub required: bool,
    /// Explanatory text inside the field.
    pub hint: Option<&'a str>,
}

/// Single-choice field configuration.
pub struct Select<'a> {
    /// Field title.
    pub label: &'a str,
    /// Available choices.
    pub options: &'a [&'a str],
    /// Unavailable choices displayed without focus.
    pub disabled: &'a [&'a str],
    /// Initially selected index.
    pub default: usize,
    /// Explanatory text inside the field.
    pub hint: Option<&'a str>,
}

/// Yes or no field configuration.
pub struct Confirm<'a> {
    /// Field title.
    pub label: &'a str,
    /// Initially selected answer.
    pub default: bool,
    /// Explanatory text inside the field.
    pub hint: Option<&'a str>,
}

/// Multiple-choice field configuration.
pub struct MultiSelect<'a> {
    /// Field title.
    pub label: &'a str,
    /// Available choices.
    pub options: &'a [&'a str],
    /// Initially selected indexes.
    pub defaults: &'a [usize],
    /// Explanatory text inside the field.
    pub hint: Option<&'a str>,
}

/// A typed interactive field and its answer.
pub trait Input {
    /// Answer returned when the field is accepted.
    type Answer;

    /// Read this field through the console renderer.
    fn interact(self) -> Result<Self::Answer, Error>;
}

impl Input for TextInput<'_> {
    type Answer = String;

    fn interact(self) -> Result<String, Error> {
        crate::terminal::text(self)
    }
}

impl Input for Select<'_> {
    type Answer = usize;

    fn interact(self) -> Result<usize, Error> {
        crate::terminal::select(self)
    }
}

impl Input for Confirm<'_> {
    type Answer = bool;

    fn interact(self) -> Result<bool, Error> {
        crate::terminal::confirm(self)
    }
}

impl Input for MultiSelect<'_> {
    type Answer = Vec<usize>;

    fn interact(self) -> Result<Vec<usize>, Error> {
        crate::terminal::multiselect(self)
    }
}

/// Display an input and return its typed answer.
pub fn input<I: Input>(
    field: I,
) -> Result<I::Answer, Error> {
    field.interact()
}
