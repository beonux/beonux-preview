// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Letters of 8.5 by 11 inches: 816 by 1,056 points at 100 %.
fn letters(count: usize) -> Sight {
    let mut sight = Sight::new(vec![Size::new(61_200, 79_200); count], 96, 13);
    sight.resize(1_000, 800);
    sight
}

#[test]
fn a_file_opens_with_its_whole_first_page() {
    let sight = letters(3);
    assert_eq!((sight.page(), sight.look().quarters), (0, 0));
    assert!(sight.column().top(Place { page: 1, down: 0 }) <= 800 + 13);
    assert_eq!(sight.percent(), 75, "800 of 1,056 points");
}

#[test]
fn a_small_picture_is_not_enlarged() {
    let mut sight = Sight::new(vec![Size::new(7_200, 7_200)], 96, 13);
    sight.resize(1_000, 800);
    assert_eq!((sight.percent(), sight.column().width()), (100, 96));
    sight.zoom(Zoom::Width, 0, 0);
    assert_eq!(sight.percent(), 1_042, "the person asked for it");
}

#[test]
fn the_place_under_a_finger_stays_there() {
    let mut sight = letters(20);
    sight.zoom(Zoom::Dots(300), 0, 0);
    sight.scroll(700, 20_000);
    let under = |sight: &Sight| {
        let frame = sight.frame();
        let across = f64::from(frame.left + 400) / f64::from(sight.column().width());
        (sight.column().place(frame.top + 300), across)
    };
    let (place, across) = under(&sight);
    for larger in [true, true, false, false, false] {
        sight.step(larger, 400, 300);
        let (now, beside) = under(&sight);
        assert_eq!(now.page, place.page);
        assert!(now.down.abs_diff(place.down) < 200, "{now:?} was {place:?}");
        assert!((beside - across).abs() < 0.002, "{beside} was {across}");
    }
}

#[test]
fn a_wider_window_keeps_the_line_at_its_upper_edge() {
    let mut sight = letters(20);
    sight.zoom(Zoom::Width, 0, 0);
    sight.scroll(0, 9_000);
    let before = sight.column().place(9_000);
    sight.resize(1_400, 700);
    let after = sight.column().place(sight.frame().top);
    assert_eq!(after.page, before.page);
    assert!(after.down.abs_diff(before.down) < 100);
}

#[test]
fn nobody_scrolls_past_the_last_page() {
    let mut sight = letters(3);
    sight.scroll(u32::MAX, u64::MAX);
    let frame = sight.frame();
    assert_eq!(frame.top + 800, sight.column().height());
    assert_eq!((frame.left, sight.page()), (0, 2));
    sight.open(99);
    assert_eq!(sight.page(), 2);
}

#[test]
fn four_turns_end_where_they_began() {
    let mut sight = letters(5);
    sight.open(3);
    for quarters in [1, 2, 3, 0] {
        sight.turn();
        assert_eq!((sight.look().quarters, sight.page()), (quarters, 3));
        let sides = (sight.column().width(), sight.column().height() / 5);
        assert_eq!(u64::from(sides.0) > sides.1, quarters % 2 == 1, "{sides:?}");
    }
}

#[test]
fn parts_cover_the_window_and_no_more() {
    let mut sight = letters(50);
    sight.scroll(0, 1_700);
    let parts = sight.parts();
    assert_eq!(parts.iter().map(|part| part.page).collect::<Vec<_>>(), [2, 3]);
    assert!(parts.iter().map(|part| part.height).sum::<u32>() + 13 >= 800);
    assert!(parts.iter().all(|part| part.width <= 1_000));
    assert_eq!(sight.look().dots, 72);
}

#[test]
fn a_reader_is_never_asked_for_more_than_it_takes() {
    let mut sight = Sight::new(vec![Size::new(1, 1); 1_000], 96, 0);
    sight.resize(1_000, 800);
    assert_eq!(sight.parts().len(), PARTS);
}

#[test]
fn a_file_without_pages_and_a_window_without_room_do_no_harm() {
    let mut sight = Sight::new(Vec::new(), 0, 13);
    sight.resize(0, 0);
    sight.step(true, 5, 5);
    sight.turn();
    sight.open(4);
    assert_eq!((sight.page(), sight.parts().len()), (0, 0));
    assert_eq!((sight.frame().width, sight.frame().height), (1, 1));
}

#[test]
fn a_small_page_stands_in_the_middle_and_a_large_one_begins_at_the_edge() {
    let mut sight = letters(1);
    // 612 by 792 points at 75 %, in 1,000 by 800.
    assert_eq!(sight.corner(), [(1_000 - i64::from(sight.column().width())) / 2, 4]);
    sight.zoom(Zoom::Dots(300), 0, 0);
    sight.scroll(70, 500);
    assert_eq!(sight.corner(), [-70, -500]);
}

#[test]
fn a_point_of_the_window_is_found_on_its_page_and_back() {
    let mut sight = letters(3);
    for turns in 0..4 {
        for (page, left, top) in [(0, 5_000, 9_000), (2, 30_000, 40_000)] {
            let area = Area::new([left, top, left + 900, top + 900]);
            sight.reveal(page, area);
            let [x, y] = sight.corner();
            let [a, b, c, d] = sight.lies(page, area).unwrap().map(|side| i64::try_from(side).unwrap());
            let middle = [(a + c) / 2 + x, (b + d) / 2 + y].map(|side| u32::try_from(side).unwrap());
            let (found, [across, down]) = sight.under(middle).unwrap();
            assert_eq!(found, page, "{turns} turns");
            assert!(
                across.abs_diff(left + 450) < 200 && down.abs_diff(top + 450) < 200,
                "{across} {down}"
            );
        }
        sight.turn();
    }
    // Beside every page, the nearest point of one counts.
    assert_eq!(sight.under([0, 0]).unwrap().1[0], 0);
    assert_eq!(sight.lies(3, Area::new([0; 4])), None);
}

#[test]
fn a_place_is_brought_to_the_golden_section_and_then_stays() {
    let mut sight = letters(20);
    sight.zoom(Zoom::Dots(300), 0, 0);
    let area = Area::new([30_000, 40_000, 31_000, 41_000]);
    sight.reveal(7, area);
    let [_, top, ..] = sight.lies(7, area).unwrap();
    assert_eq!(top - sight.frame().top, 800 * 382 / 1_000);
    let before = sight.frame();
    sight.reveal(7, area);
    assert_eq!(sight.frame(), before);
    sight.reveal(20, area);
    assert_eq!(sight.frame(), before, "there is no such page");
}

#[test]
fn beside_a_page_there_is_nothing_to_press() {
    let mut sight = letters(2);
    sight.zoom(Zoom::Page, 0, 0);
    let page = sight.lies(0, Area::new([0, 0, 61_200, 79_200])).unwrap();
    let corner = sight.corner().map(|side| side as u32);
    let [left, top] = [page[0] as u32 + corner[0], page[1] as u32 + corner[1]];
    let [right, below] = [page[2] as u32 + corner[0], page[3] as u32 + corner[1]];
    assert_eq!(sight.on([left, top]), Some((0, [0, 0])));
    assert!(sight.on([right - 1, below - 1]).is_some());
    for beside in [[left - 1, top], [right, top], [left, below]] {
        assert_eq!(sight.on(beside), None, "{beside:?}");
        assert!(sight.under(beside).is_some());
    }
}

#[test]
fn without_a_page_nothing_lies_anywhere() {
    let empty = letters(0);
    assert_eq!((empty.under([5, 5]), empty.on([5, 5])), (None, None));
    assert_eq!(letters(1).lies(1, Area::new([0, 0, 9, 9])), None);
}
