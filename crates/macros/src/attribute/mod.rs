//! Declarative attribute expansion and validation.
mod command;
mod metadata;
mod profile;
mod resolve;

pub(crate) use command::expand as expand_command;
pub(crate) use profile::expand as expand_profile;
