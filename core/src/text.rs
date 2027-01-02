// SPDX-License-Identifier: GPL-3.0-or-later
//! The letters of a page: finding words in them, marking them and copying them.
//!
//! The reader hands over each letter with the place it has on the page, in the order in which
//! the page is read. All the rest is counted here, outside of the locked process, so the
//! reader never learns what a person looks for.

use std::ops::Range;

use crate::ask::Look;
use crate::view::{LONGEST, Size, points};

/// The most letters that Preview takes from one page.
pub const MOST: usize = 500_000;
/// Bytes that a letter takes in a piece about letters.
pub const EACH: usize = 20;

/// A rectangle on a page that is not turned, in hundredths of a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    /// From the left side of the page.
    pub left: u32,
    /// From the top of the page.
    pub top: u32,
    /// The other side, from the left side of the page.
    pub right: u32,
    /// The lower end, from the top of the page.
    pub bottom: u32,
}

impl Area {
    /// The rectangle with two corners, in any order, kept within what a page can be.
    #[must_use]
    pub fn new([left, top, right, bottom]: [u32; 4]) -> Self {
        let within = |side: u32| side.min(LONGEST);
        Self {
            left: within(left.min(right)),
            top: within(top.min(bottom)),
            right: within(left.max(right)),
            bottom: within(top.max(bottom)),
        }
    }

    /// The smallest rectangle around two.
    fn with(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    /// Whether the other one stands in the same line: its middle is between top and bottom.
    fn beside(self, other: Self) -> bool {
        (self.top..=self.bottom).contains(&u32::midpoint(other.top, other.bottom))
    }

    /// How far a point is away, squared. Nothing inside.
    fn far(self, [across, down]: [u32; 2]) -> u64 {
        let away = |from: u32, to: u32, at: u32| {
            let at = at.min(LONGEST);
            u64::from(at.abs_diff(at.clamp(from, to)))
        };
        let (x, y) = (away(self.left, self.right, across), away(self.top, self.bottom, down));
        x * x + y * y
    }

    /// The rectangle on a page that is turned, still in hundredths of a point.
    #[must_use]
    pub fn turned(self, page: Size, quarters: u8) -> Self {
        let [left, top] = turn([self.left, self.top], page, quarters);
        let [right, bottom] = turn([self.right, self.bottom], page, quarters);
        Self::new([left, top, right, bottom])
    }

    /// The same in points of the screen, from the corner of the page as it is seen: left, top,
    /// right and bottom.
    #[must_use]
    pub fn shown(self, page: Size, look: Look) -> [u32; 4] {
        let area = self.turned(page, look.quarters);
        [area.left, area.top, area.right, area.bottom].map(|side| points(side, look.dots))
    }
}

/// Where a point of the page lies after some quarter turns to the right.
fn turn([across, down]: [u32; 2], page: Size, quarters: u8) -> [u32; 2] {
    let right = page.width().saturating_sub(across);
    let below = page.height().saturating_sub(down);
    match quarters % 4 {
        0 => [across, down],
        1 => [below, across],
        2 => [right, below],
        _ => [down, right],
    }
}

/// The point of the page that is seen at so many points of the screen from its corner.
#[must_use]
pub fn under(at: [u32; 2], page: Size, look: Look) -> [u32; 2] {
    let dots = u64::from(look.dots.max(1));
    let back = at.map(|side| (u64::from(side) * 7_200 / dots).min(LONGEST.into()) as u32);
    turn(back, page.turned(look.quarters), 4 - look.quarters % 4)
}

/// One letter, space or end of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letter {
    /// What it is.
    pub sign: char,
    /// Where it stands.
    pub area: Area,
}

/// Letters as bytes.
#[must_use]
pub fn write(letters: &[Letter]) -> Vec<u8> {
    letters
        .iter()
        .flat_map(|Letter { sign, area }| [*sign as u32, area.left, area.top, area.right, area.bottom])
        .flat_map(u32::to_le_bytes)
        .collect()
}

/// The letters of one page.
#[derive(Debug, Default)]
pub struct Text {
    letters: Vec<Letter>,
}

impl Text {
    /// Add the letters in `bytes` to those before. False when there are too many, or half of one.
    ///
    /// The locked process may say anything: a sign that is none becomes the mark for an unknown
    /// one, and a place is kept within the page.
    #[must_use]
    pub fn read(&mut self, bytes: &[u8]) -> bool {
        let each = bytes.chunks_exact(EACH);
        if !each.remainder().is_empty() || self.letters.len() + each.len() > MOST {
            return false;
        }
        self.letters.extend(each.map(|letter| {
            let number = |at: usize| {
                letter[4 * at..][..4]
                    .iter()
                    .rev()
                    .fold(0, |sum, &byte| sum << 8 | u32::from(byte))
            };
            Letter {
                sign: char::from_u32(number(0)).unwrap_or(char::REPLACEMENT_CHARACTER),
                area: Area::new([number(1), number(2), number(3), number(4)]),
            }
        }));
        true
    }

    /// How many letters there are.
    #[must_use]
    pub fn count(&self) -> usize {
        self.letters.len()
    }

    /// Where these words are. Large and small letters are the same, and so are all spaces and
    /// ends of lines.
    #[must_use]
    pub fn find(&self, words: &str) -> Vec<Range<usize>> {
        let wanted: Vec<char> = plain(words.trim().chars()).map(|(_, sign)| sign).collect();
        let all: Vec<_> = plain(self.letters.iter().map(|letter| letter.sign)).collect();
        let mut found = Vec::new();
        let mut at = 0;
        while let Some(some) = all.get(at..at + wanted.len()).filter(|some| !some.is_empty()) {
            let is_same = some.iter().map(|(_, sign)| sign).eq(&wanted);
            found.extend(is_same.then(|| range(some)));
            at += if is_same { wanted.len() } else { 1 };
        }
        found
    }

    /// The letter that is nearest to a point of the page.
    #[must_use]
    pub fn near(&self, at: [u32; 2]) -> Option<usize> {
        (0..self.letters.len()).min_by_key(|&number| self.letters[number].area.far(at))
    }

    /// The word around a letter, or the letter alone when it belongs to none.
    #[must_use]
    pub fn word(&self, at: usize) -> Range<usize> {
        let (before, after) = self.letters.split_at(at.min(self.letters.len()));
        let inside = |letter: &&Letter| letter.sign.is_alphanumeric();
        let on = after.iter().take_while(inside).count();
        let back = before.iter().rev().take_while(inside).count();
        let at = before.len();
        if on == 0 {
            at..at + after.len().min(1)
        } else {
            at - back..at + on
        }
    }

    /// The letters as they are copied.
    #[must_use]
    pub fn copy(&self, range: Range<usize>) -> String {
        self.some(range).iter().map(|letter| letter.sign).collect()
    }

    /// The places of these letters, one for each line, to mark them.
    #[must_use]
    pub fn marks(&self, range: Range<usize>) -> Vec<Area> {
        let mut marks: Vec<Area> = Vec::new();
        let signs = self.some(range).iter().filter(|letter| !letter.sign.is_control());
        for &Letter { area, .. } in signs {
            match marks.last_mut() {
                Some(last) if last.beside(area) => *last = last.with(area),
                _ => marks.push(area),
            }
        }
        marks
    }

    /// The letters of a range, as far as there are any.
    fn some(&self, range: Range<usize>) -> &[Letter] {
        let end = range.end.min(self.letters.len());
        &self.letters[range.start.min(end)..end]
    }
}

/// From the first of these signs to the last. There is one at least.
fn range(signs: &[(usize, char)]) -> Range<usize> {
    signs[0].0..signs[signs.len() - 1].0 + 1
}

/// Signs as they are compared: small, written out, and with one space for any number of them.
/// Each stands with the number of the sign that it comes from.
fn plain(signs: impl Iterator<Item = char>) -> impl Iterator<Item = (usize, char)> {
    let mut space = false;
    signs
        .enumerate()
        .filter(move |(_, sign)| {
            let before = std::mem::replace(&mut space, sign.is_whitespace());
            !(before && space)
        })
        .flat_map(|(at, sign)| {
            apart(sign)
                .chars()
                .flat_map(char::to_lowercase)
                .map(move |one| (at, one))
                .collect::<Vec<_>>()
        })
}

/// A sign that stands for several letters, as those letters.
fn apart(sign: char) -> String {
    let letters = match sign {
        'ﬀ' => "ff",
        'ﬁ' => "fi",
        'ﬂ' => "fl",
        'ﬃ' => "ffi",
        'ﬄ' => "ffl",
        // A place where a word may be cut. Nobody sees it.
        '\u{ad}' => "",
        _ if sign.is_whitespace() => " ",
        _ => return sign.to_string(),
    };
    letters.to_owned()
}

#[cfg(test)]
mod tests;
