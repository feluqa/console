#![no_implicit_prelude]
#![deny(unsafe_code)]
#![deny(unused_must_use)]
#![deny(missing_docs)]

//! Reusable command registration, profile selection,
//! argument parsing and terminal I/O.
//!
//! Commands are ordinary compiled Rust functions. The
//! registry sees only commands that the containing
//! product has compiled and linked.

extern crate alloc;
extern crate core;
extern crate crossterm;
extern crate feluqa_console_macros;
#[cfg(feature = "graphics")]
extern crate image;
/// Registration backend used by the command macros.
pub extern crate inventory;
extern crate ratatui;
#[cfg(all(feature = "graphics", unix))]
extern crate rustix;
extern crate self as feluqa_console;
extern crate shlex;
extern crate std;
#[cfg(feature = "build")]
extern crate syn;
extern crate unicode_segmentation;
extern crate unicode_width;

pub use feluqa_console_macros::command;

mod application;
mod command;
mod terminal;
mod tooling;

/// Host registration contract for macro expansion.
pub use application::ConsoleHostDescriptor;
pub(crate) use application::Profiles;
pub use application::{
    ConsoleHost, MakeConsole, Profile, Welcome,
    WelcomeAction,
};
/// Register a product's declared console profiles.
pub mod profile {
    pub use crate::feluqa_console_macros::profile_registry as registry;
}
/// Command registration contract for macro expansion.
pub use command::CommandDescriptor;
pub use command::error::{Error, Kind as ErrorKind};
pub use command::{CommandContext, CommandResult};
pub(crate) use command::{
    CommandRegistry, ParsedCommand, RegistryError,
    error, parse_in_context,
};
pub use terminal::Timer;
pub use terminal::stepper::{Step, Stepper};
#[cfg(feature = "build")]
pub use tooling::build;

pub use terminal::{
    Color, Confirm, Input, Mode, MultiSelect,
    OutputStyle, Select, TextInput, blank_line,
    callout, colors_enabled, columns, echo, error,
    info, input, interactive, mode, output, paint,
    success, table, warning, with_page, with_terminal,
};

#[cfg(feature = "graphics")]
pub use terminal::{
    ImageBanner, ImageSource, TerminalImage, banner,
    image,
};
