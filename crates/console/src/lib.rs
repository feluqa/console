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
extern crate cliclack;
extern crate core;
extern crate crossterm;
extern crate feluqa_console_macros;
pub extern crate inventory;
extern crate prompt_style;
extern crate self as feluqa_console;
extern crate shlex;
extern crate std;
#[cfg(feature = "build")]
extern crate syn;

pub use feluqa_console_macros::command;

mod application;
mod command;
mod terminal;
mod tooling;

pub use application::{
    ConsoleHost, ConsoleHostDescriptor, MakeConsole,
    Profile, Profiles, profile,
};
pub use command::error::Error;
pub use command::{
    CommandContext, CommandDescriptor, CommandRegistry,
    CommandResult, ParsedCommand, RegistryError, error,
    parse, parse_in_context,
};
pub use stepper::{Step, Stepper};
pub use terminal::Timer;
pub use terminal::stepper;
#[cfg(feature = "build")]
pub use tooling::build;
pub use tooling::generator;

pub use terminal::{
    Color, OutputStyle, blank_line, callout,
    colors_enabled, columns, confirm, echo, error,
    info, interactive, multiselect, output, paint,
    select, select_with_disabled, success, table, text,
    warning,
};
