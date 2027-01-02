// SPDX-License-Identifier: GPL-3.0-or-later
//! What it costs to lay out a book of 10,000 pages, to scroll in it, to find words on a page and
//! to read the head of a photo.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![allow(missing_docs)]

use std::hint::black_box;
use std::time::Instant;

use beonux_preview_core::photo;
use beonux_preview_core::sight::Sight;
use beonux_preview_core::text::{Area, Letter, Text, write};
use beonux_preview_core::view::{Column, Frame, Size};

/// Nanoseconds for one of so many times. More than the limit is a failure. The limits leave room for the slow and shared
/// computers of the CI.
fn is_fast(name: &str, limit: u128, times: u32, work: impl FnMut(u32)) {
    let start = Instant::now();
    (0..times).for_each(work);
    let cost = start.elapsed().as_nanos() / u128::from(times);
    println!("{name:<44} {cost:>8} ns   limit {limit}");
    assert!(cost < limit, "{name} is too slow");
}

fn book() {
    let pages = vec![Size::new(59_528, 84_189); 10_000];
    is_fast("lay out 10,000 pages", 2_000_000, 200, |_| {
        black_box(Column::new(black_box(&pages), 96, 13));
    });
    let column = Column::new(&pages, 96, 13);
    is_fast("find what is seen after a scroll", 10_000, 100_000, |at| {
        let frame = Frame {
            left: 0,
            top: u64::from(at) * 113,
            width: 1_280,
            height: 720,
        };
        black_box(column.seen(frame).filter_map(|page| column.part(page, frame)).count());
    });
    let mut sight = Sight::new(pages, 96, 13);
    sight.resize(1_280, 720);
    is_fast("one step larger in a book, and what to draw", 4_000_000, 200, |at| {
        sight.step(at % 2 == 0, 640, 360);
        black_box(sight.parts());
    });
}

/// A full page of a book: 5,000 letters.
fn words() {
    let line = "The quick brown fox jumps over the lazy dog and runs away again.\n";
    let area = Area::new([0, 0, 500, 1_000]);
    let signs = line.chars().cycle().take(5_000);
    let letters: Vec<Letter> = signs.map(|sign| Letter { sign, area }).collect();
    let mut text = Text::default();
    assert!(text.read(&write(&letters)));
    is_fast("find words in the 5,000 letters of a page", 5_000_000, 200, |_| {
        black_box(text.find(black_box("LAZY dog")));
    });
}

/// A photo with a small picture of itself and a profile of colours in front, as cameras write.
fn head_of_a_photo() {
    let mut photo = vec![255, 216];
    for mark in [225, 226, 219, 196] {
        photo.extend([255, mark, 200, 0]);
        photo.extend(vec![7; 200 * 256 - 2]);
    }
    photo.extend([255, 192, 0, 8, 8, 15, 160, 11, 184, 3]);
    assert!(photo::read(&photo).is_some_and(|head| head.width == 3_000));
    is_fast("read the head of a photo", 10_000, 100_000, |_| {
        black_box(photo::read(black_box(&photo)));
    });
}

fn main() {
    book();
    words();
    head_of_a_photo();
}
