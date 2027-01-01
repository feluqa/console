//! Registered commands, parsing and diagnostics.
mod context;
pub mod error;
mod executable;
mod help;
mod parser;
mod registry;

pub use context::{
    CommandContext, CommandDescriptor, CommandResult,
};
pub use parser::{
    ParsedCommand, parse, parse_in_context,
};
pub use registry::{CommandRegistry, RegistryError};
