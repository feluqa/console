//! Product console lifecycle and profiles.
mod host;
mod profile;
mod runner;

pub use host::{ConsoleHost, ConsoleHostDescriptor};
pub(crate) use profile::Profiles;
pub use profile::{Profile, Welcome, WelcomeAction};
pub use runner::MakeConsole;
