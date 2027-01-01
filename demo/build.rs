#![no_implicit_prelude]
#![deny(unused_must_use)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

//! Discover the declared demo commands at compile time.

extern crate console;

/// Compile the declared command modules.
fn main() {
    console::build::compile_profiles_from_source(
        ".",
        "src/main.rs",
    )
    .expect("compile the demo profile");
}
