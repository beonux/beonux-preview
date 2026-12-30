// SPDX-License-Identifier: GPL-3.0-or-later
//! What it costs to lay out a book of 10,000 pages, to scroll in it, to find words on a page and
//! to read the head of a photo.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![allow(missing_docs)]

use std::cell::RefCell;
use std::hint::black_box;
use std::time::Instant;

use beonux_preview_core::photo;
use beonux_preview_core::sight::Sight;
use beonux_preview_core::text::{Area, Letter, Text, write};
use beonux_preview_core::view::{Column, Frame, Size};

fn main() {
    let pages = vec![Size::new(59_528, 84_189); 10_000];
    let column = Column::new(&pages, 96, 13);
    let look = |top| {
        let frame = Frame {
            left: 0,
            top,
            width: 1_280,
            height: 720,
        };
        column.seen(frame).filter_map(|page| column.part(page, frame)).count()
    };
    let time = |times: u32, work: &dyn Fn(u32)| {
        let start = Instant::now();
        (0..times).for_each(work);
        start.elapsed().as_nanos() / u128::from(times)
    };
    let sight = RefCell::new(Sight::new(pages.clone(), 96, 13));
    sight.borrow_mut().resize(1_280, 720);
    // A full page of a book: 5,000 letters.
    let line = "The quick brown fox jumps over the lazy dog and runs away again.\n";
    let area = Area::new([0, 0, 500, 1_000]);
    let letters: Vec<Letter> = line
        .chars()
        .cycle()
        .take(5_000)
        .map(|sign| Letter { sign, area })
        .collect();
    let bytes = write(&letters);
    let mut text = Text::default();
    assert!(text.read(&bytes));
    // A photo with a small picture of itself and a profile of colours in front, as cameras write.
    let mut photo = vec![255, 216];
    for mark in [225, 226, 219, 196] {
        photo.extend([255, mark, 200, 0]);
        photo.extend(vec![7; 200 * 256 - 2]);
    }
    photo.extend([255, 192, 0, 8, 8, 15, 160, 11, 184, 3]);
    assert!(photo::read(&photo).is_some_and(|head| head.width == 3_000));
    // The limits leave room for the slow and shared computers of the CI.
    for (name, cost, limit) in [
        (
            "lay out 10,000 pages",
            time(200, &|_| {
                black_box(Column::new(black_box(&pages), 96, 13));
            }),
            2_000_000,
        ),
        (
            "find what is seen after a scroll",
            time(100_000, &|at| {
                black_box(look(u64::from(at) * 113));
            }),
            10_000,
        ),
        (
            "one step larger in a book, and what to draw",
            time(200, &|at| {
                sight.borrow_mut().step(at % 2 == 0, 640, 360);
                black_box(sight.borrow().parts());
            }),
            4_000_000,
        ),
        (
            "find words in the 5,000 letters of a page",
            time(200, &|_| {
                black_box(text.find(black_box("LAZY dog")));
            }),
            5_000_000,
        ),
        (
            "read the head of a photo",
            time(100_000, &|_| {
                black_box(photo::read(black_box(&photo)));
            }),
            10_000,
        ),
    ] {
        println!("{name:<40} {cost:>8} ns   limit {limit}");
        assert!(cost < limit, "{name} is too slow");
    }
}
