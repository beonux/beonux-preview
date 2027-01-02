// SPDX-License-Identifier: GPL-3.0-or-later
//! The links on the pages. Nothing opens here: a link out of the file is told to the window,
//! which shows a person where it leads.

use beonux_common::handover::Held;
use beonux_preview_core::ask::Trouble;
use beonux_preview_core::link::{self, Link, To};
use beonux_preview_core::text::Area;
use gtk::prelude::*;
use gtk::subclass::prelude::ObjectSubclassIsExt;

use super::{News, Sheet};

impl Sheet {
    /// The links of the page whose letters were asked for.
    pub(super) fn take_links(&self, held: &Held) {
        let own = self.imp();
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        let found = link::read(&bytes, own.count.get());
        match found.filter(|&(page, _)| Some(page) == own.letters.get()) {
            Some(found) => {
                let mut links = own.links.borrow_mut();
                // Said again, they take the place of the old ones, or they could fill the memory.
                links.retain(|(page, _)| *page != found.0);
                links.push(found);
            }
            None => self.fail(Trouble::Broken),
        }
    }

    /// A place of the widget in points of the screen.
    pub(super) fn dots(&self, (x, y): (f64, f64)) -> [u32; 2] {
        let scale = self.scale();
        [x, y].map(|side| (side * scale) as u32)
    }

    /// The page and the point of it that is seen at a place of the widget.
    fn on(&self, at: (f64, f64)) -> Option<(usize, [u32; 2])> {
        self.imp().sight.borrow().as_ref()?.on(self.dots(at))
    }

    fn link_at(&self, at: (f64, f64)) -> Option<(usize, Link)> {
        let (page, point) = self.on(at)?;
        let links = self.imp().links.borrow();
        let (_, links) = links.iter().find(|(number, _)| *number == page)?;
        Some((page, link::at(links, point)?.clone()))
    }

    /// Press the link at a place of the widget. One inside of the file is followed at once.
    pub(super) fn follow(&self, at: (f64, f64)) {
        match self.link_at(at) {
            Some((_, Link { to: To::Page(page), .. })) => self.show_page(page),
            Some(found) => self.point_at(found),
            None => {}
        }
    }

    /// Point at the next link of the page that is seen, for a person without a pointer.
    pub fn next_link(&self) {
        let Some((page, ..)) = self.state() else { return };
        if let Some(link) = self.link_after(page) {
            self.change(|sight| sight.reveal(page, link.area));
            self.point_at((page, link));
        }
    }

    /// The link of this page behind the one that is pointed at, or its first one.
    fn link_after(&self, page: usize) -> Option<Link> {
        let links = self.imp().links.borrow();
        let (_, links) = links.iter().find(|(number, _)| *number == page)?;
        let before = self.link();
        let at = links.iter().position(|link| Some(link) == before.as_ref());
        links.get(at.map_or(0, |at| (at + 1) % links.len())).cloned()
    }

    fn point_at(&self, found: (usize, Link)) {
        self.imp().pointed.replace(Some(found));
        self.queue_draw();
        self.tell(News::Link);
    }

    /// The link that was pressed and still waits for an answer.
    #[must_use]
    pub fn link(&self) -> Option<Link> {
        self.imp().pointed.borrow().as_ref().map(|(_, link)| link.clone())
    }

    /// It has its answer.
    pub fn forget_link(&self) {
        self.imp().pointed.take();
        self.queue_draw();
    }

    /// Where the link that was pressed lies on this page.
    pub(super) fn pointed(&self, page: usize) -> Option<Area> {
        let pointed = self.imp().pointed.borrow();
        pointed
            .as_ref()
            .filter(|(on, _)| *on == page)
            .map(|(_, link)| link.area)
    }

    /// The pointer is a hand over a link, and a line over letters.
    pub fn hover(&self, at: (f64, f64)) {
        let letters = self
            .on(at)
            .and_then(|(page, _)| self.with_text(page, |text| text.count() > 0));
        let name = match (self.link_at(at), letters) {
            (Some(_), _) => Some("pointer"),
            (None, Some(true)) => Some("text"),
            _ => None,
        };
        self.set_cursor_from_name(name);
    }
}
