// SPDX-License-Identifier: GPL-3.0-or-later
//! The letters of a page and where each one stands.

use super::*;

/// Search and copying build on the place of each letter.
pub fn places() {
    let file = drawn(&[(400, 100); 2], |_, _| {
        "BT /F 20 Tf 20 70 Td (Beonux) Tj 0 -40 Td (Preview) Tj ET".to_owned()
    });
    let mut opened = open(&file);
    opened.sizes().unwrap();
    opened.ask(PLAIN, &[]);
    let text = opened.text(1);
    assert_eq!(text.copy(0..99), "Beonux\nPreview");
    // The first line stands 70 from the lower end, 30 from the top.
    let marks = text.marks(text.find("beonux preview").remove(0));
    let [first, second] = marks[..] else {
        panic!("{marks:?}")
    };
    for (mark, line) in [(first, 3_000), (second, 7_000)] {
        assert_eq!(mark.left, 2_000);
        assert!((mark.top..=mark.bottom).contains(&(line - 500)), "{mark:?}");
        assert!((1_000..3_000).contains(&(mark.bottom - mark.top)), "{mark:?}");
        assert!((7_000..11_000).contains(&mark.right), "{mark:?}");
    }
    // A page that is only drawn has none.
    let mut drawing = open(&pdf(&[(100, 100)]));
    drawing.sizes().unwrap();
    drawing.ask(PLAIN, &[]);
    assert_eq!(drawing.text(0).count(), 0);
}

/// The marks lie over the ink also when the file itself turns the page.
pub fn turned() {
    let file = drawn(&[(400, 100)], |_, _| "BT /F 40 Tf 20 30 Td (IIIIII) Tj ET".to_owned());
    let file = String::from_utf8(file)
        .unwrap()
        .replace("/MediaBox", "/Rotate 90/MediaBox");
    let mut opened = open(file.as_bytes());
    let size = opened.sizes().unwrap()[0];
    assert_eq!(size, Size::new(10_000, 40_000));
    opened.ask(PLAIN, &[]);
    let marks: Vec<_> = opened.text(0).marks(0..6);
    opened.ask(PLAIN, &[part(0, 0, 0, 100, 400)]);
    let (_, held) = opened.picture();
    let bytes = content(&held);
    let (mut ink, mut under) = (0, 0);
    for (number, _) in bytes
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, point)| point[0] < 64)
    {
        let (across, down) = ((number % 100) as u32 * 100, (number / 100) as u32 * 100);
        ink += 1;
        under += usize::from(
            marks
                .iter()
                .any(|mark| (mark.left..=mark.right).contains(&across) && (mark.top..=mark.bottom).contains(&down)),
        );
    }
    assert!(ink > 100 && under == ink, "{under} of {ink}: {marks:?}");
}

/// A page with more letters than one place holds, and one that is not there.
pub fn many() {
    let file = drawn(&[(5_000, 5_000)], |_, _| {
        let line = "0 -9 Td (The quick brown fox jumps over the lazy dog and runs away again) Tj ";
        format!("BT /F 8 Tf 20 4900 Td {} ET", line.repeat(540))
    });
    let mut opened = open(&file);
    opened.sizes().unwrap();
    opened.ask(PLAIN, &[]);
    let text = opened.text(0);
    assert!(
        text.count() > PLACE / text::EACH,
        "{} letters are too few",
        text.count()
    );
    assert_eq!(text.find("runs away").len(), 540);
    // A page that is not there has no letters, and pages may be asked for in any order.
    assert_eq!(opened.text(7).count(), 0);
    assert!(opened.text(0).count() > 0);
    // Someone scrolls away: the rest of the old answer does not come.
    opened.window.remote().note(LETTERS, 0).unwrap();
    opened.ask(PLAIN, &[]);
    assert_eq!(opened.text(7).count(), 0);
}
