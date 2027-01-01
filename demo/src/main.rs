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

use feluqa::console::{
    Color, MakeConsole, Profile, paint,
};
use std::format;
use std::option::Option::{None, Some};
use std::process::ExitCode;

#[feluqa::console::profile::registry]
const PROFILES: &[Profile] = &[Profile {
    id: "demo",
    name: "Feluqa Console Demo",
    binary_name: "demo",
    commands_directory: "commands",
    header: Some(|| {
        format!(
            "{}\n{}",
            paint("Feluqa Console Demo", Color::Accent),
            paint(
                "A declarative command-line application.",
                Color::Muted
            )
        )
    }),
    welcome: None,
    options: &[],
    examples: &["hello", "add 2 3", "prompts"],
    footer: None,
    launch_aliases: &[],
}];

/// Initialize the declared console profile.
fn main() -> ExitCode {
    MakeConsole::new(PROFILES).run()
}
