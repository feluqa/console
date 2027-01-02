//! Registered commands, parsing and diagnostics.
mod context;
pub mod error;
mod executable;
mod help;
pub(crate) use help::HelpDocument;
mod parser;
mod registry;

pub use context::{
    CommandContext, CommandDescriptor, CommandResult,
};
pub(crate) use parser::{
    ParsedCommand, parse_in_context,
};
pub(crate) use registry::{
    CommandRegistry, RegistryError,
};

#[cfg(test)]
mod tests;
