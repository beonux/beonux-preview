// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// A page of lines: each letter is 100 wide and 200 high, and the lines are 300 apart.
fn page(lines: &str) -> Text {
    let mut letters = Vec::new();
    for (down, line) in lines.split_inclusive('\n').enumerate() {
        for (across, sign) in line.chars().enumerate() {
            let (left, top) = (across as u32 * 100, down as u32 * 300);
            let area = Area::new([left, top, left + 100, top + 200]);
            letters.push(Letter { sign, area });
        }
    }
    let mut text = Text::default();
    assert!(text.read(&write(&letters)));
    text
}

#[test]
fn the_letters_arrive_as_they_were_sent() {
    let text = page("Aß\n");
    assert_eq!(text.count(), 3);
    assert_eq!(text.copy(0..3), "Aß\n");
    assert_eq!(text.letters[1].area, Area::new([100, 0, 200, 200]));
}

#[test]
fn whatever_the_reader_says_becomes_a_letter_or_is_refused() {
    let mut text = Text::default();
    assert!(!text.read(&[0; EACH + 1]), "half a letter");
    assert!(text.read(&[0xff; EACH]));
    let odd = text.letters[0];
    assert_eq!(odd.sign, char::REPLACEMENT_CHARACTER);
    assert_eq!(odd.area, Area::new([LONGEST; 4]));
    assert!(text.read(&vec![0; EACH * (MOST - 1)]));
    assert!(!text.read(&[0; EACH]), "one more than there may be");
    assert_eq!(text.count(), MOST);
}

#[test]
fn words_are_found_whatever_their_case_and_across_lines() {
    let text = page("The quick\nbrown Fox.\n  ÉTÉ of\u{fb01}ce");
    for (words, places) in [
        ("fox", vec!["Fox"]),
        ("  Quick   BROWN ", vec!["quick\nbrown"]),
        ("fox. été", vec!["Fox.\n  ÉTÉ"]),
        ("office", vec!["of\u{fb01}ce"]),
        ("o", vec!["o", "o", "o"]),
        ("cat", vec![]),
        ("", vec![]),
        ("   ", vec![]),
    ] {
        let found: Vec<String> = text.find(words).into_iter().map(|range| text.copy(range)).collect();
        assert_eq!(found, places, "{words:?}");
    }
    assert!(page("").find("a").is_empty());
}

#[test]
fn places_do_not_overlap_and_soft_hyphens_are_not_seen() {
    assert_eq!(page("aaaaa").find("aa"), [0..2, 2..4]);
    assert_eq!(page("ex\u{ad}ample to").find("example"), vec![0..8]);
    assert_eq!(page("\u{fb00}\u{fb02}\u{fb03}\u{fb04}").find("ffflffiffl"), vec![0..4]);
}

#[test]
fn the_nearest_letter_is_the_one_under_the_finger() {
    let text = page("abc\ndef");
    for (at, sign) in [
        ([150, 100], "b"),
        ([9_999, 50], "\n"),
        ([0, 9_999], "d"),
        ([120, 260], "e"),
    ] {
        let near = text.near(at).unwrap();
        assert_eq!(text.copy(near..near + 1), sign, "{at:?}");
    }
    assert_eq!(
        text.near([u32::MAX; 2]).map(|near| text.copy(near..near + 1)),
        Some("f".into())
    );
    assert_eq!(page("").near([0, 0]), None);
}

#[test]
fn a_double_press_takes_the_word() {
    let text = page("One, two3 four");
    for (at, word) in [
        (0, "One"),
        (2, "One"),
        (3, ","),
        (6, "two3"),
        (13, "four"),
        (14, ""),
        (99, ""),
    ] {
        assert_eq!(text.copy(text.word(at)), word, "{at}");
    }
}

#[test]
fn marks_are_one_for_each_line() {
    let text = page("abcd\nefgh\nij");
    assert_eq!(
        text.marks(2..12),
        [
            Area::new([200, 0, 400, 200]),
            Area::new([0, 300, 400, 500]),
            Area::new([0, 600, 200, 800])
        ]
    );
    assert!(text.marks(4..5).is_empty(), "the end of a line is not marked");
    assert!(text.marks(50..60).is_empty());
    #[allow(clippy::reversed_empty_ranges)]
    let nothing = text.copy(5..2);
    assert_eq!(nothing, "");
}

#[test]
fn a_mark_turns_with_its_page() {
    let page = Size::new(20_000, 30_000);
    let area = Area::new([1_000, 2_000, 3_000, 2_500]);
    for (quarters, expected) in [
        (0, [1_000, 2_000, 3_000, 2_500]),
        (1, [27_500, 1_000, 28_000, 3_000]),
        (2, [17_000, 27_500, 19_000, 28_000]),
        (3, [2_000, 17_000, 2_500, 19_000]),
        (4, [1_000, 2_000, 3_000, 2_500]),
    ] {
        assert_eq!(area.turned(page, quarters), Area::new(expected), "{quarters}");
    }
    // 72 dots for an inch are one for each point.
    assert_eq!(area.shown(page, Look { dots: 72, quarters: 0 }), [10, 20, 30, 25]);
}

#[test]
fn a_press_finds_the_point_that_was_drawn_there() {
    let page = Size::new(20_000, 30_000);
    for quarters in 0..4 {
        for dots in [72, 144, 720] {
            let look = Look { dots, quarters };
            for at in [[0, 0], [20_000, 30_000], [5_000, 7_000]] {
                let [left, top, ..] = Area::new([at[0], at[1], at[0], at[1]]).shown(page, look);
                assert_eq!(under([left, top], page, look), at, "{quarters} {dots}");
            }
        }
    }
    // Far outside, and at no size at all, it is still a point near the page.
    let far = under([u32::MAX; 2], page, Look { dots: 0, quarters: 0 });
    assert_eq!(far, [LONGEST; 2]);
}
