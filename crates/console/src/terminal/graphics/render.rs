//! Raster images sampled at the terminal's real aspect.

use super::geometry::{CellSize, rows_for};
use crate::{Error, terminal};
use ::image::imageops::FilterType;
use ::std::cmp::Ord;
use ::std::convert::{From, Into};
use ::std::format;
use ::std::iter::Iterator;
use ::std::option::Option::{self, None};
use ::std::result::Result::{self, Err, Ok};
use ::std::string::{String, ToString};
use ::std::vec::Vec;

/// An image supplied by path or embedded bytes.
pub enum ImageSource<'a> {
    /// A path relative to the current directory.
    Path(&'a str),
    /// Image bytes embedded by the application.
    Embedded(&'a [u8]),
}

/// Optional image rendering constraints.
pub struct TerminalImage<'a> {
    /// Image path or bytes.
    pub source: ImageSource<'a>,
    /// Maximum width in terminal columns.
    pub width: Option<usize>,
    /// Override the measured cell height-to-width ratio.
    pub cell_ratio: Option<f64>,
}

impl<'a> From<&'a str> for TerminalImage<'a> {
    fn from(path: &'a str) -> Self {
        Self {
            source: ImageSource::Path(path),
            width: None,
            cell_ratio: None,
        }
    }
}

/// The same raster rows are used by images and banners.
pub(super) struct Raster {
    pub(super) width: usize,
    pub(super) rows: Vec<String>,
}

impl Raster {
    pub(super) fn render(
        source: ImageSource<'_>,
        width: usize,
        ratio: f64,
    ) -> Result<Self, Error> {
        if width == 0
            || !ratio.is_finite()
            || ratio <= 0.0
        {
            return Err(Error::usage(
                "Invalid image size or cell ratio",
            ));
        }
        let decoded = match source {
            ImageSource::Path(path) => {
                ::image::open(path)
            }
            ImageSource::Embedded(bytes) => {
                ::image::load_from_memory(bytes)
            }
        }
        .map_err(|error| {
            Error::failure(error.to_string())
        })?;
        let aspect = decoded.height() as f64
            / decoded.width() as f64;
        let height = rows_for(width, aspect, ratio);
        if height > 512 {
            return Err(Error::usage(
                "Image height exceeds 512 rows",
            ));
        }
        let pixels = decoded
            .resize_exact(
                width as u32,
                (height * 2) as u32,
                FilterType::Nearest,
            )
            .to_rgba8();

        let mut rows = Vec::new();
        for y in (0..pixels.height()).step_by(2) {
            let mut row = String::new();
            for x in 0..pixels.width() {
                row.push_str(&cell(
                    pixels
                        .get_pixel(x, y)
                        .0,
                    pixels
                        .get_pixel(x, y + 1)
                        .0,
                ));
            }
            rows.push(row);
        }
        Ok(Self { width, rows })
    }
}

/// Render two vertical pixels into one terminal cell.
fn cell(top: [u8; 4], bottom: [u8; 4]) -> String {
    match (top[3] >= 128, bottom[3] >= 128) {
        (false, false) => String::from(" "),
        (true, false) => format!(
            "\x1b[38;2;{};{};{}m\u{2580}\x1b[0m",
            top[0], top[1], top[2]
        ),
        (false, true) => format!(
            "\x1b[38;2;{};{};{}m\u{2584}\x1b[0m",
            bottom[0], bottom[1], bottom[2]
        ),
        (true, true) => {
            let foreground = format!(
                "38;2;{};{};{}",
                top[0], top[1], top[2]
            );
            let background = format!(
                "48;2;{};{};{}",
                bottom[0], bottom[1], bottom[2]
            );
            format!(
                "\x1b[{foreground};{background}m\u{2580}\x1b[0m"
            )
        }
    }
}

/// Display an image from a relative path or options.
/// Colorless output omits the graphic.
pub fn image<'a>(
    config: impl Into<TerminalImage<'a>>,
) -> Result<(), Error> {
    if !terminal::colors_enabled() {
        return Ok(());
    }
    let config = config.into();
    let available =
        terminal::columns().saturating_sub(2);
    let width = config
        .width
        .unwrap_or(64)
        .min(available);
    let ratio = config
        .cell_ratio
        .unwrap_or_else(|| CellSize::measure().ratio());
    let raster =
        Raster::render(config.source, width, ratio)?;
    for row in raster.rows {
        terminal::output(&row)?;
    }
    Ok(())
}
