//! Responsive inline images and product information.

use crate::{Error, image, terminal};
use ::std::cmp::Ord;
use ::std::convert::From;
use ::std::format;
use ::std::iter::{Extend, Iterator};
use ::std::result::Result::{self, Ok};
use ::std::string::{String, ToString};
use ::std::vec::Vec;
use image::ImageFormat;

use terminal::Color;

/// Product information with an embedded PNG image.
pub struct ImageBanner<'a> {
    /// PNG bytes for the image.
    pub png: &'a [u8],
    /// Product title.
    pub title: &'a str,
    /// Short product description.
    pub subtitle: &'a str,
    /// Aligned labels and values.
    pub details: &'a [(&'a str, &'a str)],
}

/// Layout measured in terminal cells.
struct Layout {
    image_width: usize,
    details_width: usize,
    side_by_side: bool,
}

impl Layout {
    fn new(columns: usize) -> Self {
        let side_by_side = columns >= 64;
        let image_width = if side_by_side {
            (columns / 3).min(34)
        } else {
            columns
                .saturating_sub(4)
                .min(26)
        };
        let details_width = if side_by_side {
            columns.saturating_sub(image_width + 4)
        } else {
            columns
        };
        Self {
            image_width,
            details_width,
            side_by_side,
        }
    }
}

/// Render two vertical pixels in one terminal cell.
/// Transparent pixels retain the terminal background.
fn cell(top: [u8; 4], bottom: [u8; 4]) -> String {
    if top[3] == 0 && bottom[3] == 0 {
        return String::from(" ");
    }
    let foreground = if top[3] == 0 {
        String::from("39")
    } else {
        format!("38;2;{};{};{}", top[0], top[1], top[2])
    };
    let background = if bottom[3] == 0 {
        String::from("49")
    } else {
        format!(
            "48;2;{};{};{}",
            bottom[0], bottom[1], bottom[2]
        )
    };
    if top[3] == 0 {
        return format!("\x1b[{background}m \x1b[0m");
    }
    format!(
        "\x1b[{foreground};{background}m\u{2580}\x1b[0m"
    )
}

/// Decode and resize without changing the aspect ratio.
fn image_rows(
    bytes: &[u8],
    width: usize,
) -> Result<Vec<String>, Error> {
    let decoded = image::load_from_memory_with_format(
        bytes,
        ImageFormat::Png,
    )
    .map_err(|error| {
        Error::failure(error.to_string())
    })?;
    let image = decoded
        .resize_exact(
            width as u32,
            ((decoded.height() as u64 * width as u64)
                / u64::from(decoded.width()))
            .max(1) as u32,
            image::imageops::FilterType::Lanczos3,
        )
        .to_rgba8();
    let mut rows = Vec::new();
    for y in (0..image.height()).step_by(2) {
        let mut row = String::new();
        for x in 0..image.width() {
            let top = image
                .get_pixel(x, y)
                .0;
            let bottom = if y + 1 < image.height() {
                image
                    .get_pixel(x, y + 1)
                    .0
            } else {
                [0; 4]
            };
            row.push_str(&cell(top, bottom));
        }
        rows.push(row);
    }
    Ok(rows)
}

/// Keep product details compact and legible.
fn details(
    config: &ImageBanner<'_>,
    width: usize,
) -> Vec<String> {
    let mut rows = Vec::new();
    rows.push(terminal::paint(
        config.title,
        Color::Cyan,
    ));
    rows.extend(terminal::wrap(config.subtitle, width));
    rows.push(String::new());
    let label_width = config
        .details
        .iter()
        .map(|(label, _)| {
            label
                .chars()
                .count()
        })
        .max()
        .unwrap_or(0);
    let indent = label_width + 2;
    for (label, value) in config.details {
        let lines = terminal::wrap(
            value,
            width.saturating_sub(indent),
        );
        rows.push(format!(
            "{}{}{}",
            terminal::paint(label, Color::Muted),
            " ".repeat(
                indent
                    - label
                        .chars()
                        .count()
            ),
            lines
                .first()
                .map(String::as_str)
                .unwrap_or("")
        ));
        for line in lines
            .iter()
            .skip(1)
        {
            rows.push(format!(
                "{}{line}",
                " ".repeat(indent)
            ));
        }
    }
    rows
}

/// Print a responsive image and aligned product facts.
/// Non-color output omits the image.
pub fn banner(
    config: ImageBanner<'_>,
) -> Result<(), Error> {
    let width = terminal::columns();
    let layout = Layout::new(width);
    if !terminal::colors_enabled() {
        for line in details(&config, width) {
            terminal::output(&line)?;
        }
        return Ok(());
    }
    let logo =
        image_rows(config.png, layout.image_width)?;
    let facts = details(&config, layout.details_width);
    terminal::blank_line();
    if layout.side_by_side {
        let height = logo
            .len()
            .max(facts.len());
        let top =
            height.saturating_sub(facts.len()) / 2;
        for index in 0..height {
            let image = logo
                .get(index)
                .map(String::as_str)
                .unwrap_or("");
            let padding = if image.is_empty() {
                layout.image_width + 4
            } else {
                4
            };
            let text = index
                .checked_sub(top)
                .and_then(|index| facts.get(index))
                .map(String::as_str)
                .unwrap_or("");
            terminal::output(&format!(
                "{image}{}{text}",
                " ".repeat(padding)
            ))?;
        }
    } else {
        let margin = " ".repeat(
            width.saturating_sub(layout.image_width)
                / 2,
        );
        for line in logo {
            terminal::output(&format!(
                "{margin}{line}"
            ))?;
        }
        terminal::blank_line();
        for line in facts {
            terminal::output(&line)?;
        }
    }
    terminal::blank_line();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Layout;
    use ::std::{assert, assert_eq};

    #[test]
    fn layout_stacks_on_narrow_terminals() {
        assert!(!Layout::new(40).side_by_side);
        assert_eq!(Layout::new(40).image_width, 26);
        assert!(Layout::new(80).side_by_side);
        assert_eq!(Layout::new(80).image_width, 26);
    }
}
