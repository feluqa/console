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

/// Build-time command source discovery.
#[cfg(feature = "build")]
pub mod build;
/// Typed diagnostics and exit codes.
pub mod error;
/// File and template generation.
pub mod generator;
/// Product profile declarations.
pub mod profile;
/// Nested progress reporting.
pub mod stepper;

mod context;
mod executable;
mod help;
mod host;
mod parser;
mod prompt;
mod registry;
mod runner;
mod terminal;
mod timer;

pub use context::{
    CommandContext, CommandDescriptor, CommandResult,
};
pub use error::Error;
pub use host::{ConsoleHost, ConsoleHostDescriptor};
pub use parser::{
    ParsedCommand, parse, parse_in_context,
};
pub use profile::{Profile, Profiles};
pub use registry::{CommandRegistry, RegistryError};
pub use runner::MakeConsole;
pub use stepper::{Step, Stepper};
pub use timer::Timer;

pub use terminal::{
    Color, OutputStyle, blank_line, callout,
    colors_enabled, columns, confirm, echo, error,
    info, interactive, multiselect, output, paint,
    select, select_with_disabled, success, table, text,
    warning,
};
