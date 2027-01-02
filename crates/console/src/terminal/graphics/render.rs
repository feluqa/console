//! Raster images sampled at the terminal's real aspect.

use super::geometry::{CellSize, rows_for};
use crate::{Error, terminal};
use ::image::imageops::FilterType;
use ::std::clone::Clone;
use ::std::cmp::Ord;
use ::std::convert::{From, Into};
use ::std::format;
use ::std::iter::Iterator;
use ::std::option::Option::{self, None};
use ::std::result::Result::{self, Err, Ok};
use ::std::string::{String, ToString};
use ::std::vec::Vec;

/// An image supplied by path or embedded bytes.
#[derive(Clone, Copy)]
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
    pub max_width: Option<usize>,
}

impl<'a> From<&'a str> for TerminalImage<'a> {
    fn from(path: &'a str) -> Self {
        Self {
            source: ImageSource::Path(path),
            max_width: None,
        }
    }
}

/// The same raster rows are used by images and banners.
pub(in crate::terminal) struct Raster {
    pub(in crate::terminal) width: usize,
    cells: Vec<Vec<PixelCell>>,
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
        Self::from_decoded(&decoded, width, ratio)
    }

    pub(in crate::terminal) fn from_decoded(
        decoded: &::image::DynamicImage,
        width: usize,
        ratio: f64,
    ) -> Result<Self, Error> {
        let aspect = decoded.height() as f64
            / decoded.width() as f64;
        let height = rows_for(width, aspect, ratio);
        if height > 512 || width == 0 {
            return Err(Error::usage(
                "Invalid raster dimensions",
            ));
        }
        let pixels = decoded
            .resize_exact(
                width as u32,
                (height * 2) as u32,
                FilterType::Nearest,
            )
            .to_rgba8();

        let mut cells = Vec::new();
        for y in (0..pixels.height()).step_by(2) {
            let mut sampled = Vec::new();
            for x in 0..pixels.width() {
                let cell = PixelCell {
                    top: pixels
                        .get_pixel(x, y)
                        .0,
                    bottom: pixels
                        .get_pixel(x, y + 1)
                        .0,
                };
                sampled.push(cell);
            }
            cells.push(sampled);
        }
        Ok(Self { width, cells })
    }

    pub(super) fn ansi_rows(&self) -> Vec<String> {
        self.cells
            .iter()
            .map(|row| {
                row.iter()
                    .map(PixelCell::ansi)
                    .collect()
            })
            .collect()
    }

    /// Paint the same sampled pixels into a cell buffer.
    pub(in crate::terminal) fn draw(
        &self,
        buffer: &mut ::ratatui::buffer::Buffer,
        x: u16,
        y: u16,
    ) {
        use ::ratatui::style::Color;
        for (row, cells) in self
            .cells
            .iter()
            .enumerate()
        {
            for (col, pixel) in cells
                .iter()
                .enumerate()
            {
                let pos =
                    (x + col as u16, y + row as u16);
                if let ::std::option::Option::Some(
                    cell,
                ) = buffer.cell_mut(pos)
                {
                    let (glyph, fg, bg) = pixel.parts();
                    cell.set_char(glyph);
                    cell.set_fg(fg.map_or(
                        Color::Reset,
                        |c| {
                            Color::Rgb(c[0], c[1], c[2])
                        },
                    ));
                    if let ::std::option::Option::Some(
                        c,
                    ) = bg
                    {
                        cell.set_bg(Color::Rgb(
                            c[0], c[1], c[2],
                        ));
                    }
                }
            }
        }
    }
}

struct PixelCell {
    top: [u8; 4],
    bottom: [u8; 4],
}

impl PixelCell {
    fn parts(
        &self,
    ) -> (char, Option<[u8; 4]>, Option<[u8; 4]>) {
        use ::std::option::Option::Some;
        match (
            self.top[3] >= 128,
            self.bottom[3] >= 128,
        ) {
            (false, false) => (' ', None, None),
            (true, false) => {
                ('▀', Some(self.top), None)
            }
            (false, true) => {
                ('▄', Some(self.bottom), None)
            }
            (true, true) => {
                ('▀', Some(self.top), Some(self.bottom))
            }
        }
    }

    fn ansi(&self) -> String {
        let (glyph, fg, bg) = self.parts();
        let mut text = String::new();
        if let ::std::option::Option::Some(c) = fg {
            text.push_str(&format!(
                "\x1b[38;2;{};{};{}m",
                c[0], c[1], c[2]
            ));
        }
        if let ::std::option::Option::Some(c) = bg {
            text.push_str(&format!(
                "\x1b[48;2;{};{};{}m",
                c[0], c[1], c[2]
            ));
        }
        text.push(glyph);
        if fg.is_some() || bg.is_some() {
            text.push_str("\x1b[0m");
        }
        text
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
        .max_width
        .unwrap_or(64)
        .min(available);
    let ratio = CellSize::measure().ratio();
    let raster =
        Raster::render(config.source, width, ratio)?;
    for row in raster.ansi_rows() {
        terminal::output(&row)?;
    }
    Ok(())
}
