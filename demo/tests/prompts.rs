#![no_implicit_prelude]
#![deny(unused_must_use)]
#![deny(unsafe_code)]
#![cfg(target_os = "linux")]

//! Test the actual prompt state in an emulated PTY.

extern crate std;
extern crate vt100;
use ::std::convert::From;
use ::std::io::{Read, Write};
use ::std::iter::Iterator;
use ::std::num::NonZeroU16;
use ::std::process::{
    Child, ChildStdin, Command, Stdio,
};
use ::std::string::String;
use ::std::sync::mpsc::{self, Receiver};
use ::std::thread::{self, JoinHandle};
use ::std::time::{Duration, Instant};
use ::std::vec::Vec;
use ::std::{assert, assert_eq, env};

struct Terminal {
    child: Child,
    input: ChildStdin,
    receiver: Receiver<Vec<u8>>,
    reader: JoinHandle<()>,
    parser: ::vt100::Parser,
    transcript: Vec<u8>,
}

impl Terminal {
    fn new(unicode: bool) -> Self {
        let mut command = Command::new("script");
        if unicode {
            command.env_remove("NO_COLOR");
        } else {
            command.env("NO_COLOR", "1");
        }
        let mut child = command.args([
            "-qefc",
            "printf 'PTY:%s\\n' \"$(tty)\"; stty cols 80 rows 40; exec \"$DEMO\" prompts",
            "/dev/null",
        ])
        .env("DEMO", env!("CARGO_BIN_EXE_demo"))
        .env("TERM", "xterm-256color")
        .env("LC_ALL", "C.UTF-8")
        .env_remove("CI")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn().unwrap();
        let input = child
            .stdin
            .take()
            .unwrap();
        let mut output = child
            .stdout
            .take()
            .unwrap();
        let (sender, receiver) = mpsc::channel();
        let reader = thread::spawn(move || {
            let mut buffer = [0; 8192];
            while let ::std::result::Result::Ok(count) =
                output.read(&mut buffer)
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
        let parser = ::vt100::Parser::new(
            NonZeroU16::new(40).unwrap(),
            NonZeroU16::new(80).unwrap(),
            0,
        );
        let mut terminal = Self {
            child,
            input,
            receiver,
            reader,
            parser,
            transcript: Vec::new(),
        };
        terminal.wait("Product name");
        terminal
    }

    fn wait(&mut self, text: &str) -> String {
        let deadline =
            Instant::now() + Duration::from_secs(8);
        loop {
            let contents = self
                .parser
                .screen()
                .contents();
            if contents.contains(text) {
                return contents;
            }
            assert!(
                Instant::now() < deadline,
                "Missing {text}"
            );
            self.receive();
        }
    }

    fn receive(&mut self) {
        if let ::std::result::Result::Ok(bytes) = self
            .receiver
            .recv_timeout(Duration::from_millis(50))
        {
            self.parser
                .process(&bytes);
            self.transcript
                .extend_from_slice(&bytes);
        }
    }

    fn send(&mut self, keys: &[u8]) {
        self.input
            .write_all(keys)
            .unwrap();
        self.input
            .flush()
            .unwrap();
    }

    fn resize(&mut self, width: u16) {
        let transcript =
            String::from_utf8_lossy(&self.transcript);
        let path = transcript
            .lines()
            .find_map(|line| line.strip_prefix("PTY:"))
            .unwrap()
            .trim();
        let device = String::from(path);
        self.parser
            .set_size(
                NonZeroU16::new(40).unwrap(),
                NonZeroU16::new(width).unwrap(),
            );
        assert!(
            Command::new("stty")
                .args([
                    "-F",
                    &device,
                    "cols",
                    &::std::format!("{width}")
                ])
                .status()
                .unwrap()
                .success()
        );
        // Allow the actual resize event and redraw.
        let until =
            Instant::now() + Duration::from_millis(350);
        while Instant::now() < until {
            self.receive();
        }
    }

    fn finish(mut self, cancel: bool) -> String {
        if cancel {
            self.send(b"\x03");
            self.wait("Do you want to exit?");
            self.send(b"y");
        } else {
            self.send(b"\r");
        }
        let exit = self
            .child
            .wait()
            .unwrap();
        self.reader
            .join()
            .unwrap();
        for bytes in self
            .receiver
            .try_iter()
        {
            self.transcript
                .extend_from_slice(&bytes);
        }
        assert_eq!(
            exit.code(),
            ::std::option::Option::Some(if cancel {
                130
            } else {
                0
            })
        );
        String::from_utf8_lossy(&self.transcript)
            .into_owned()
    }
}

#[test]
fn disabled_options_are_not_selectable() {
    let mut terminal = Terminal::new(false);
    terminal.send(b"Alice\r");
    terminal.wait("Desktop (coming soon)");
    let view =
        terminal.wait("Choose the product platform.");
    assert!(view.contains("(-) Desktop (coming soon)"));
    assert!(
        view.contains("Choose a unique product name.")
    );
    assert!(
        view.contains("Choose the product platform.")
    );
    terminal.send(b"\x1b[B\x1b[B\x1b[B");
    terminal.send(b"\r");
    let view = terminal.wait("Create product?");
    assert!(
        view.contains("Ready to create your product.")
    );
    let receipt = terminal.finish(false);
    assert!(receipt.contains("Alice: CLI, true"));
}

#[test]
fn cancellation_is_rendered_once() {
    let mut terminal = Terminal::new(false);
    let view = terminal.wait("Ctrl+C Cancel");
    assert!(!view.contains("Esc Cancel"));
    assert_eq!(
        terminal
            .parser
            .screen()
            .cell(39, 0)
            .unwrap()
            .bgcolor(),
        ::vt100::Color::Default
    );
    terminal.send(b"\x1b");
    ::std::thread::sleep(Duration::from_millis(100));
    terminal.send(b"Alice\r");
    terminal.wait("Product target");
    let receipt = terminal.finish(true);
    assert_eq!(
        receipt
            .matches("Cancelled")
            .count(),
        1
    );
    assert!(receipt.is_ascii());
}

#[test]
fn refusing_exit_preserves_text() {
    let mut terminal = Terminal::new(false);
    terminal.send(b"Alic");
    terminal.wait("Alic");
    terminal.send(b"\x03");
    terminal.wait("Do you want to exit?");
    terminal.send(b"\r");
    terminal.wait("Alic");
    terminal.send(b"e\r");
    let view = terminal.wait("Product target");
    assert!(view.contains("Alice"));
    let _receipt = terminal.finish(true);
}

#[test]
fn rounded_frames_share_the_connecting_rail() {
    let mut terminal = Terminal::new(true);
    terminal.send(b"Alice\r");
    let view = terminal.wait("Product target");
    assert!(view.contains('├'));
    assert!(view.contains('╯'));
    terminal.send(b"\r");
    let view = terminal.wait("Create product?");
    let before_confirmation = view
        .split("Create product?")
        .next()
        .unwrap();
    assert!(
        before_confirmation
            .contains("Ready to create your product.")
    );
    let _receipt = terminal.finish(false);
}

#[test]
fn live_resize_preserves_input() {
    let mut terminal = Terminal::new(false);
    terminal.send(b"Alce\x1b[D\x1b[D");
    terminal.wait("Alce");
    terminal.resize(34);
    terminal.resize(80);
    terminal.send(b"i\r");
    let view = terminal.wait("Product target");
    assert!(view.contains("Alice"));
    terminal.resize(34);
    assert!(
        terminal
            .parser
            .screen()
            .contents()
            .contains("Alice")
    );
    terminal.resize(80);
    assert!(
        terminal
            .parser
            .screen()
            .contents()
            .contains("Alice")
    );
    let _receipt = terminal.finish(true);
}
