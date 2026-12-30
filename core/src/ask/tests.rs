// SPDX-License-Identifier: GPL-3.0-or-later
//! Every number there and back, and those that cannot be.

use super::*;

const PART: Part = Part {
    page: 99_999,
    left: 480_000,
    top: 7,
    width: 1_280,
    height: 720,
};

#[test]
fn a_look_comes_back() {
    for dots in DOTS.0..=DOTS.1 {
        for quarters in 0..4 {
            let look = Look { dots, quarters };
            assert_eq!(Look::from_number(look.number()), Some(look));
        }
    }
    let full = Look { dots: 96, quarters: 5 };
    assert_eq!(Look::from_number(full.number()), Some(Look { dots: 96, quarters: 1 }));
    for wrong in [0, 9 << 2, 2_401 << 2, u64::MAX] {
        assert_eq!(Look::from_number(wrong), None);
    }
}

#[test]
fn a_part_comes_back() {
    let largest = Part {
        left: (1 << CORNER) - 1,
        top: (1 << CORNER) - 1,
        width: SIDE,
        height: SIDE,
        ..PART
    };
    for part in [
        PART,
        largest,
        Part {
            page: 0,
            left: 0,
            top: 0,
            width: 1,
            height: 1,
        },
    ] {
        assert_eq!(read_part(write_part(part).unwrap()), Some(part));
    }
}

#[test]
fn a_part_that_no_window_has_is_not_sent() {
    let wrong = |change: fn(&mut Part)| {
        let mut part = PART;
        change(&mut part);
        assert_eq!(write_part(part), None, "{part:?}");
    };
    wrong(|part| part.page = PAGES);
    wrong(|part| part.left = 1 << CORNER);
    wrong(|part| part.top = 1 << CORNER);
    wrong(|part| part.width = 0);
    wrong(|part| part.height = 0);
    wrong(|part| part.width = SIDE + 1);
    wrong(|part| part.height = SIDE + 1);
    assert_eq!(read_part([u64::MAX, 1 << 32 | 1]), None);
    assert_eq!(read_part([0, 0]), None);
    assert_eq!(read_part([0, u64::MAX]), None);
}

#[test]
fn sizes_come_back_in_pieces() {
    let pages: Vec<Size> = (1..=300).map(|side| Size::new(side, 2 * side * side)).collect();
    let bytes = write_sizes(&pages);
    let mut heard = Vec::new();
    for piece in bytes.chunks(100 * EACH) {
        assert!(read_sizes(piece, 300, &mut heard));
    }
    assert_eq!(heard, pages);
    // One more than was said, and half of one.
    assert!(!read_sizes(&bytes[..EACH], 300, &mut heard));
    assert!(!read_sizes(&bytes[..EACH - 1], 301, &mut heard));
    assert_eq!(heard.len(), 300);
    // Whatever is said, there are never more than Preview shows, and none is without a side.
    let mut many = vec![Size::new(1, 1); PAGES];
    assert!(!read_sizes(&bytes[..EACH], usize::MAX, &mut many));
    let mut strange = Vec::new();
    assert!(read_sizes(&[0, 0, 0, 0, 255, 255, 255, 255], 1, &mut strange));
    assert_eq!(strange, [Size::new(1, crate::view::LONGEST)]);
}

#[test]
fn every_trouble_has_its_number() {
    for trouble in Trouble::ALL {
        assert_eq!(Trouble::from_number(trouble.number()), trouble);
    }
    assert_eq!(Trouble::from_number(u64::MAX), Trouble::Broken);
}

#[test]
fn letters_say_their_page_and_whether_more_follow() {
    for (page, more) in [(0, false), (0, true), (PAGES - 1, true)] {
        let bytes = [&write_head(page, more)[..], b"abc"].concat();
        assert_eq!(read_head(&bytes), Some((page, more, &b"abc"[..])));
    }
    assert_eq!(read_head(&write_head(PAGES, false)), None);
    assert_eq!(read_head(&[0xff; HEAD]), None);
    assert_eq!(read_head(&[0; HEAD - 1]), None);
}
