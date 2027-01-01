//! Responsive inline images and product information.

use super::geometry::CellSize;
use super::render::{ImageSource, Raster};
use crate::{Error, terminal};
use ::std::cmp::Ord;
use ::std::format;
use ::std::iter::{Extend, Iterator};
use ::std::result::Result::{self, Ok};
use ::std::string::String;
use ::std::vec::Vec;

use terminal::Color;

/// Product information with an embedded PNG image.
pub struct ImageBanner<'a> {
    /// Image path or embedded bytes.
    pub image: ImageSource<'a>,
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
            (columns / 2).min(56)
        } else {
            columns
                .saturating_sub(4)
                .min(36)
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
        if value
            .split_whitespace()
            .any(|word| {
                word.chars()
                    .count()
                    > width.saturating_sub(indent)
            })
        {
            rows.push(terminal::paint(
                label,
                Color::Muted,
            ));
            rows.extend(terminal::wrap(value, width));
            continue;
        }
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

/// Compose the two columns without repeating the image.
fn compose(
    layout: &Layout,
    logo: &Raster,
    facts: &[String],
    width: usize,
) -> String {
    let mut rows = Vec::new();
    let raster_rows = logo.ansi_rows();
    if layout.side_by_side {
        let height = raster_rows
            .len()
            .max(facts.len());
        for index in 0..height {
            let image = raster_rows
                .get(index)
                .map(String::as_str)
                .unwrap_or("");
            let padding = if image.is_empty() {
                logo.width + 4
            } else {
                4
            };
            let text = facts
                .get(index)
                .map(String::as_str)
                .unwrap_or("");
            rows.push(format!(
                "{image}{}{text}",
                " ".repeat(padding)
            ));
        }
    } else {
        let margin = " ".repeat(
            width.saturating_sub(logo.width) / 2,
        );
        for line in &raster_rows {
            rows.push(format!("{margin}{line}"));
        }
        rows.push(String::new());
        rows.extend(
            facts
                .iter()
                .cloned(),
        );
    }
    rows.push(String::new());
    rows.join("\n")
}

/// Print a responsive image and aligned product facts.
pub fn banner(
    config: ImageBanner<'_>,
) -> Result<(), Error> {
    let width = terminal::columns().saturating_sub(1);
    if !terminal::colors_enabled() {
        for line in details(&config, width) {
            terminal::output(&line)?;
        }
        return Ok(());
    }
    let layout = Layout::new(width);
    let facts = details(&config, layout.details_width);
    let logo = Raster::render(
        config.image,
        layout.image_width,
        CellSize::measure().ratio(),
    )?;
    terminal::blank_line();
    terminal::output(&compose(
        &layout, &logo, &facts, width,
    ))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Layout;
    use ::std::{assert, assert_eq};

    #[test]
    fn layout_stacks_on_narrow_terminals() {
        assert!(!Layout::new(40).side_by_side);
        assert_eq!(Layout::new(40).image_width, 36);
        assert!(Layout::new(80).side_by_side);
        assert_eq!(Layout::new(80).image_width, 40);
    }
}
