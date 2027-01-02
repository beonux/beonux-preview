// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the pages lie, and which parts of them the window shows.
//!
//! Pages stand below each other in one column, and a picture is a column of one page.
//! Everything is a whole number, so the same place always gives the same picture. The
//! locked process says how large a page is, and it may say anything: [`Size::new`] keeps
//! each side within what a page can be.

use std::ops::Range;

/// Where a page lies in the column: its left and its upper edge, its width and its height.
pub type Lies = (u32, u64, u32, u32);

/// Units in an inch. A page is measured in hundredths of a point.
const INCH: u64 = 7_200;
/// The longest side of a page: 200 inches, as in the standard of PDF.
pub const LONGEST: u32 = 1_440_000;

/// The least and the most dots for an inch.
pub const DOTS: (u32, u32) = (10, 2_400);
/// Dots for an inch at 100 %.
pub const PLAIN: u32 = 96;

/// How large a page is, in hundredths of a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    width: u32,
    height: u32,
}

impl Size {
    /// A size, with each side brought within 1 and [`LONGEST`].
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width: width.clamp(1, LONGEST),
            height: height.clamp(1, LONGEST),
        }
    }

    /// From left to right.
    #[must_use]
    pub fn width(self) -> u32 {
        self.width
    }

    /// From top to bottom.
    #[must_use]
    pub fn height(self) -> u32 {
        self.height
    }

    /// The size after some quarter turns.
    #[must_use]
    pub fn turned(self, quarters: u8) -> Self {
        if quarters % 2 == 0 {
            self
        } else {
            Self {
                width: self.height,
                height: self.width,
            }
        }
    }
}

/// Points on the screen for one side of a page. There is always at least one.
pub(crate) fn points(side: u32, dots: u32) -> u32 {
    // At most 1,440,000 * 2,400 / 7,200 = 480,000.
    (u64::from(side) * u64::from(dots)).div_ceil(INCH) as u32
}

/// The most dots at which this side is not longer than `room`.
fn fit(side: u32, room: u32) -> u32 {
    let dots = u64::from(room) * INCH / u64::from(side);
    dots.clamp(DOTS.0.into(), DOTS.1.into()) as u32
}

/// Dots at which a page is as wide as the window.
#[must_use]
pub fn fit_width(page: Size, width: u32) -> u32 {
    fit(page.width, width)
}

/// Dots at which a whole page is seen.
#[must_use]
pub fn fit_page(page: Size, width: u32, height: u32) -> u32 {
    fit(page.width, width).min(fit(page.height, height))
}

/// One step larger or smaller: two steps are the golden ratio. A step never jumps over
/// `plain`, the dots of 100 % on this screen.
#[must_use]
pub fn step(dots: u32, larger: bool, plain: u32) -> u32 {
    let dots = dots.clamp(DOTS.0, DOTS.1);
    let next = if larger {
        (dots * 1_272).div_ceil(1_000)
    } else {
        dots * 1_000 / 1_272
    };
    let over = if larger {
        dots < plain && plain < next
    } else {
        next < plain && plain < dots
    };
    (if over { plain } else { next }).clamp(DOTS.0, DOTS.1)
}

/// A place in the pages that stays the same when they grow or shrink.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The page, from 0.
    pub page: usize,
    /// How far down in it, in parts of 65,536.
    pub down: u32,
}

/// The part of a page that the window shows, in points of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// The page, from 0.
    pub page: usize,
    /// Points from the left side of the page.
    pub left: u32,
    /// Points from the top of the page.
    pub top: u32,
    /// Points from left to right.
    pub width: u32,
    /// Points from top to bottom.
    pub height: u32,
}

/// What the window looks at: a frame over the column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Points from the left side of the column.
    pub left: u32,
    /// Points from the top of the column.
    pub top: u64,
    /// Points from left to right.
    pub width: u32,
    /// Points from top to bottom.
    pub height: u32,
}

#[derive(Clone, Copy, Debug)]
struct Sheet {
    top: u64,
    width: u32,
    height: u32,
}

/// The pages below each other, at one size.
#[derive(Debug)]
pub struct Column {
    sheets: Vec<Sheet>,
    width: u32,
    height: u64,
}

impl Column {
    /// Put the pages below each other, with `gap` points between them.
    #[must_use]
    pub fn new(pages: &[Size], dots: u32, gap: u16) -> Self {
        let dots = dots.clamp(DOTS.0, DOTS.1);
        let (mut width, mut end) = (0, 0);
        let mut sheets = Vec::with_capacity(pages.len());
        for page in pages {
            let sheet = Sheet {
                top: end + if sheets.is_empty() { 0 } else { u64::from(gap) },
                width: points(page.width, dots),
                height: points(page.height, dots),
            };
            width = width.max(sheet.width);
            end = sheet.top + u64::from(sheet.height);
            sheets.push(sheet);
        }
        Self {
            sheets,
            width,
            height: end,
        }
    }

    /// The width of the widest page.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The height of all pages and the gaps between them.
    #[must_use]
    pub fn height(&self) -> u64 {
        self.height
    }

    /// The pages of which the frame shows something.
    #[must_use]
    pub fn seen(&self, frame: Frame) -> Range<usize> {
        let end = frame.top.saturating_add(frame.height.into());
        let first = self
            .sheets
            .partition_point(|sheet| sheet.top + u64::from(sheet.height) <= frame.top);
        let last = self.sheets.partition_point(|sheet| sheet.top < end);
        first..last.max(first)
    }

    /// What the frame shows of a page. Nothing when it shows none of it.
    ///
    /// The part is never larger than the frame, so its picture never needs more memory
    /// than the window has points, however large the page is.
    #[must_use]
    pub fn part(&self, page: usize, frame: Frame) -> Option<Part> {
        let sheet = self.sheets.get(page)?;
        // Narrow pages stand in the middle.
        let side = u64::from((self.width - sheet.width) / 2);
        let (left, width) = cut(side, sheet.width, frame.left.into(), frame.width)?;
        let (top, height) = cut(sheet.top, sheet.height, frame.top, frame.height)?;
        Some(Part {
            page,
            left,
            top,
            width,
            height,
        })
    }

    /// Where a page lies: its left and its upper edge, its width and its height.
    #[must_use]
    pub fn sheet(&self, page: usize) -> Option<Lies> {
        let sheet = self.sheets.get(page)?;
        Some(((self.width - sheet.width) / 2, sheet.top, sheet.width, sheet.height))
    }

    /// The place at so many points from the top.
    #[must_use]
    pub fn place(&self, top: u64) -> Place {
        let page = self.sheets.partition_point(|sheet| sheet.top <= top).saturating_sub(1);
        let down = self.sheets.get(page).map_or(0, |sheet| {
            let into = top.saturating_sub(sheet.top).min(sheet.height.into());
            (into << 16) / u64::from(sheet.height)
        });
        Place {
            page,
            down: down as u32,
        }
    }

    /// Points from the top to a place. A place behind the last page is the end.
    #[must_use]
    pub fn top(&self, place: Place) -> u64 {
        self.sheets.get(place.page).map_or(self.height, |sheet| {
            let into = (u64::from(sheet.height) * u64::from(place.down.min(1 << 16))) >> 16;
            sheet.top + into
        })
    }
}

/// Where a frame cuts a page, along one side: how far into the page, and how long.
fn cut(page: u64, long: u32, frame: u64, room: u32) -> Option<(u32, u32)> {
    let start = page.max(frame);
    let end = (page + u64::from(long)).min(frame.saturating_add(room.into()));
    // Both are inside the page, so they fit.
    (start < end).then(|| ((start - page) as u32, (end - start) as u32))
}

#[cfg(test)]
mod tests;
