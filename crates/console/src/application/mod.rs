//! Product console lifecycle and profiles.
mod host;
mod profile;
mod runner;

pub use host::{ConsoleHost, ConsoleHostDescriptor};
pub use profile::Profile;
pub(crate) use profile::Profiles;
pub use runner::MakeConsole;
