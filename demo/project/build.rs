#![no_implicit_prelude]
#![deny(unused_must_use)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

//! Discover command declarations before compiling the demonstration.

extern crate console;
fn main() {
    console::build::compile_profiles_from_source(".", "src/main.rs")
        .expect("compile project command profile");
}
