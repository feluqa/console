//! A single frame renderer with two glyph palettes.

use crate::terminal;
use ::std::env;
use ::std::option::Option::Some;

/// Border glyphs; the layout remains identical.
pub(super) struct Frame {
    pub(super) rail: &'static str,
    pub(super) rule: &'static str,
    pub(super) top_right: &'static str,
    pub(super) junction: &'static str,
    pub(super) bottom_left: &'static str,
    pub(super) bottom_right: &'static str,
}

impl Frame {
    /// Smooth borders for supported interactive
    /// terminals.
    pub(super) fn current() -> Self {
        let locale = env::var("LC_ALL")
            .ok()
            .filter(|value| !value.is_empty())
            .or_else(|| env::var("LC_CTYPE").ok())
            .or_else(|| env::var("LANG").ok());
        let utf8 = locale.is_some_and(|value| {
            let value = value.to_ascii_lowercase();
            value.contains("utf-8")
                || value.contains("utf8")
        });
        let plain = env::var_os("NO_COLOR")
            .is_some_and(|value| !value.is_empty())
            || env::var("FELUQA_ASCII")
                .ok()
                .as_deref()
                == Some("1");
        Self::new(
            terminal::interactive() && utf8 && !plain,
        )
    }

    /// Select glyphs without changing the renderer.
    fn new(unicode: bool) -> Self {
        if unicode {
            Self {
                rail: "\u{2502}",
                rule: "\u{2500}",
                top_right: "\u{256e}",
                junction: "\u{251c}",
                bottom_left: "\u{2570}",
                bottom_right: "\u{256f}",
            }
        } else {
            Self {
                rail: "|",
                rule: "-",
                top_right: "+",
                junction: "+",
                bottom_left: "+",
                bottom_right: "+",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Frame;
    use ::std::assert_eq;

    #[test]
    fn two_palettes_share_the_same_roles() {
        assert_eq!(Frame::new(false).rule, "-");
        assert_eq!(Frame::new(true).rule, "\u{2500}");
        assert_eq!(
            Frame::new(true).top_right,
            "\u{256e}"
        );
    }
}
