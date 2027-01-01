#![no_implicit_prelude]
#![deny(unused_must_use)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

//! A minimal declarative console application.

extern crate self as feluqa;

/// Public console interface for this demonstration.
pub extern crate console;
extern crate core;
extern crate std;

use feluqa::console::{MakeConsole, Profile};
use std::process::ExitCode;

#[feluqa::console::profile::registry]
const PROFILES: &[Profile] = &[Profile {
    id: "demo",
    name: "Feluqa Console Demo",
    binary_name: "demo",
    commands_directory: "commands",
    header: "Feluqa Console Demo\nA declarative command-line application.",
    launch_aliases: &[],
}];

/// Initialize the declared console profile.
fn main() -> ExitCode {
    MakeConsole::new(PROFILES).run()
}
