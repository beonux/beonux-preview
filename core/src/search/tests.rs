// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::text::{Letter, write};

/// A page with one letter beside the other.
fn page(words: &str) -> Text {
    let letters: Vec<Letter> = words
        .chars()
        .zip(0..)
        .map(|(sign, at)| Letter {
            sign,
            area: Area::new([at * 100, 0, at * 100 + 90, 100]),
        })
        .collect();
    let mut text = Text::default();
    assert!(text.read(&write(&letters)));
    text
}

/// Read every page that is wanted, and say in which order.
fn all(search: &mut Search, pages: &[&str]) -> Vec<usize> {
    let mut order = Vec::new();
    while let Some(next) = search.wanted() {
        order.push(next);
        search.take(&page(pages[next]));
    }
    order
}

#[test]
fn a_search_goes_once_around_from_the_page_that_is_seen() {
    let pages = ["one two", "two", "none", "Two two"];
    let mut search = Search::new("two", 2, 4);
    assert_eq!((search.hit(), search.found()), (None, Found::Searching));
    assert_eq!(all(&mut search, &pages), [2, 3, 0, 1]);
    assert_eq!(search.found(), Found::Place(3, 4), "the first one from page 2 on");
    assert_eq!(search.hit().unwrap().page, 3);
    let mut way = Vec::new();
    for _ in 0..4 {
        search.step(true);
        way.push(search.found());
    }
    assert_eq!(
        way,
        [4, 1, 2, 3].map(|at| Found::Place(at, 4)),
        "after the last comes the first"
    );
    search.step(false);
    assert_eq!(search.hit().unwrap().page, 1);
    search.take(&page("two"));
    assert_eq!(
        search.found(),
        Found::Place(2, 4),
        "a page that nobody wanted changes nothing"
    );
}

#[test]
fn a_place_that_was_chosen_stays_while_the_search_goes_on() {
    let mut search = Search::new("a", 1, 3);
    search.take(&page("a a a"));
    search.step(true);
    search.take(&page("a"));
    assert_eq!(search.found(), Found::Place(2, 4));
    search.take(&page("a a"));
    assert_eq!(search.found(), Found::Place(4, 6));
    assert_eq!(search.hit().unwrap().page, 1);
}

#[test]
fn a_place_only_before_the_start_is_found_too() {
    let mut search = Search::new("a", 2, 3);
    all(&mut search, &["a", "a", "none"]);
    assert_eq!((search.found(), search.hit().unwrap().page), (Found::Place(1, 2), 0));
}

#[test]
fn words_that_are_nowhere_or_nothing_end_the_search() {
    for words in ["zebra", "", "  "] {
        let mut search = Search::new(words, 0, 2);
        assert_eq!(all(&mut search, &["one", "two"]).len(), 2);
        search.step(true);
        search.step(false);
        assert_eq!(search.found(), Found::Nothing);
    }
    assert_eq!(Search::new("a", 0, 0).wanted(), None);
}

#[test]
fn a_page_marks_its_own_places() {
    let mut search = Search::new("two", 0, 3);
    all(&mut search, &["two", "two two", "two"]);
    search.step(true);
    let marks: Vec<(u32, bool)> = search.marks(1).map(|(mark, shown)| (mark.left, shown)).collect();
    assert_eq!(marks, [(0, true), (400, false)]);
    assert_eq!(search.marks(3).count(), 0);
}

#[test]
fn a_search_ends_with_the_most_places() {
    let mut search = Search::new("a", 0, 3);
    let many = "a".repeat(MOST - 1);
    all(&mut search, &[&many, "a a a", "a"]);
    assert_eq!((search.found(), search.wanted()), (Found::Many(1, MOST), None));
}
