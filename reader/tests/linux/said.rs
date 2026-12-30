// SPDX-License-Identifier: GPL-3.0-or-later
//! What a file says about itself, where its links lead, and what a printer gets.

use beonux_preview_core::ask::{PAPER, PRINT};
use beonux_preview_core::link::To;
use beonux_preview_core::text::Area;

use super::*;

/// A page of 200 by 300 with these links, which stand in a file of three pages.
fn linked(rotate: u32, links: &str) -> Vec<u8> {
    let page = |more: &str| format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 300]{more}>>");
    file_of(
        &[
            "<</Type/Catalog/Pages 2 0 R/Dests<</Chapter[5 0 R/Fit]>>>>".to_owned(),
            "<</Type/Pages/Kids[3 0 R 4 0 R 5 0 R]/Count 3>>".to_owned(),
            page(&format!("/Rotate {rotate}/Annots[{links}]")),
            page(""),
            page(""),
            "<</Title(The long way)/Author(Ada)/Creator(Pen)/CreationDate(D:20261229140500+01'00')>>".to_owned(),
        ],
        "/Info 6 0 R",
    )
}

fn link(place: &str, action: &str) -> String {
    format!("<</Type/Annot/Subtype/Link/Rect[{place}]{action}>>")
}

fn of(facts: &[(Fact, String)]) -> Vec<(Fact, &str)> {
    facts.iter().map(|(fact, text)| (*fact, text.as_str())).collect()
}

pub fn by_a_pdf() {
    let mut opened = open(&linked(0, ""));
    opened.sizes().unwrap();
    assert_eq!(
        of(&opened.facts),
        [
            (Fact::Kind, "PDF"),
            (Fact::Title, "The long way"),
            (Fact::Author, "Ada"),
            (Fact::Program, "Pen"),
            (Fact::Written, "2026-12-29 14:05"),
        ]
    );
    let mut silent = open(&pdf(&[(9, 9)]));
    silent.sizes().unwrap();
    assert_eq!(of(&silent.facts), [(Fact::Kind, "PDF")]);
}

pub fn by_a_photo() {
    let files = [
        (&include_bytes!("../files/place.jpg")[..], "JPEG"),
        (include_bytes!("../files/place.avif"), "AVIF"),
    ];
    for (file, kind) in files {
        let mut opened = open(file);
        opened.sizes().unwrap();
        assert_eq!(
            of(&opened.facts),
            [
                (Fact::Kind, kind),
                (Fact::Points, "16 × 8"),
                (Fact::Camera, "Beonux Test camera"),
                (Fact::Taken, "2026-12-29 14:05"),
                (Fact::Place, "48.85820° N, 2.29450° W"),
            ]
        );
    }
}

pub fn links() {
    let web = link("10 20 60 40", "/A<</S/URI/URI(https://beonux.com/)>>");
    let all = [
        web.clone(),
        link("10 50 60 70", "/Dest[4 0 R/Fit]"),
        link("10 80 60 90", "/Dest/Chapter"),
        // None of these opens.
        link("0 0 9 9", "/A<</S/URI/URI(file:///etc/passwd)>>"),
        link("0 0 9 9", "/A<</S/URI/URI(https://caf\\351.example)>>"),
        link("0 0 9 9", "/A<</S/Launch/F(/usr/bin/true)>>"),
        link("0 0 9 9", "/Dest/Nowhere"),
        link("0 0 9 9", ""),
    ];
    let mut opened = open(&linked(0, &all.concat()));
    opened.sizes().unwrap();
    opened.ask(PLAIN, &[]);
    opened.text(0);
    let address = To::Address("https://beonux.com/".to_owned());
    let to: Vec<&To> = opened.links.iter().map(|link| &link.to).collect();
    assert_eq!(to, [&address, &To::Page(1), &To::Page(2)]);
    assert_eq!(opened.links[0].area, Area::new([1_000, 26_000, 6_000, 28_000]));
    opened.text(1);
    assert_eq!(opened.links, []);
    // The file turns this page to the right: what was at the left lower end is at the left upper one.
    let mut turned = open(&linked(90, &web));
    assert_eq!(turned.sizes().unwrap()[0], Size::new(30_000, 20_000));
    turned.ask(PLAIN, &[]);
    turned.text(0);
    assert_eq!(turned.links[0].area, Area::new([2_000, 1_000, 4_000, 6_000]));
}

pub fn too_many_links() {
    let long = format!("/A<</S/URI/URI(https://beonux.com/{})>>", "a".repeat(1_900));
    let mut opened = open(&linked(0, &link("0 0 9 9", &long).repeat(PLACE / 1_900 + 1)));
    opened.sizes().unwrap();
    opened.ask(PLAIN, &[]);
    opened.text(0);
    assert_eq!(opened.links, []);
}

/// The whole PDF for the printer, and the pages that were told on the way.
fn paper(opened: &mut Opened) -> (Vec<u8>, Vec<usize>) {
    opened.ask(PLAIN, &[]);
    opened.window.remote().note(PRINT, 0).unwrap();
    let (mut file, mut pages) = (Vec::new(), Vec::new());
    loop {
        let (about, bytes) = opened.bytes();
        assert_eq!(about, PAPER);
        let (page, more, some) = read_head(&bytes).unwrap();
        if !more {
            assert_eq!((page, some.len()), (opened.count - 1, 0));
            return (file, pages);
        }
        file.extend_from_slice(some);
        pages.push(page);
    }
}

pub fn printed() {
    let secret = link("0 0 9 9", "/A<</S/JavaScript/JS(app.alert(1))>>");
    let mut opened = open(&linked(0, &secret));
    opened.sizes().unwrap();
    let (file, _) = paper(&mut opened);
    assert!(file.starts_with(b"%PDF-"));
    assert!(!file.windows(10).any(|some| some == b"JavaScript"));
    let sizes = open(&file).sizes().unwrap();
    assert_eq!(sizes, vec![Size::new(20_000, 30_000); 3]);
    // One with a password prints like any other, and a picture too.
    let mut locked = open_with(LOCKED[0], "sésame");
    locked.sizes().unwrap();
    let mut open_now = open(&paper(&mut locked).0);
    open_now.sizes().unwrap();
    open_now.ask(PLAIN, &[]);
    assert_eq!(open_now.text(0).copy(0..99), "Locked page");
    let mut photo = open(include_bytes!("../files/place.jpg"));
    let size = photo.sizes().unwrap();
    assert_eq!(open(&paper(&mut photo).0).sizes().unwrap(), size);
    // Somebody ends it: nothing more of it comes, and the next question has its answer.
    let mut long = open(&drawn(&[(400, 400); 300], |_, _| {
        format!("BT /F 8 Tf 9 9 Td {} ET", "(word) Tj ".repeat(300))
    }));
    long.sizes().unwrap();
    long.ask(PLAIN, &[]);
    long.window.remote().note(PRINT, 0).unwrap();
    assert_eq!(long.bytes().0, PAPER);
    long.ask(PLAIN, &[]);
    assert_eq!(long.text(9).copy(0..4), "word");
}
