// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages at known sizes, and at many others by a sum of their own.

use super::*;

/// A4 and a page on its side.
const A4: Size = Size {
    width: 59_528,
    height: 84_189,
};
const WIDE: Size = Size {
    width: 84_189,
    height: 59_528,
};

fn frame(top: u64, height: u32) -> Frame {
    Frame {
        left: 0,
        top,
        width: 10_000,
        height,
    }
}

#[test]
fn a_page_has_the_size_of_paper() {
    let column = Column::new(&[A4], PLAIN, 13);
    assert_eq!((column.width(), column.height()), (794, 1_123)); // 210 by 297 mm at 96 dots
    assert_eq!(A4.turned(1), WIDE);
    assert_eq!(A4.turned(2), A4);
    assert_eq!(A4.turned(3), WIDE);
}

#[test]
fn a_size_that_cannot_be_is_brought_back() {
    assert_eq!(
        Size::new(0, u32::MAX),
        Size {
            width: 1,
            height: LONGEST
        }
    );
    let least = Column::new(&[Size::new(0, 0)], 0, 0);
    assert_eq!((least.width(), least.height()), (1, 1));
    let most = Column::new(&[Size::new(u32::MAX, u32::MAX)], u32::MAX, 0);
    assert_eq!((most.width(), most.height()), (480_000, 480_000));
}

#[test]
fn pages_fit_the_window() {
    for (width, height) in [(300, 200), (1_280, 720), (3_840, 2_160)] {
        let dots = fit_width(A4, width);
        assert!(Column::new(&[A4], dots, 0).width() <= width);
        assert!(Column::new(&[A4], dots + 1, 0).width() > width);
        let whole = Column::new(&[A4], fit_page(A4, width, height), 0);
        assert!(whole.width() <= width && whole.height() <= height.into());
    }
    assert_eq!(fit_width(A4, 0), DOTS.0);
    assert_eq!(fit_width(Size::new(1, 1), u32::MAX), DOTS.1);
}

#[test]
fn two_steps_are_the_golden_ratio_and_none_jumps_over_the_plain_size() {
    assert_eq!(step(step(1_000, true, PLAIN), true, PLAIN), 1_618);
    assert_eq!(step(90, true, PLAIN), PLAIN);
    assert_eq!(step(100, false, PLAIN), PLAIN);
    assert_eq!(step(PLAIN, true, PLAIN), 123);
    assert_eq!(step(PLAIN, false, PLAIN), 75);
    // From anywhere both ends are reached, and there it stays.
    for (larger, end) in [(true, DOTS.1), (false, DOTS.0)] {
        for from in [0, 10, 11, 96, 500, 2_399, u32::MAX] {
            let mut dots = from;
            for _ in 0..40 {
                dots = step(dots, larger, 192);
            }
            assert_eq!(dots, end);
        }
    }
}

#[test]
fn the_frame_shows_the_pages_that_it_touches() {
    let column = Column::new(&[A4, WIDE, A4], PLAIN, 10);
    // 0 to 1123, 1133 to 1927, 1937 to 3060
    assert_eq!((column.width(), column.height()), (1_123, 3_060));
    assert_eq!(column.seen(frame(0, 1_123)), 0..1);
    assert_eq!(column.seen(frame(1_122, 12)), 0..2);
    assert_eq!(column.seen(frame(1_123, 10)), 1..1); // only the gap
    assert_eq!(column.seen(frame(1_126, 1)), 1..1);
    assert_eq!(column.seen(frame(0, 9_999)), 0..3);
    assert_eq!(column.seen(frame(3_060, 100)), 3..3);
    assert_eq!(column.seen(frame(u64::MAX, u32::MAX)), 3..3);
    assert_eq!(column.seen(frame(5, 0)), 0..1); // a frame without height: one page at most, and no part of it
    assert_eq!(column.part(0, frame(5, 0)), None);
}

#[test]
fn a_part_is_what_both_have() {
    let column = Column::new(&[A4, WIDE], PLAIN, 10);
    let look = Frame {
        left: 200,
        top: 1_000,
        width: 640,
        height: 480,
    };
    let part = |page, left, top, width, height| {
        Some(Part {
            page,
            left,
            top,
            width,
            height,
        })
    };
    // The narrow page stands 164 points from the side.
    assert_eq!(column.part(0, look), part(0, 36, 1_000, 640, 123));
    assert_eq!(column.part(1, look), part(1, 200, 0, 640, 347));
    assert_eq!(column.part(2, look), None);
    let beside = Frame { left: 5_000, ..look };
    assert_eq!(column.part(0, beside), None);
}

#[test]
fn a_place_stays_when_the_pages_grow() {
    let pages = [A4, WIDE, A4];
    let (small, large) = (Column::new(&pages, 60, 13), Column::new(&pages, 600, 13));
    for top in (0..small.height()).step_by(7) {
        let place = small.place(top);
        let there = large.top(place);
        assert_eq!(large.place(there).page, place.page);
        assert!(small.top(place) <= top && top - small.top(place) <= 14, "{top}");
    }
    assert_eq!(small.top(Place { page: 3, down: 0 }), small.height());
    assert_eq!(
        small.top(Place {
            page: 0,
            down: u32::MAX
        }),
        702
    );
}

#[test]
fn no_pages_are_no_trouble() {
    let none = Column::new(&[], PLAIN, 13);
    assert_eq!((none.width(), none.height()), (0, 0));
    assert_eq!(none.seen(frame(0, 100)), 0..0);
    assert_eq!(none.part(0, frame(0, 100)), None);
    assert_eq!(none.place(50), Place::default());
    assert_eq!(none.top(Place::default()), 0);
}

/// Many frames over many columns: what is seen is found by looking at each page.
#[test]
fn the_quick_search_finds_what_a_slow_one_finds() {
    let mut chance = 7_u32;
    let mut next = |most: u32| {
        chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (chance >> 8) % most
    };
    for _ in 0..500 {
        let pages: Vec<Size> = (0..next(9)).map(|_| Size::new(next(90_000), next(90_000))).collect();
        let column = Column::new(&pages, next(200), next(20) as u16);
        let look = Frame {
            left: next(1_500),
            top: next(4_000).into(),
            width: next(900),
            height: 1 + next(900),
        };
        let end = look.top + u64::from(look.height);
        let slow: Vec<usize> = (0..pages.len())
            .filter(|&page| {
                let sheet = column.sheets[page];
                sheet.top < end && look.top < sheet.top + u64::from(sheet.height)
            })
            .collect();
        assert_eq!(column.seen(look).collect::<Vec<_>>(), slow);
        for page in 0..pages.len() {
            let Some(part) = column.part(page, look) else {
                continue;
            };
            assert!(slow.contains(&page));
            assert!((1..=look.width).contains(&part.width) && (1..=look.height).contains(&part.height));
            assert!(part.left + part.width <= column.sheets[page].width);
            assert!(part.top + part.height <= column.sheets[page].height);
        }
    }
}

#[test]
fn a_sheet_lies_in_the_middle_below_the_one_before() {
    let column = Column::new(&[A4, WIDE], PLAIN, 13);
    assert_eq!(column.sheet(0), Some(((1_123 - 794) / 2, 0, 794, 1_123)));
    assert_eq!(column.sheet(1), Some((0, 1_123 + 13, 1_123, 794)));
    assert_eq!(column.sheet(2), None);
}
