// SPDX-License-Identifier: GPL-3.0-or-later
//! The letters of the pages: searching them, choosing some and copying them.
//!
//! The reader hands over the letters of one page at a time: first of the pages that are
//! seen, then of those that the search wants. Only the letters of pages that are seen, or
//! of which some are chosen, stay in memory.

use std::ops::Range;

use beonux_common::handover::Held;
use beonux_preview_core::ask::{Trouble, read_head};
use beonux_preview_core::search::{Found, Search};
use beonux_preview_core::text::{Area, Text};
use gtk::gdk;
use gtk::prelude::*;
use gtk::subclass::prelude::ObjectSubclassIsExt;

use super::{News, Sheet};

/// How a person points at letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    /// Begin here, with nothing chosen yet.
    Begin,
    /// Choose everything from the beginning to here.
    To,
    /// Choose the word here.
    Word,
}

impl Pick {
    /// Where the choice begins and where it is now, and whether it holds anything. `near` is the letter that a person
    /// points at, and `start` where they began.
    fn ends(self, text: &Text, near: usize, start: Option<usize>) -> ([usize; 2], bool) {
        match (self, start) {
            (Self::To, Some(start)) => ([start, near], true),
            (Self::Word, _) => {
                let word = text.word(near);
                ([word.start, word.end - 1], true)
            }
            _ => ([near; 2], false),
        }
    }
}

/// Letters that are chosen, all on one page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chosen {
    page: usize,
    /// Where it began and where it is now. Nothing is chosen while they were never apart.
    ends: [usize; 2],
    any: bool,
}

impl Chosen {
    fn range(self) -> Range<usize> {
        let [a, b] = self.ends;
        if self.any { a.min(b)..a.max(b) + 1 } else { 0..0 }
    }
}

/// On white paper these keep black letters black: the paper is coloured, never the ink.
const FOUND: [f32; 3] = [1.0, 0.88, 0.54];
const SHOWN: [f32; 3] = [1.0, 0.69, 0.23];
const CHOSEN: [f32; 3] = [0.79, 0.80, 0.96];

impl Sheet {
    /// Look for these words from the page that is seen on. No words end the search.
    pub fn search(&self, words: &str) {
        let own = self.imp();
        let page = self.state().filter(|_| !words.trim().is_empty());
        let search = page.map(|(page, count, _)| Search::new(words, page, count));
        own.search.replace(search);
        self.ask();
        self.queue_draw();
        self.tell(News::Moved);
    }

    /// Show the next place, or the one before.
    pub fn next_place(&self, forward: bool) {
        self.imp()
            .search
            .borrow_mut()
            .iter_mut()
            .for_each(|search| search.step(forward));
        self.show_place();
    }

    /// Bring the place that is shown into the window.
    pub fn show_place(&self) {
        let hit = self
            .imp()
            .search
            .borrow()
            .as_ref()
            .and_then(|search| search.hit().cloned());
        hit.iter().for_each(|hit| {
            let mark = hit.marks.first().copied();
            mark.iter()
                .for_each(|&mark| self.change(|sight| sight.reveal(hit.page, mark)));
        });
    }

    /// How far the search is. Nothing without one.
    #[must_use]
    pub fn found(&self) -> Option<Found> {
        self.imp().search.borrow().as_ref().map(Search::found)
    }

    /// A mouse or a finger went down. With Shift held a mouse goes on from the last beginning.
    /// A finger may be about to scroll, so nothing happens yet.
    pub fn press(&self, finger: bool, further: bool, at: (f64, f64)) {
        self.imp().resting.set(false);
        if !finger {
            self.pick(if further { Pick::To } else { Pick::Begin }, at);
        }
    }

    /// A finger rested on a word. From now on it chooses letters.
    pub fn rest(&self, at: (f64, f64)) {
        self.imp().resting.set(true);
        self.pick(Pick::Word, at);
    }

    /// It moves while it is down.
    pub fn move_on(&self, finger: bool, to: (f64, f64)) {
        if !finger || self.imp().resting.get() {
            self.pick(Pick::To, to);
        }
    }

    /// It went up without having moved. Two clicks or taps choose a word, and one tap of a
    /// finger that did not rest chooses nothing any more.
    pub fn release(&self, finger: bool, times: i32, at: (f64, f64)) {
        if times == 2 {
            self.pick(Pick::Word, at);
            return;
        }
        if finger && !self.imp().resting.get() {
            self.pick(Pick::Begin, at);
        }
        if times == 1 && self.chosen().is_none() {
            self.follow(at);
        }
    }

    /// Point at letters, at a place of the widget.
    fn pick(&self, pick: Pick, at: (f64, f64)) {
        let own = self.imp();
        let at = self.dots(at);
        let under = own.sight.borrow().as_ref().and_then(|sight| sight.under(at));
        let Some((page, point)) = under else { return };
        let before = own.chosen.get();
        let start = before.filter(|before| before.page == page).map(|before| before.ends[0]);
        let chosen = self.with_text(page, |text| {
            let (ends, any) = pick.ends(text, text.near(point)?, start);
            Some(Chosen { page, ends, any })
        });
        // On another page, what is chosen stays as it is while the pointer moves.
        let away = pick == Pick::To && before.is_some_and(|before| before.page != page);
        if !away {
            self.set_chosen(chosen.flatten());
        }
    }

    /// Choose every letter of the page that is seen.
    pub fn pick_all(&self) {
        let page = self.state().map_or(0, |(page, ..)| page);
        let last = self.with_text(page, |text| text.count().checked_sub(1)).flatten();
        self.set_chosen(last.map(|last| Chosen {
            page,
            ends: [0, last],
            any: true,
        }));
    }

    fn set_chosen(&self, chosen: Option<Chosen>) {
        self.imp().chosen.set(chosen);
        self.queue_draw();
        self.tell(News::Moved);
    }

    /// The letters that are chosen.
    #[must_use]
    pub fn chosen(&self) -> Option<String> {
        let chosen = self.imp().chosen.get()?;
        let words = self.with_text(chosen.page, |text| text.copy(chosen.range()))?;
        Some(words).filter(|words| !words.is_empty())
    }

    pub(super) fn with_text<T>(&self, page: usize, with: impl FnOnce(&Text) -> T) -> Option<T> {
        let texts = self.imp().texts.borrow();
        texts
            .iter()
            .find(|(number, _)| *number == page)
            .map(|(_, text)| with(text))
    }

    /// The page whose letters are needed next.
    pub(super) fn wanted(&self) -> Option<usize> {
        let asked = self.imp().asked.borrow();
        let seen: Vec<usize> = asked
            .iter()
            .flat_map(|(_, parts)| parts)
            .map(|part| part.page)
            .collect();
        drop(asked);
        self.keep_only(&seen);
        let missing = seen.into_iter().find(|&page| self.with_text(page, |_| ()).is_none());
        missing.or_else(|| self.search_what_is_here())
    }

    /// Let go of the letters and links of pages that are neither seen nor hold what is chosen.
    fn keep_only(&self, seen: &[usize]) {
        let own = self.imp();
        let chosen = own.chosen.get().map(|chosen| chosen.page);
        let mut texts = own.texts.borrow_mut();
        texts.retain(|(page, _)| seen.contains(page) || chosen == Some(*page));
        let mut links = own.links.borrow_mut();
        links.retain(|(page, _)| texts.iter().any(|(number, _)| number == page));
    }

    /// Search the pages whose letters are here. Gives the first one whose letters are not.
    fn search_what_is_here(&self) -> Option<usize> {
        loop {
            let page = self.imp().search.borrow().as_ref()?.wanted()?;
            if self.with_text(page, |text| self.look_through(page, text)).is_none() {
                return Some(page);
            }
        }
    }

    /// Search these letters, if this page is the next one. The first place that is found is shown.
    fn look_through(&self, page: usize, text: &Text) {
        let mut search = self.imp().search.borrow_mut();
        let first = search
            .iter_mut()
            .filter(|search| search.wanted() == Some(page))
            .any(|search| {
                let before = search.hit().is_some();
                search.take(text);
                !before && search.hit().is_some()
            });
        drop(search);
        self.queue_draw();
        self.tell(if first { News::Found } else { News::Moved });
    }

    /// Whether there may be something to search: a page with letters was seen, or there are more pages.
    #[must_use]
    pub fn has_letters(&self) -> bool {
        self.imp().lettered.get() || self.imp().count.get() > 1
    }

    /// Letters of the page that was asked for.
    pub(super) fn take_letters(&self, held: &Held) {
        let own = self.imp();
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        let mut text = own.text.take();
        let page = own.letters.get();
        let right = read_head(&bytes)
            .filter(|&(number, _, letters)| Some(number) == page && text.read(letters))
            .map(|(number, more, _)| (number, more));
        match right {
            None => self.fail(Trouble::Broken),
            Some((_, true)) => drop(own.text.replace(text)),
            Some((number, false)) => {
                own.letters.set(None);
                // A picture, or a page that was scanned, has nothing to choose.
                let any = text.count() > 0;
                self.set_cursor_from_name(any.then_some("text"));
                own.lettered.set(own.lettered.get() || any);
                self.look_through(number, &text);
                own.texts.borrow_mut().push((number, text));
                self.answered();
            }
        }
    }

    /// What to mark on a page, and in which colour.
    pub(super) fn marks(&self, page: usize) -> Vec<(Area, gdk::RGBA)> {
        let own = self.imp();
        let colour = |[red, green, blue]: [f32; 3]| gdk::RGBA::new(red, green, blue, 1.0);
        let search = own.search.borrow();
        let found = search.iter().flat_map(|search| search.marks(page));
        let mut marks: Vec<(Area, gdk::RGBA)> = found
            .map(|(mark, shown)| (mark, colour(if shown { SHOWN } else { FOUND })))
            .collect();
        let chosen = own.chosen.get().filter(|chosen| chosen.page == page);
        let chosen = chosen.and_then(|chosen| self.with_text(page, |text| text.marks(chosen.range())));
        marks.extend(self.pointed(page).map(|mark| (mark, colour(CHOSEN))));
        marks.extend(chosen.into_iter().flatten().map(|mark| (mark, colour(CHOSEN))));
        marks
    }
}
