// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages in the window: a widget inside a `gtk::ScrolledWindow`.
//!
//! It holds what a person looks at and the finished parts. At most one question is with
//! the reader at a time. Until the answer is there, the old parts are shown at their new
//! place and size, so a page never disappears while a person scrolls or enlarges it.

mod drawing;
mod imp;
mod letters;
mod links;
mod paper;

use std::fs::File;
use std::thread;

use beonux_common::handover::words::{Bytes, Picture, Piece};
use beonux_common::handover::{Event, Held};
use beonux_preview_core::ask::{ABOUT, COUNT, LINKS, Look, PAGES, PAPER, SIZES, TEXT, TROUBLE, Trouble, read_sizes};
use beonux_preview_core::info::{self, Fact};
use beonux_preview_core::sight::{Sight, Zoom};
use beonux_preview_core::view::{PLAIN, Part, Size};
use gtk::prelude::*;
use gtk::subclass::prelude::ObjectSubclassIsExt;
use gtk::{gdk, glib};

use crate::book::Book;

/// Points between two pages, before the screen makes them more.
const GAP: f64 = 13.0;

/// What the widget tells the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// The file is open, and its first page can be seen.
    Ready,
    /// Another page or another size is seen.
    Moved,
    /// The search has its first place.
    Found,
    /// A link was pressed that leads out of the file, or one was pointed at.
    Link,
    /// The PDF for the printer is there, or there was no room for it.
    Paper(bool),
    /// The file is not shown.
    Trouble(Trouble),
}

/// A finished part of a page.
#[derive(Debug)]
struct Shown {
    look: Look,
    part: Part,
    texture: gdk::Texture,
}

glib::wrapper! {
    /// The pages of one file.
    pub struct Sheet(ObjectSubclass<imp::Sheet>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Scrollable;
}

impl Sheet {
    /// Without a file. `tell` hears what happens.
    #[must_use]
    pub fn new(tell: impl Fn(News) + 'static) -> Self {
        let sheet: Self = glib::Object::builder()
            .property("accessible-role", gtk::AccessibleRole::Img)
            .property("focusable", true)
            .build();
        sheet.imp().tell.replace(Some(Box::new(tell)));
        sheet
    }

    /// Show this file from its first page.
    pub fn open(&self, file: &File, password: &str) {
        self.close();
        let own = self.imp();
        let visit = own.visit.get();
        let Ok((book, mut window)) = Book::open(file, password) else {
            return self.tell(News::Trouble(Trouble::Broken));
        };
        own.book.replace(Some(book));
        let sheet: glib::SendWeakRef<Self> = self.downgrade().into();
        thread::spawn(move || {
            loop {
                let event = window.hear().ok();
                let last = event.is_none();
                let sheet = sheet.clone();
                // `MainContext::invoke` would call it on this thread while nobody runs the main loop, as when the app ends.
                glib::idle_add_once(move || {
                    if let Some(sheet) = sheet.upgrade().filter(|sheet| sheet.imp().visit.get() == visit) {
                        sheet.hear(event);
                    }
                });
                if last {
                    break;
                }
            }
        });
    }

    /// Show nothing, and end the reader.
    pub fn close(&self) {
        let own = self.imp();
        own.visit.set(own.visit.get() + 1);
        own.book.take();
        own.sight.take();
        own.sizes.take();
        own.shown.take();
        own.asked.take();
        own.waiting.set(0);
        own.letters.take();
        own.text.take();
        own.texts.take();
        own.search.take();
        own.chosen.take();
        own.lettered.set(false);
        own.facts.take();
        own.links.take();
        own.pointed.take();
        own.paper.take();
        self.queue_draw();
    }

    fn tell(&self, news: News) {
        self.imp().tell.borrow().iter().for_each(|tell| tell(news));
    }

    /// What the reader says. Nothing means that it has stopped, and it stops only when it breaks.
    fn hear(&self, event: Option<Event>) {
        let own = self.imp();
        match event {
            Some(Event::Note { about: COUNT, value }) => {
                own.count.set(usize::try_from(value).unwrap_or(PAGES).min(PAGES));
            }
            Some(Event::Note { about: TROUBLE, value }) => self.fail(Trouble::from_number(value)),
            Some(Event::Piece(held, page)) => match held.piece() {
                Piece::Picture(picture) => self.take_part(&held, picture, page),
                piece => self.take_bytes(piece, &held),
            },
            Some(_) => {}
            None => self.fail(Trouble::Broken),
        }
    }

    fn take_bytes(&self, piece: Piece, held: &Held) {
        match piece {
            Piece::Bytes(Bytes { about: SIZES, .. }) => self.take_sizes(held),
            Piece::Bytes(Bytes { about: TEXT, .. }) => self.take_letters(held),
            Piece::Bytes(Bytes { about: ABOUT, .. }) => self.take_facts(held),
            Piece::Bytes(Bytes { about: LINKS, .. }) => self.take_links(held),
            Piece::Bytes(Bytes { about: PAPER, .. }) => self.take_paper(held),
            _ => {}
        }
    }

    fn fail(&self, trouble: Trouble) {
        self.close();
        self.tell(News::Trouble(trouble));
    }

    fn take_facts(&self, held: &Held) {
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        match info::read(&bytes) {
            Some(facts) => drop(self.imp().facts.replace(facts)),
            None => self.fail(Trouble::Broken),
        }
    }

    /// What the file says about itself.
    #[must_use]
    pub fn facts(&self) -> Vec<(Fact, String)> {
        self.imp().facts.borrow().clone()
    }

    /// The sizes come in pieces. After the last one the file is shown.
    fn take_sizes(&self, held: &Held) {
        let own = self.imp();
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        let mut sizes: Vec<Size> = own.sizes.take();
        if own.sight.borrow().is_some() || !read_sizes(&bytes, own.count.get(), &mut sizes) {
            return self.fail(Trouble::Broken);
        }
        if sizes.len() < own.count.get() {
            own.sizes.replace(sizes);
            return;
        }
        let scale = self.scale();
        let sight = Sight::new(
            sizes,
            (f64::from(PLAIN) * scale).round() as u32,
            (GAP * scale).round() as u16,
        );
        own.sight.replace(Some(sight));
        self.fit_in();
        self.tell(News::Ready);
    }

    /// A finished part replaces what was seen of its page.
    fn take_part(&self, held: &Held, picture: Picture, page: u64) {
        let own = self.imp();
        let asked = own.asked.borrow().as_ref().and_then(|(look, parts)| {
            let part = parts.iter().find(|part| part.page as u64 == page)?;
            Some((*look, *part, drawing::texture(held, picture, *part)?))
        });
        let Some((look, part, texture)) = asked else {
            return self.fail(Trouble::Broken);
        };
        let new = Shown { look, part, texture };
        own.shown.borrow_mut().retain(|old| old.part.page != part.page);
        own.shown.borrow_mut().push(new);
        self.queue_draw();
        own.waiting.set(own.waiting.get().saturating_sub(1));
        if own.waiting.get() == 0 {
            self.answered();
        }
    }

    /// The reader has nothing more to say to the last question.
    fn answered(&self) {
        let own = self.imp();
        // What nobody sees any more gives its memory back.
        own.shown.borrow_mut().retain(|shown| seen(&own.asked, shown));
        self.ask();
    }

    /// Ask for what the window shows now, and then for letters. Each answer asks again, so while
    /// one is still to come there is nothing to do.
    fn ask(&self) {
        let own = self.imp();
        if own.waiting.get() > 0 || own.letters.get().is_some() || self.printing().is_some() {
            return;
        }
        let wish = own.sight.borrow().as_ref().map(|sight| (sight.look(), sight.parts()));
        let book = own.book.borrow();
        if *own.asked.borrow() == wish {
            let page = self.wanted();
            own.letters.set(page);
            // As below, an error is heard of soon.
            let wanted = page.zip(book.as_ref());
            return wanted.iter().for_each(|(page, book)| drop(book.ask_letters(*page)));
        }
        wish.iter().zip(book.iter()).for_each(|((look, parts), book)| {
            // When it cannot be sent, the reader has stopped, and `hear` tells it.
            let _ = book.ask(*look, parts);
            own.waiting.set(parts.len());
        });
        own.asked.replace(wish);
    }

    /// Points of the screen for one of GTK.
    fn scale(&self) -> f64 {
        let surface = self.native().and_then(|native| native.surface());
        surface.map_or(1.0, |surface| surface.scale())
    }

    /// Change what is looked at, then draw it and move the scroll bars.
    fn change(&self, with: impl FnOnce(&mut Sight)) {
        let own = self.imp();
        let bars = own.sight.borrow_mut().as_mut().map(|sight| {
            with(sight);
            imp::bars(sight)
        });
        let Some(bars) = bars else { return };
        own.move_bars(bars);
        self.ask();
        self.queue_draw();
        self.tell(News::Moved);
    }

    /// The widget has another size.
    fn fit_in(&self) {
        let scale = self.scale();
        let [width, height] = [self.width(), self.height()].map(|side| (f64::from(side) * scale).round() as u32);
        self.change(|sight| {
            let [width, height] = drawing::within_a_place(width, height);
            sight.resize(width, height);
        });
    }

    /// Choose the size around the middle of the window.
    pub fn zoom(&self, zoom: Zoom) {
        self.change(|sight| {
            let frame = sight.frame();
            sight.zoom(zoom, frame.width / 2, frame.height / 2);
        });
    }

    /// One step larger or smaller, around a point of the widget or the middle.
    pub fn step(&self, larger: bool, at: Option<(f64, f64)>) {
        let scale = self.scale();
        self.change(|sight| {
            let frame = sight.frame();
            let middle = (frame.width / 2, frame.height / 2);
            let (x, y) = at.map_or(middle, |(x, y)| ((x * scale) as u32, (y * scale) as u32));
            sight.step(larger, x, y);
        });
    }

    /// The wheel was turned at a point. With Ctrl held it enlarges, else it scrolls.
    pub fn turn_wheel(&self, held: bool, turned: f64, at: Option<(f64, f64)>) -> glib::Propagation {
        if !held || turned == 0.0 {
            return glib::Propagation::Proceed;
        }
        self.step(turned < 0.0, at);
        glib::Propagation::Stop
    }

    /// Turn every page to the right by a quarter.
    pub fn turn(&self) {
        self.change(Sight::turn);
    }

    /// Show a page from its top.
    pub fn show_page(&self, page: usize) {
        self.change(|sight| sight.open(page));
    }

    /// The page that is seen, from 0, how many there are, and the size in hundredths.
    #[must_use]
    pub fn state(&self) -> Option<(usize, usize, u32)> {
        let sight = self.imp().sight.borrow();
        sight
            .as_ref()
            .map(|sight| (sight.page(), self.imp().count.get(), sight.percent()))
    }
}

/// Whether this belongs to what was asked for last.
fn seen(asked: &std::cell::RefCell<Option<(Look, Vec<Part>)>>, shown: &Shown) -> bool {
    let asked = asked.borrow();
    asked
        .as_ref()
        .is_some_and(|(look, parts)| *look == shown.look && parts.contains(&shown.part))
}
