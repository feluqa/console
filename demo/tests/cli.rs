#![no_implicit_prelude]
#![deny(unused_must_use)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

//! End-to-end checks of the actual demo executable.

extern crate std;
use std::env;
use std::iter::Iterator;
use std::process::{Command, Output, Stdio};
use std::string::String;
use std::{assert, assert_eq};

/// Run the executable in a colorless CI environment.
fn run(args: &[&str]) -> (i32, String, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(env!("CARGO_BIN_EXE_demo"))
        .args(args)
        .env("CI", "true")
        .env("NO_COLOR", "1")
        .env("COLUMNS", "40")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let output = String::from_utf8(stdout).unwrap();
    let diagnostics =
        String::from_utf8(stderr).unwrap();
    assert!(
        !output.contains('\x1b')
            && !diagnostics.contains('\x1b')
    );
    (
        status
            .code()
            .unwrap(),
        output,
        diagnostics,
    )
}

/// Results never contain diagnostic status markers.
#[test]
fn separates_data_and_diagnostics() {
    let (code, output, diagnostics) =
        run(&["add", "1", "2"]);
    assert_eq!(code, 0);
    assert_eq!(output, "1 + 2 = 3\n");
    assert!(diagnostics.is_empty());
    let (code, output, diagnostics) =
        run(&["add", "x", "2"]);
    assert_eq!(code, 2);
    assert!(output.is_empty());
    assert!(
        diagnostics.contains("Invalid first integer")
    );
}

/// Nested step outcomes and summaries are reliable.
#[test]
fn reports_nested_success_failure_and_cancellation() {
    let (code, output, diagnostics) = run(&["steps"]);
    assert_eq!(code, 0);
    assert!(output.is_empty());
    assert!(diagnostics.contains("[OK] 1/2 Prepare"));
    assert!(
        diagnostics
            .contains("[OK] 2 of 2 steps completed")
    );
    let (code, output, diagnostics) =
        run(&["steps", "--fail"]);
    assert_eq!(code, 1);
    assert!(output.is_empty());
    assert!(diagnostics.contains("[X]  1/2 Prepare"));
    assert!(!diagnostics.contains("[OK] 1/2 Prepare"));
    assert!(
        diagnostics
            .contains("Prepare > Check environment")
    );
    assert_eq!(
        diagnostics
            .matches("Required tool was not found")
            .count(),
        1
    );
    let (code, _, diagnostics) =
        run(&["steps", "--cancel"]);
    assert_eq!(code, 130);
    assert!(diagnostics.contains("[--] 1/2 Prepare"));
    assert!(!diagnostics.contains("[OK] 1/2 Prepare"));
}

/// Help is generated from declarations and aliases.
#[test]
fn renders_help_and_suggestions() {
    let (code, help, diagnostics) = run(&["--help"]);
    assert_eq!(code, 0);
    assert!(diagnostics.is_empty());
    assert!(help.contains("Math:"));
    assert!(help.contains("Options:"));
    assert!(help.contains("Examples:"));
    assert!(help.contains("-h, --help"));
    assert!(help.contains("demo add 2 3"));
    assert!(
        help.lines()
            .all(|line| line
                .chars()
                .count()
                <= 40)
    );
    let (_, help, _) = run(&["help", "add"]);
    assert!(help.contains("Arguments:"));
    assert!(help.contains("Examples:"));
    let (_, help, _) = run(&["help", "hi"]);
    assert!(help.contains("Usage: demo hello"));
    let (code, output, diagnostics) = run(&["helo"]);
    assert_eq!(code, 2);
    assert!(output.is_empty());
    assert!(
        diagnostics.contains("Did you mean hello?")
    );
}

/// Unattended invocations never enter an input loop.
#[test]
fn prevents_interactive_input_in_ci() {
    let (code, output, diagnostics) =
        run(&["--interactive"]);
    assert_eq!(code, 2);
    assert!(output.is_empty());
    assert!(
        diagnostics
            .contains("Interactive terminal required")
    );
    let (code, output, diagnostics) = run(&[]);
    assert_eq!(code, 2);
    assert!(output.is_empty());
    assert!(diagnostics.contains("Usage: demo"));
    let (code, output, _) =
        run(&["hello", "--", "--help"]);
    assert_eq!(code, 0);
    assert_eq!(output, "Hello, --help!\n");
}

/// Requirements apply only when a command runs.
#[test]
fn command_requirements_are_scoped() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_demo"))
            .args(args)
            .env("PATH", "")
            .env("NO_COLOR", "1")
            .output()
            .expect("run demo")
    };
    assert!(
        run(&["hello"])
            .status
            .success()
    );
    let help = run(&["help", "tools"]);
    assert!(
        help.status
            .success()
    );
    assert!(
        String::from_utf8_lossy(&help.stdout)
            .contains("git")
    );
    let missing = run(&["tool"]);
    assert_eq!(
        missing
            .status
            .code(),
        ::std::option::Option::Some(1)
    );
    assert!(
        missing
            .stdout
            .is_empty()
    );
    assert!(
        String::from_utf8_lossy(&missing.stderr)
            .contains("requires: git")
    );
}

/// Agents receive complete commands without a prompt.
#[test]
fn agent_mode_has_a_plain_catalogue() {
    let (code, output, error) = run(&["--agent"]);
    assert_eq!(code, 0);
    assert!(error.is_empty());
    assert!(output.contains("command catalogue"));
    assert!(output.contains("demo add"));
    assert!(output.contains("<left>"));
    let (code, _, error) = run(&["--agent", "prompts"]);
    assert_eq!(code, 2);
    assert!(
        error.contains("Interactive terminal required")
    );
}
