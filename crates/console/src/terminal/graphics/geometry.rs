//! Physical terminal cell geometry.

use crate::crossterm::terminal;
use ::std::cmp::Ord;
use ::std::convert::From;
#[cfg(unix)]
use ::std::io::{self, IsTerminal, Write};
#[cfg(unix)]
use ::std::option::Option::{self, None, Some};
use ::std::result::Result::Ok;
#[cfg(unix)]
use ::std::string::String;

/// Physical width and height of one terminal cell.
pub(in crate::terminal) struct CellSize {
    width: f64,
    height: f64,
}

impl CellSize {
    pub(in crate::terminal) fn ratio(&self) -> f64 {
        self.height / self.width
    }

    pub(in crate::terminal) fn reported() -> f64 {
        terminal::window_size()
            .ok()
            .filter(|s| {
                s.width > 0
                    && s.height > 0
                    && s.columns > 0
                    && s.rows > 0
            })
            .map(|s| {
                (f64::from(s.height)
                    / f64::from(s.rows))
                    / (f64::from(s.width)
                        / f64::from(s.columns))
            })
            .unwrap_or(2.0)
    }

    pub(in crate::terminal) fn measure() -> Self {
        // The terminal's pixel geometry is authoritative.
        if let Ok(size) = terminal::window_size()
            && size.width > 0
            && size.height > 0
            && size.columns > 0
            && size.rows > 0
        {
            return Self {
                width: f64::from(size.width)
                    / f64::from(size.columns),
                height: f64::from(size.height)
                    / f64::from(size.rows),
            };
        }
        #[cfg(unix)]
        if let Some(size) = query_cell_size() {
            return size;
        }
        Self {
            width: 1.0,
            height: 2.0,
        }
    }
}

/// Ask the terminal to report its actual cell size.
#[cfg(unix)]
fn query_cell_size() -> Option<CellSize> {
    use ::rustix::event::{
        PollFd, PollFlags, Timespec,
    };
    use ::std::io::Read;
    use ::std::ops::Drop;
    use ::std::time::{Duration, Instant};

    if !io::stdin().is_terminal()
        || !io::stdout().is_terminal()
    {
        return None;
    }
    struct RawMode;
    impl Drop for RawMode {
        fn drop(&mut self) {
            let _ = terminal::disable_raw_mode();
        }
    }
    terminal::enable_raw_mode().ok()?;
    let _guard = RawMode;
    let mut output = io::stdout();
    output
        .write_all(b"\x1b[16t")
        .ok()?;
    output
        .flush()
        .ok()?;

    let mut input = io::stdin().lock();
    let deadline =
        Instant::now() + Duration::from_millis(250);
    let mut answer = String::new();
    while Instant::now() < deadline {
        let timeout = Timespec {
            tv_sec: 0,
            tv_nsec: 20_000_000,
        };
        let mut descriptors =
            [PollFd::new(&input, PollFlags::IN)];
        if ::rustix::event::poll(
            &mut descriptors,
            Some(&timeout),
        )
        .ok()?
            == 0
        {
            continue;
        }
        let mut byte = [0];
        if input
            .read(&mut byte)
            .ok()?
            == 0
        {
            return None;
        }
        answer.push(char::from(byte[0]));
        if answer.ends_with('t') {
            break;
        }
        if answer.len() > 40 {
            return None;
        }
    }
    let raw = answer
        .strip_prefix("\x1b[6;")?
        .strip_suffix('t')?;
    let (height, width) = raw.split_once(';')?;
    let height = height
        .parse::<f64>()
        .ok()?;
    let width = width
        .parse::<f64>()
        .ok()?;
    if width > 0.0 && height > 0.0 {
        Some(CellSize { width, height })
    } else {
        None
    }
}

/// Convert source aspect ratio into physical rows.
pub(in crate::terminal) fn rows_for(
    width: usize,
    source_ratio: f64,
    cell_ratio: f64,
) -> usize {
    ((width as f64 * source_ratio / cell_ratio).round()
        as usize)
        .max(1)
}

#[cfg(test)]
mod tests {
    use super::rows_for;
    use ::std::assert_eq;

    #[test]
    fn square_uses_physical_cell_height() {
        assert_eq!(rows_for(60, 1.0, 2.0), 30);
        assert_eq!(rows_for(60, 1.0, 2.5), 24);
        assert_eq!(rows_for(60, 1.0, 1.5), 40);
        assert_eq!(rows_for(60, 0.5, 2.0), 15);
    }
}
