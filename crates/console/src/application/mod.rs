//! Product console lifecycle and profiles.
mod host;
pub mod profile;
mod runner;

pub use host::{ConsoleHost, ConsoleHostDescriptor};
pub use profile::{Profile, Profiles};
pub use runner::MakeConsole;
