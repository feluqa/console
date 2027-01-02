#![no_implicit_prelude]
#![deny(unused_must_use)]
#![deny(unsafe_code)]
#![cfg(target_os = "linux")]

//! Live welcome navigation retains the full page.

extern crate std;
extern crate vt100;
use ::std::convert::From;
use ::std::io::{Read, Write};
use ::std::iter::Iterator;
use ::std::num::NonZeroU16;
use ::std::option::Option::{None, Some};
use ::std::process::{Command, Stdio};
use ::std::string::String;
use ::std::sync::mpsc::{self, Receiver};
use ::std::time::{Duration, Instant};
use ::std::vec::Vec;
use ::std::{assert, assert_eq, env, thread};

fn await_text(
    rx: &Receiver<Vec<u8>>,
    parser: &mut ::vt100::Parser,
    bytes: &mut Vec<u8>,
    needle: &str,
    column: ::std::option::Option<bool>,
) {
    let until = Instant::now() + Duration::from_secs(8);
    loop {
        let contents = parser
            .screen()
            .contents();
        if contents
            .lines()
            .any(|line| {
                line.find(needle)
                    .is_some_and(|index| {
                        column.is_none_or(|wide| {
                            (index >= 50) == wide
                        })
                    })
            })
        {
            return;
        }
        assert!(
            Instant::now() < until,
            "Missing {needle}"
        );
        if let ::std::result::Result::Ok(part) =
            rx.recv_timeout(Duration::from_millis(50))
        {
            parser.process(&part);
            bytes.extend_from_slice(&part);
        }
    }
}

fn settle(
    rx: &Receiver<Vec<u8>>,
    parser: &mut ::vt100::Parser,
    bytes: &mut Vec<u8>,
) {
    let until =
        Instant::now() + Duration::from_millis(300);
    while Instant::now() < until {
        if let ::std::result::Result::Ok(part) =
            rx.recv_timeout(Duration::from_millis(30))
        {
            parser.process(&part);
            bytes.extend_from_slice(&part);
        }
    }
}

#[test]
fn welcome_guide_and_form_share_session() {
    let mut child = Command::new("script")
        .args([
            "-qefc",
            "printf 'PTY:%s\\n' \"$(tty)\"; stty cols 120 rows 40; exec \"$DEMO\"",
            "/dev/null",
        ])
        .env("DEMO", env!("CARGO_BIN_EXE_demo"))
        .env("TERM", "xterm-256color")
        .env("LC_ALL", "C.UTF-8")
        .env_remove("CI")
        .env_remove("NO_COLOR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn().unwrap();
    let mut writer = child
        .stdin
        .take()
        .unwrap();
    let mut reader = child
        .stdout
        .take()
        .unwrap();
    let (tx, rx) = mpsc::channel();
    let reading = thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        while let ::std::result::Result::Ok(n) =
            reader.read(&mut buffer)
        {
            if n == 0
                || tx
                    .send(buffer[..n].to_vec())
                    .is_err()
            {
                break;
            }
        }
    });
    let mut parser = ::vt100::Parser::new(
        NonZeroU16::new(40).unwrap(),
        NonZeroU16::new(120).unwrap(),
        0,
    );
    let mut bytes = Vec::new();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Get started",
        None,
    );
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Ctrl+C Cancel",
        None,
    );
    settle(&rx, &mut parser, &mut bytes);
    assert_eq!(
        parser
            .screen()
            .cell(39, 0)
            .unwrap()
            .bgcolor(),
        ::vt100::Color::Rgb(13, 17, 23)
    );
    assert_eq!(
        parser
            .screen()
            .cell(0, 0)
            .unwrap()
            .bgcolor(),
        ::vt100::Color::Rgb(13, 17, 23)
    );
    assert!(
        parser
            .screen()
            .cell(38, 2)
            .unwrap()
            .inverse()
    );
    let transcript = String::from_utf8_lossy(&bytes);
    let tty = String::from(
        transcript
            .lines()
            .find_map(|line| line.strip_prefix("PTY:"))
            .unwrap()
            .trim(),
    );
    let resize = |width| {
        assert!(
            Command::new("stty")
                .args(["-F", &tty, "cols", width])
                .status()
                .unwrap()
                .success()
        );
    };
    // Force a long help page into a short terminal.
    writer
        .write_all(b"jj\r")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Run demo help",
        None,
    );
    parser.set_size(
        NonZeroU16::new(12).unwrap(),
        NonZeroU16::new(120).unwrap(),
    );
    assert!(
        Command::new("stty")
            .args(["-F", &tty, "rows", "12"])
            .status()
            .unwrap()
            .success()
    );
    settle(&rx, &mut parser, &mut bytes);
    assert!(
        parser
            .screen()
            .contents()
            .contains("Up/Down Scroll")
    );
    writer
        .write_all(b"\x1b[F")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Run demo help",
        None,
    );
    settle(&rx, &mut parser, &mut bytes);
    let bottom = parser
        .screen()
        .contents();
    // Up must work immediately after End (not saturate).
    writer
        .write_all(b"\x1b[A")
        .unwrap();
    writer
        .flush()
        .unwrap();
    settle(&rx, &mut parser, &mut bytes);
    ::std::assert_ne!(
        parser
            .screen()
            .contents(),
        bottom
    );
    writer
        .write_all(b"\x1b[B")
        .unwrap();
    writer
        .flush()
        .unwrap();
    settle(&rx, &mut parser, &mut bytes);
    assert_eq!(
        parser
            .screen()
            .contents(),
        bottom
    );
    // Mouse wheel can also move both ways at the bottom.
    writer
        .write_all(b"\x1b[<64;90;8M")
        .unwrap();
    writer
        .flush()
        .unwrap();
    settle(&rx, &mut parser, &mut bytes);
    ::std::assert_ne!(
        parser
            .screen()
            .contents(),
        bottom
    );
    writer
        .write_all(b"\x1b[<65;90;8M")
        .unwrap();
    writer
        .flush()
        .unwrap();
    settle(&rx, &mut parser, &mut bytes);
    assert_eq!(
        parser
            .screen()
            .contents(),
        bottom
    );
    writer
        .write_all(b"\x1b[5~")
        .unwrap();
    writer
        .flush()
        .unwrap();
    settle(&rx, &mut parser, &mut bytes);
    ::std::assert_ne!(
        parser
            .screen()
            .contents(),
        bottom
    );
    writer
        .write_all(b"\x1b[H")
        .unwrap();
    writer
        .flush()
        .unwrap();
    settle(&rx, &mut parser, &mut bytes);
    assert!(
        parser
            .screen()
            .contents()
            .contains("Usage:")
    );
    parser.set_size(
        NonZeroU16::new(40).unwrap(),
        NonZeroU16::new(120).unwrap(),
    );
    assert!(
        Command::new("stty")
            .args(["-F", &tty, "rows", "40"])
            .status()
            .unwrap()
            .success()
    );
    settle(&rx, &mut parser, &mut bytes);
    writer
        .write_all(b"\x1b")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Get started",
        None,
    );
    writer
        .write_all(b"j\r")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Development guide",
        None,
    );
    parser.set_size(
        NonZeroU16::new(40).unwrap(),
        NonZeroU16::new(40).unwrap(),
    );
    resize("40");
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Development guide",
        Some(false),
    );
    parser.set_size(
        NonZeroU16::new(40).unwrap(),
        NonZeroU16::new(120).unwrap(),
    );
    resize("120");
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Development guide",
        Some(true),
    );
    writer
        .write_all(b"q")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Do you want to exit?",
        None,
    );
    writer
        .write_all(b"\r")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Development guide",
        None,
    );
    writer
        .write_all(b"\x1b")
        .unwrap();
    writer
        .flush()
        .unwrap();
    bytes.clear();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Get started",
        None,
    );
    writer
        .write_all(b"\x1b")
        .unwrap();
    writer
        .flush()
        .unwrap();
    thread::sleep(Duration::from_millis(100));
    writer
        .write_all(b"\r")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Product name",
        None,
    );
    writer
        .write_all(b"discarded\r")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Product target",
        None,
    );
    writer
        .write_all(b"\x1b")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Get started",
        None,
    );
    writer
        .write_all(b"\r")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Product name",
        None,
    );
    assert!(
        !parser
            .screen()
            .contents()
            .contains("discarded")
    );
    writer
        .write_all(b"abc\r")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Product target",
        None,
    );
    parser.set_size(
        NonZeroU16::new(40).unwrap(),
        NonZeroU16::new(40).unwrap(),
    );
    resize("40");
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "abc",
        Some(false),
    );
    parser.set_size(
        NonZeroU16::new(40).unwrap(),
        NonZeroU16::new(120).unwrap(),
    );
    resize("120");
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "abc",
        Some(true),
    );
    writer
        .write_all(b"\x03")
        .unwrap();
    writer
        .flush()
        .unwrap();
    await_text(
        &rx,
        &mut parser,
        &mut bytes,
        "Do you want to exit?",
        None,
    );
    writer
        .write_all(b"y")
        .unwrap();
    writer
        .flush()
        .unwrap();
    assert_eq!(
        child
            .wait()
            .unwrap()
            .code(),
        ::std::option::Option::Some(130)
    );
    reading
        .join()
        .unwrap();
}
