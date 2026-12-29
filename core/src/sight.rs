// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person looks at: how large, how far down, and turned how far.
//!
//! The window tells this of each scroll, press and pinch, and then asks which parts to
//! draw. All lengths are points of the screen, so on a dense screen they are more than
//! those of GTK. The place under a finger stays under it when the size changes.

use crate::ask::{Look, PARTS};
use crate::view::{Column, DOTS, Frame, Part, Place, Size, fit_page, fit_width, step};

/// How the size is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zoom {
    /// The whole page is seen. Nothing grows over 100 % for it.
    Page,
    /// The page is as wide as the window.
    Width,
    /// So many dots for an inch.
    Dots(u32),
}

/// What a person looks at.
#[derive(Debug)]
pub struct Sight {
    pages: Vec<Size>,
    plain: u32,
    gap: u16,
    quarters: u8,
    zoom: Zoom,
    dots: u32,
    column: Column,
    frame: Frame,
}

impl Sight {
    /// Look at the first of these pages. `plain` is the dots for an inch at 100 % on this
    /// screen, and `gap` the points between two pages.
    #[must_use]
    pub fn new(pages: Vec<Size>, plain: u32, gap: u16) -> Self {
        let frame = Frame {
            left: 0,
            top: 0,
            width: 1,
            height: 1,
        };
        let column = Column::new(&pages, DOTS.0, gap);
        Self {
            pages,
            plain: plain.clamp(DOTS.0, DOTS.1),
            gap,
            quarters: 0,
            zoom: Zoom::Page,
            dots: DOTS.0,
            column,
            frame,
        }
    }

    /// The window has this many points now. The upper edge stays where it is in the text.
    pub fn resize(&mut self, width: u32, height: u32) {
        let place = self.column.place(self.frame.top);
        (self.frame.width, self.frame.height) = (width.max(1), height.max(1));
        self.lay_out();
        self.scroll(self.frame.left, self.column.top(place));
    }

    /// Show what is so far from the left and from the top, or as far as there is something.
    pub fn scroll(&mut self, left: u32, top: u64) {
        let room = self.column.height().saturating_sub(self.frame.height.into());
        self.frame.top = top.min(room);
        self.frame.left = left.min(self.column.width().saturating_sub(self.frame.width));
    }

    /// Choose the size. What is at `x` and `y` in the window stays there.
    pub fn zoom(&mut self, zoom: Zoom, x: u32, y: u32) {
        let place = self.column.place(self.frame.top + u64::from(y));
        let across = u64::from(self.frame.left) + u64::from(x);
        let before = u64::from(self.column.width().max(1));
        self.zoom = zoom;
        self.lay_out();
        let left = (across * u64::from(self.column.width()) / before).saturating_sub(x.into());
        let top = self.column.top(place).saturating_sub(y.into());
        self.scroll(u32::try_from(left).unwrap_or(u32::MAX), top);
    }

    /// One step larger or smaller, around `x` and `y` in the window.
    pub fn step(&mut self, larger: bool, x: u32, y: u32) {
        self.zoom(Zoom::Dots(step(self.dots, larger, self.plain)), x, y);
    }

    /// Turn every page to the right by a quarter, and stay on this page.
    pub fn turn(&mut self) {
        let page = self.page();
        self.quarters = (self.quarters + 1) % 4;
        self.lay_out();
        self.open(page);
    }

    /// Show a page from its top. One that is not there is the last.
    pub fn open(&mut self, page: usize) {
        let page = page.min(self.pages.len().saturating_sub(1));
        self.scroll(self.frame.left, self.column.top(Place { page, down: 0 }));
    }

    /// The page in the middle of the window, from 0.
    #[must_use]
    pub fn page(&self) -> usize {
        self.column
            .place(self.frame.top + u64::from(self.frame.height / 2))
            .page
    }

    /// The size in hundredths of the plain one.
    #[must_use]
    pub fn percent(&self) -> u32 {
        (self.dots * 100 + self.plain / 2) / self.plain
    }

    /// How the reader draws the parts.
    #[must_use]
    pub fn look(&self) -> Look {
        Look {
            dots: self.dots,
            quarters: self.quarters,
        }
    }

    /// The parts that the window shows, from the top.
    #[must_use]
    pub fn parts(&self) -> Vec<Part> {
        let seen = self.column.seen(self.frame).take(PARTS);
        seen.filter_map(|page| self.column.part(page, self.frame)).collect()
    }

    /// Where the pages lie.
    #[must_use]
    pub fn column(&self) -> &Column {
        &self.column
    }

    /// What the window shows of them.
    #[must_use]
    pub fn frame(&self) -> Frame {
        self.frame
    }

    /// Put the pages below each other at the size that was chosen. The widest and the
    /// highest side count, so that the size does not jump from page to page.
    fn lay_out(&mut self) {
        let pages: Vec<Size> = self.pages.iter().map(|page| page.turned(self.quarters)).collect();
        let most = |side: fn(Size) -> u32| pages.iter().copied().map(side).max().unwrap_or(1);
        let largest = Size::new(most(Size::width), most(Size::height));
        self.dots = match self.zoom {
            Zoom::Page => fit_page(largest, self.frame.width, self.frame.height).min(self.plain),
            Zoom::Width => fit_width(largest, self.frame.width),
            Zoom::Dots(dots) => dots.clamp(DOTS.0, DOTS.1),
        };
        self.column = Column::new(&pages, self.dots, self.gap);
    }
}

#[cfg(test)]
mod tests;
