//! Typed command failures and exit statuses.

use crate::terminal::{self, Color};
use ::std::convert::{From, Into};
use ::std::fmt::{self, Display, Formatter};
use ::std::option::Option::{self, None, Some};
use ::std::process::ExitCode;
use ::std::string::String;
use ::std::vec::Vec;
use ::std::{eprintln, write};

/// Why a command did not succeed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An operation failed.
    Failure,
    /// The invocation was invalid.
    Usage,
    /// The operation was cancelled.
    Cancelled,
}

/// A diagnostic rendered once by the dispatcher.
#[derive(Clone, Debug)]
pub struct Error {
    kind: Kind,
    back_to_menu: bool,
    message: String,
    hint: Option<String>,
    path: Vec<String>,
    summary: Option<String>,
}

impl Error {
    /// Construct an operational failure.
    pub fn failure(message: impl Into<String>) -> Self {
        Self::new(Kind::Failure, message)
    }
    /// Construct an invalid-invocation error.
    pub fn usage(message: impl Into<String>) -> Self {
        Self::new(Kind::Usage, message)
    }
    /// Construct a cooperative cancellation.
    pub fn cancelled(
        message: impl Into<String>,
    ) -> Self {
        Self::new(Kind::Cancelled, message)
    }
    /// Unwind only the active human command to its menu.
    pub(crate) fn back_to_menu() -> Self {
        let mut error = Self::cancelled("Cancelled");
        error.back_to_menu = true;
        error
    }

    pub(crate) fn returns_to_menu(&self) -> bool {
        self.back_to_menu
    }

    /// Initialize a typed diagnostic.
    fn new(
        kind: Kind,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            back_to_menu: false,
            message: message.into(),
            hint: None,
            path: Vec::new(),
            summary: None,
        }
    }
    /// Attach a useful corrective action.
    pub fn hint(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.hint = Some(value.into());
        self
    }
    /// Return the category of failure.
    pub fn kind(&self) -> Kind {
        self.kind
    }
    /// Attach the enclosing step to the diagnostic.
    pub(crate) fn enclosing(
        mut self,
        label: &str,
    ) -> Self {
        self.path
            .insert(0, String::from(label));
        self
    }
    /// Attach the root sequence outcome.
    pub(crate) fn summary(
        mut self,
        text: String,
    ) -> Self {
        self.summary = Some(text);
        self
    }
    /// Render the diagnosis once and choose its status.
    pub fn finish(&self) -> ExitCode {
        let (mark, color, code) = match self.kind {
            Kind::Failure => ("[X]", Color::Red, 1),
            Kind::Usage => ("[X]", Color::Red, 2),
            Kind::Cancelled => {
                ("[--]", Color::Red, 130)
            }
        };
        if !self
            .path
            .is_empty()
        {
            eprintln!();
        }
        if !self
            .message
            .is_empty()
        {
            terminal::diagnostic(
                mark,
                color,
                &self.message,
            );
            if !self
                .path
                .is_empty()
            {
                terminal::detail(
                    "at",
                    &self
                        .path
                        .join(" > "),
                );
            }
            if let Some(hint) = &self.hint {
                terminal::detail("hint", hint);
            }
        }
        if let Some(summary) = &self.summary {
            terminal::info(summary);
        }
        ExitCode::from(code)
    }
}

impl From<String> for Error {
    /// Convert a plain failure message.
    fn from(message: String) -> Self {
        Self::failure(message)
    }
}
impl From<&str> for Error {
    /// Convert a borrowed failure message.
    fn from(message: &str) -> Self {
        Self::failure(message)
    }
}
impl Display for Error {
    /// Display the concise diagnostic message.
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}
