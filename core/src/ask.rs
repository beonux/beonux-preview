// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window asks of the reader, and what the reader says of a file, as numbers.
//!
//! The hand-over of beonux-common carries notes of one number and pieces of bytes. This
//! file says what they mean. The window trusts neither: whatever comes gives a value that
//! can be, or nothing.

use crate::view::{DOTS, Part, Size};

/// The most pages that Preview shows.
pub const PAGES: usize = 100_000;
/// The longest side of a part. A window is not larger.
pub const SIDE: u32 = 16_384;

/// The most parts that a window asks for in one turn. A window sees fewer, as pages are not
/// smaller than their dots allow. It begins at most one turn for each picture of the screen:
/// some 250 orders that wait make the hand-over call the reader deaf.
pub const PARTS: usize = 32;

/// Notes of the window: how large, then for each part where it is and how long its sides are.
/// The first one comes with a new turn.
pub const LOOK: u8 = 1;
/// The page and the corner of a part.
pub const WHERE: u8 = 2;
/// The sides of the part at the last [`WHERE`]. The reader draws it now.
pub const DRAW: u8 = 3;

/// A note of the window: the letters of this page are wanted.
pub const LETTERS: u8 = 4;
/// A note of the window: a PDF of the whole file is wanted, for a printer.
pub const PRINT: u8 = 5;

/// The longest password in bytes that the reader takes.
pub const PASSWORD: usize = 1_024;

/// What the bytes of the reader are about: the sizes of pages, in their order.
pub const SIZES: u8 = 1;
/// Or the letters of a page, behind [`write_head`].
pub const TEXT: u8 = 2;
/// Or what the file says about itself, as [`crate::info`] writes it. It comes before the sizes.
pub const ABOUT: u8 = 3;
/// Or the links of a page, as [`crate::link`] writes them. They come before its letters.
pub const LINKS: u8 = 4;
/// Or a part of the PDF for a printer, behind [`write_head`] of page 0.
pub const PAPER: u8 = 5;
/// A note of the reader: why it shows nothing. See [`Trouble`].
pub const TROUBLE: u8 = 1;
/// A note of the reader: how many pages there are. Their sizes follow.
pub const COUNT: u8 = 2;

/// How the pages are looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// Dots for an inch.
    pub dots: u32,
    /// Quarter turns to the right.
    pub quarters: u8,
}

impl Look {
    /// As a number.
    #[must_use]
    pub fn number(self) -> u64 {
        u64::from(self.dots) << 2 | u64::from(self.quarters % 4)
    }

    /// From a number. Nothing when the dots cannot be.
    #[must_use]
    pub fn from_number(number: u64) -> Option<Self> {
        let dots = u32::try_from(number >> 2).ok()?;
        (DOTS.0..=DOTS.1).contains(&dots).then_some(Self {
            dots,
            quarters: (number & 3) as u8,
        })
    }
}

/// A corner needs 19 bits: a page has at most 480,000 points on a side.
const CORNER: u32 = 19;

/// The two numbers of a part, for [`WHERE`] and [`DRAW`]. Nothing for a part that no window has.
#[must_use]
pub fn write_part(part: Part) -> Option<[u64; 2]> {
    let sides = 1..=SIDE;
    let fits = part.page < PAGES
        && part.left < 1 << CORNER
        && part.top < 1 << CORNER
        && sides.contains(&part.width)
        && sides.contains(&part.height);
    fits.then(|| {
        [
            (part.page as u64) << (2 * CORNER) | u64::from(part.left) << CORNER | u64::from(part.top),
            u64::from(part.width) << 32 | u64::from(part.height),
        ]
    })
}

/// The part of two numbers. Nothing when no part has them.
#[must_use]
pub fn read_part([at, sides]: [u64; 2]) -> Option<Part> {
    let corner = |number: u64| (number & ((1 << CORNER) - 1)) as u32;
    let part = Part {
        page: usize::try_from(at >> (2 * CORNER)).ok()?,
        left: corner(at >> CORNER),
        top: corner(at),
        width: (sides >> 32) as u32,
        height: sides as u32,
    };
    (write_part(part)? == [at, sides]).then_some(part)
}

/// Bytes in front of the letters in a piece about [`TEXT`].
pub const HEAD: usize = 8;

/// What stands in front of letters: their page, and whether more of them follow.
#[must_use]
pub fn write_head(page: usize, more: bool) -> [u8; HEAD] {
    ((page as u64) << 1 | u64::from(more)).to_le_bytes()
}

/// The page, whether more letters follow, and the letters. Nothing when there can be no such page.
#[must_use]
pub fn read_head(bytes: &[u8]) -> Option<(usize, bool, &[u8])> {
    let (head, letters) = bytes.split_first_chunk::<HEAD>()?;
    let number = u64::from_le_bytes(*head);
    let page = usize::try_from(number >> 1).ok().filter(|&page| page < PAGES)?;
    Some((page, number & 1 == 1, letters))
}

/// Bytes that a size takes in a piece about [`SIZES`].
pub const EACH: usize = 8;

/// The sizes of pages as bytes.
#[must_use]
pub fn write_sizes(sizes: &[Size]) -> Vec<u8> {
    sizes
        .iter()
        .flat_map(|size| [size.width(), size.height()])
        .flat_map(u32::to_le_bytes)
        .collect()
}

/// Add the sizes in `bytes` to those before. False when there are more than `count`, or half of one.
#[must_use]
pub fn read_sizes(bytes: &[u8], count: usize, sizes: &mut Vec<Size>) -> bool {
    let pairs = bytes.chunks_exact(EACH);
    if !pairs.remainder().is_empty() || sizes.len() + pairs.len() > count.min(PAGES) {
        return false;
    }
    let side = |four: &[u8]| four.iter().rev().fold(0, |sum, &byte| sum << 8 | u32::from(byte));
    sizes.extend(pairs.map(|pair| Size::new(side(&pair[..4]), side(&pair[4..]))));
    true
}

/// Why a file is not shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// It is locked with a password.
    Locked,
    /// It is damaged, or it is no file of this kind.
    Broken,
    /// It has no page.
    Empty,
    /// It has more pages than Preview shows.
    Large,
}

impl Trouble {
    const ALL: [Self; 4] = [Self::Locked, Self::Broken, Self::Empty, Self::Large];

    /// As a number.
    #[must_use]
    pub fn number(self) -> u64 {
        self as u64
    }

    /// From a number. One that is not known means that something is broken.
    #[must_use]
    pub fn from_number(number: u64) -> Self {
        Self::ALL
            .into_iter()
            .find(|trouble| trouble.number() == number)
            .unwrap_or(Self::Broken)
    }
}

#[cfg(test)]
mod tests;
