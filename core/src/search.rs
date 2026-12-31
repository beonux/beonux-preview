// SPDX-License-Identifier: GPL-3.0-or-later
//! Looking for words in the whole file, page by page.
//!
//! The search begins at the page that a person sees and goes once around. The first place
//! that is found from there on is the one they want to see, and later ones do not move it.

use crate::text::{Area, Text};

/// The most places that are kept. After them the search ends.
pub const MOST: usize = 10_000;

/// A place where the words stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Its page, from 0.
    pub page: usize,
    /// What to mark, one for each line.
    pub marks: Vec<Area>,
}

/// What a person hears of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// Nothing yet, and there are pages left.
    Searching,
    /// The words are nowhere.
    Nothing,
    /// The number of the place that is shown, from 1, and how many there are so far.
    Place(usize, usize),
    /// The same, with so many that the search has ended early.
    Many(usize, usize),
}

/// One search.
#[derive(Debug)]
pub struct Search {
    words: String,
    start: usize,
    /// How many pages the file has, and how many of them were read.
    pages: usize,
    read: usize,
    /// In the order of the file.
    hits: Vec<Hit>,
    /// The one that is shown.
    at: usize,
}

impl Search {
    /// Look for these words from this page on.
    #[must_use]
    pub fn new(words: &str, start: usize, pages: usize) -> Self {
        Self {
            words: words.to_owned(),
            start,
            pages,
            read: 0,
            hits: Vec::new(),
            at: 0,
        }
    }

    /// The page to read next. Nothing when the search has ended.
    #[must_use]
    pub fn wanted(&self) -> Option<usize> {
        let more = self.read < self.pages && self.hits.len() < MOST;
        more.then(|| (self.start + self.read) % self.pages)
    }

    /// Look at the letters of the page that was wanted.
    pub fn take(&mut self, text: &Text) {
        let Some(page) = self.wanted() else { return };
        self.read += 1;
        let hit = |range| Hit {
            page,
            marks: text.marks(range),
        };
        let mut found = text.find(&self.words);
        found.truncate(MOST - self.hits.len());
        self.put(page, found.into_iter().map(hit).collect());
    }

    /// Keep the places of a page. Pages before the first one come last, and what is shown must not change with them.
    fn put(&mut self, page: usize, found: Vec<Hit>) {
        if self.hit().is_some_and(|hit| hit.page > page) {
            self.at += found.len();
        }
        let before = self.hits.partition_point(|hit| hit.page < page);
        self.hits.splice(before..before, found);
    }

    /// The place that is shown.
    #[must_use]
    pub fn hit(&self) -> Option<&Hit> {
        self.hits.get(self.at)
    }

    /// How far it is.
    #[must_use]
    pub fn found(&self) -> Found {
        match self.hits.len() {
            0 if self.wanted().is_some() => Found::Searching,
            0 => Found::Nothing,
            MOST => Found::Many(self.at + 1, MOST),
            count => Found::Place(self.at + 1, count),
        }
    }

    /// Go to the next place or the one before. After the last comes the first.
    pub fn step(&mut self, forward: bool) {
        let count = self.hits.len().max(1);
        self.at = (self.at + if forward { 1 } else { count - 1 }) % count;
    }

    /// What to mark on a page, and whether it belongs to the place that is shown.
    pub fn marks(&self, page: usize) -> impl Iterator<Item = (Area, bool)> {
        let first = self.hits.partition_point(|hit| hit.page < page);
        let here = self.hits.iter().enumerate().skip(first);
        here.take_while(move |(_, hit)| hit.page == page)
            .flat_map(move |(at, hit)| hit.marks.iter().map(move |&mark| (mark, at == self.at)))
    }
}

#[cfg(test)]
mod tests;
