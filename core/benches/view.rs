// SPDX-License-Identifier: GPL-3.0-or-later
//! What it costs to lay out a book of 10,000 pages and to scroll in it.
#![allow(missing_docs)]

use std::hint::black_box;
use std::time::Instant;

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
    ] {
        println!("{name:<40} {cost:>8} ns   limit {limit}");
        assert!(cost < limit, "{name} is too slow");
    }
}
