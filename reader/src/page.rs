// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a part of a page into memory of this process.

use beonux_preview_core::ask::Look;
use beonux_preview_core::text::{Area, Letter, MOST};
use beonux_preview_core::view::{Part, Size};
use cairo::{Context, Format, ImageSurface};
use poppler::Page;

use crate::picture::Unpacked;
use crate::places::places;

/// A point is 1/72 inch.
const POINTS: f64 = 72.0;

/// What stands on a page.
pub enum Leaf<'a> {
    /// A page of a PDF.
    Pdf(Page),
    /// A picture, which is the only page of its file.
    Picture(&'a Unpacked),
}

impl Leaf<'_> {
    /// How large the page is. A number that is none, or below nothing, becomes the least.
    pub fn size(&self) -> Size {
        match self {
            Self::Pdf(page) => {
                let (width, height) = page.size();
                Size::new(hundredths(width), hundredths(height))
            }
            Self::Picture(picture) => picture.size(),
        }
    }

    /// The letters in the order in which they are read, with their places. There are never more
    /// than Preview takes.
    pub fn letters(&self) -> Vec<Letter> {
        match self {
            Self::Pdf(page) => letters(page),
            Self::Picture(_) => Vec::new(),
        }
    }
}

fn hundredths(side: f64) -> u32 {
    (side * 100.0).round() as u32
}

fn letters(page: &Page) -> Vec<Letter> {
    let text = page.text().unwrap_or_default();
    text.chars()
        .zip(places(page))
        .take(MOST)
        .map(|(sign, place)| Letter {
            sign,
            area: Area::new(place.map(hundredths)),
        })
        .collect()
}

/// Draw a part on white paper: blue, green, red and cover for each point, row by row. Without
/// a page the paper stays white.
pub fn draw(page: Option<&Leaf>, look: Look, part: Part) -> Result<ImageSurface, cairo::Error> {
    let surface = ImageSurface::create(Format::ARgb32, part.width as i32, part.height as i32)?;
    let paper = Context::new(&surface)?;
    paper.set_source_rgb(1.0, 1.0, 1.0);
    paper.paint()?;
    if let Some(page) = page {
        paper.translate(-f64::from(part.left), -f64::from(part.top));
        let scale = f64::from(look.dots) / POINTS;
        paper.scale(scale, scale);
        let size = page.size();
        let sides = (f64::from(size.width()) / 100.0, f64::from(size.height()) / 100.0);
        turn(&paper, sides, look.quarters);
        match page {
            Leaf::Pdf(page) => page.render(&paper),
            Leaf::Picture(picture) => picture.render(&paper)?,
        }
        paper.status()?;
    }
    drop(paper);
    surface.flush();
    Ok(surface)
}

/// Turn the paper to the right, so that its new upper left corner is where the old one was.
pub fn turn(paper: &Context, (width, height): (f64, f64), quarters: u8) {
    let (across, down) = match quarters % 4 {
        0 => return,
        1 => (height, 0.0),
        2 => (width, height),
        _ => (0.0, width),
    };
    paper.translate(across, down);
    paper.rotate(f64::from(quarters % 4) * std::f64::consts::FRAC_PI_2);
}
