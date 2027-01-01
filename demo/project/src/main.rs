#![no_implicit_prelude]
#![deny(unused_must_use)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

//! A project-manager CLI built from declared command profiles.

extern crate self as feluqa;

/// Public console interface for the demonstration.
pub extern crate console;
extern crate core;
extern crate std;

use feluqa::console::{MakeConsole, Profile};
use std::process::ExitCode;

mod project;

#[feluqa::console::profile::registry]
const PROFILES: &[Profile] = &[Profile {
    id: "project",
    name: "Project Manager",
    binary_name: "project",
    commands_directory: "commands",
    header: "Project Manager\nManage applications and websites.",
    launch_aliases: &[],
}];

fn main() -> ExitCode {
    MakeConsole::new(PROFILES).run()
}
