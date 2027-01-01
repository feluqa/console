#![no_implicit_prelude]
#![deny(unused_must_use)]
#![deny(missing_docs)]
#![deny(unsafe_code)]
#![cfg(target_os = "linux")]

//! Exercise actual prompts in a Linux pseudo-terminal.

extern crate std;
use ::std::convert::From;
use ::std::io::{Read, Write};
use ::std::iter::{Extend, Iterator};
use ::std::process::{Command, Stdio};
use ::std::sync::mpsc::{self, Receiver};
use ::std::time::{Duration, Instant};
use ::std::vec::Vec;
use ::std::{assert, assert_eq, env, thread};

/// Match visible bytes without depending on ANSI
/// styling.
fn contains(bytes: &[u8], text: &[u8]) -> bool {
    bytes
        .windows(text.len())
        .any(|window| window == text)
}

/// Wait for a real prompt before sending navigation
/// keys.
fn wait_for(
    receiver: &Receiver<Vec<u8>>,
    transcript: &mut Vec<u8>,
    text: &[u8],
) {
    let deadline =
        Instant::now() + Duration::from_secs(8);
    while !contains(transcript, text)
        && Instant::now() < deadline
    {
        if let ::std::result::Result::Ok(chunk) =
            receiver
                .recv_timeout(Duration::from_millis(50))
        {
            transcript.extend(chunk);
        }
    }
    assert!(
        contains(transcript, text),
        "Prompt not rendered"
    );
}

/// Send keystrokes using the system PTY test harness.
fn exercise(
    cancel: bool,
    unicode: bool,
    resize: bool,
) -> Vec<u8> {
    // `script` only provides the test's controlling
    // TTY.
    // The actual interactive program is the Rust
    // binary.
    let mut command = Command::new("script");
    if unicode {
        command.env_remove("NO_COLOR");
    } else {
        command.env("NO_COLOR", "1");
    }
    let mut child = command
        .args([
            "-qefc",
            "printf 'PTY:%s\\n' \"$(tty)\"; stty cols 80 rows 40; exec \"$FELUQA_TEST_DEMO\" prompts",
            "/dev/null",
        ])
        .env(
            "FELUQA_TEST_DEMO",
            env!("CARGO_BIN_EXE_demo"),
        )
        .env("TERM", "xterm-256color")
        .env("COLUMNS", "80")
        .env("LC_ALL", "C.UTF-8")
        .env("CLICOLOR", "0")
        .env_remove("FELUQA_ASCII")
        .env_remove("CI")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("Start PTY test harness");
    let mut writer = child
        .stdin
        .take()
        .expect("PTY input");
    let mut reader = child
        .stdout
        .take()
        .expect("PTY output");
    let (sender, receiver) = mpsc::channel();
    let reader_thread = thread::spawn(move || {
        let mut buffer = [0u8; 4096];
        while let ::std::result::Result::Ok(count) =
            reader.read(&mut buffer)
        {
            if count == 0
                || sender
                    .send(buffer[..count].to_vec())
                    .is_err()
            {
                break;
            }
        }
    });
    let mut transcript = Vec::new();
    wait_for(
        &receiver,
        &mut transcript,
        b"Product name",
    );
    if resize {
        let text =
            ::std::string::String::from_utf8_lossy(
                &transcript,
            );
        let device = text
            .lines()
            .find_map(|line| line.strip_prefix("PTY:"))
            .expect("PTY device")
            .trim();
        assert!(device.starts_with("/dev/pts/"));
        let device =
            ::std::string::String::from(device);
        writer
            .write_all(b"Alice")
            .expect("Type name");
        writer
            .flush()
            .expect("Flush input");
        wait_for(&receiver, &mut transcript, b"Alice");
        let status = Command::new("stty")
            .args(["-F", &device, "cols", "34"])
            .status()
            .expect("Resize live terminal");
        assert!(status.success());
        let mut resized = Vec::new();
        let border =
            ::std::format!("+{}+", "-".repeat(31));
        wait_for(
            &receiver,
            &mut resized,
            border.as_bytes(),
        );
        assert!(contains(&resized, b"Alice"));
        transcript.extend(resized);
        writer
            .write_all(b"\r")
            .expect("Submit name");
        writer
            .flush()
            .expect("Flush input");
    } else {
        writer
            .write_all(b"Alice\r")
            .expect("Type name");
        writer
            .flush()
            .expect("Flush input");
    }
    wait_for(
        &receiver,
        &mut transcript,
        b"Desktop (coming soon)",
    );
    for _ in 0..3 {
        writer
            .write_all(b"\x1b[B")
            .expect("Down arrow");
        writer
            .flush()
            .expect("Flush input");
        thread::sleep(Duration::from_millis(80));
    }
    if cancel {
        writer
            .write_all(b"\x03")
            .expect("Cancel");
    } else {
        writer
            .write_all(b"\r")
            .expect("Select target");
        writer
            .flush()
            .expect("Flush input");
        wait_for(
            &receiver,
            &mut transcript,
            b"Create product?",
        );
        writer
            .write_all(b"\r")
            .expect("Confirm");
    }
    writer
        .flush()
        .expect("Flush input");
    let deadline =
        Instant::now() + Duration::from_secs(8);
    let status = loop {
        if let ::std::option::Option::Some(status) =
            child
                .try_wait()
                .expect("Read exit")
        {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            ::std::panic!("PTY test timeout");
        }
        thread::sleep(Duration::from_millis(30));
    };
    reader_thread
        .join()
        .expect("Collect terminal transcript");
    for chunk in receiver.try_iter() {
        transcript.extend(chunk);
    }
    assert_eq!(
        status.code(),
        ::std::option::Option::Some(if cancel {
            130
        } else {
            0
        })
    );
    transcript
}

/// Disabled choices never receive focus or submission.
#[test]
fn disabled_options_are_not_selectable() {
    let data = exercise(false, false, false);
    assert!(contains(
        &data,
        b"(-) Desktop (coming soon)"
    ));
    // Both hints are inside their input frames.
    assert!(contains(
        &data,
        b"|  Choose a unique product name."
    ));
    assert!(contains(
        &data,
        b"|  Choose the product platform."
    ));
    // Only the first two prompts share a rail.
    let rail = b"\x1b[?25h|\r\n\x1b[?25l";
    assert_eq!(
        data.windows(rail.len())
            .filter(|line| *line == rail)
            .count(),
        1
    );
    // Ordinary text separates the independent confirm.
    let text = b"Ready to create your product.";
    assert!(contains(&data, text));
    assert!(contains(
        &data,
        b"product.\r\n\r\n\x1b[?25l*  Create product?"
    ));
    assert!(contains(&data, b", true"));
    assert!(!contains(&data, b"> (*) Desktop"));
    assert!(!contains(&data, b"Alice: Desktop"));
    assert!(
        contains(&data, b"Alice: Web")
            || contains(&data, b"Alice: CLI")
    );
    assert!(
        data.iter()
            .all(|byte| byte.is_ascii())
    );
}

/// A cancelled prompt prints only one ASCII diagnostic.
#[test]
fn cancellation_is_rendered_once() {
    let data = exercise(true, false, false);
    assert_eq!(
        data.windows(9)
            .filter(|window| *window == b"Cancelled")
            .count(),
        1
    );
    assert!(
        data.iter()
            .all(|byte| byte.is_ascii())
    );
}

/// The Unicode palette connects the same components.
#[test]
fn rounded_frames_share_the_connecting_rail() {
    let data = exercise(false, true, false);
    let rail =
        "\x1b[1B\r\u{2502}\r\n\x1b[?25l".as_bytes();
    assert_eq!(
        data.windows(rail.len())
            .filter(|line| *line == rail)
            .count(),
        1
    );
    assert!(contains(&data, "\u{256e}".as_bytes()));
    // The final frame must close rather than join.
    let end = ::std::format!(
        "\u{2570}{}\u{256f}\r\n\x1b[?25hAlice:",
        "\u{2500}".repeat(66)
    );
    assert!(contains(&data, end.as_bytes()));
    let corner = "\x1b[1A\r\u{251c}".as_bytes();
    assert_eq!(
        data.windows(corner.len())
            .filter(|line| *line == corner)
            .count(),
        1
    );
    assert!(contains(&data, "\u{2570}".as_bytes()));
}

/// Narrowing an active field retains its typed value.
#[test]
fn live_resize_preserves_input() {
    let data = exercise(false, false, true);
    assert!(
        contains(&data, b"Alice: CLI")
            || contains(&data, b"Alice: Web")
    );
}
