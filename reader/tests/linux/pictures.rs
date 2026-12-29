// SPDX-License-Identifier: GPL-3.0-or-later
//! Pictures in the locked reader. The files are 40 points wide and 30 high: red and green
//! above, blue and yellow below.

use super::*;

const GREEN: [u8; 3] = [0, 255, 0];
const YELLOW: [u8; 3] = [255, 255, 0];
const WHITE: [u8; 3] = [255, 255, 255];
/// One point of the picture is one point of the screen.
const WHOLE: Look = Look { dots: 96, quarters: 0 };

const PNG: &[u8] = include_bytes!("../files/photo.png");
const JPEG: &[u8] = include_bytes!("../files/photo.jpg");
const TIFF: &[u8] = include_bytes!("../files/photo.tiff");
/// libheif reads it in the way in which it reads a photo of a phone, with another decoder.
const AVIF: &[u8] = include_bytes!("../files/photo.avif");

/// The colours of the four quarters: above from the left, then below.
fn quarters(opened: &mut Opened, look: Look, (width, height): (u32, u32)) -> [[u8; 3]; 4] {
    opened.ask(look, &[part(0, 0, 0, width, height)]);
    let (page, held) = opened.picture();
    assert_eq!(page, 0);
    let (left, top) = (width as usize / 4, height as usize / 4);
    [(1, 1), (3, 1), (1, 3), (3, 3)].map(|(across, down)| colour(&held, across * left, down * top))
}

/// A JPEG does not keep a colour to the last bit.
fn near(found: [[u8; 3]; 4], wanted: [[u8; 3]; 4]) -> bool {
    let (found, wanted) = (found.as_flattened(), wanted.as_flattened());
    found.iter().zip(wanted).all(|(one, other)| one.abs_diff(*other) < 6)
}

pub fn every_kind() {
    for file in [PNG, JPEG, TIFF, AVIF] {
        let mut opened = open(file);
        assert_eq!(opened.sizes().unwrap(), [Size::new(3_000, 2_250)]);
        let found = quarters(&mut opened, WHOLE, (40, 30));
        assert!(near(found, [RED, GREEN, BLUE, YELLOW]), "{found:?}");
        assert_eq!(opened.text(0).count(), 0, "a picture has no letters");
        // A page that is not there is white paper.
        opened.ask(WHOLE, &[part(1, 0, 0, 40, 30)]);
        let (page, held) = opened.picture();
        assert_eq!((page, colour(&held, 5, 5)), (1, WHITE));
    }
}

/// The edge stays sharp up to the paper, and a part shows what the whole would.
pub fn enlarged() {
    let mut opened = open(PNG);
    opened.sizes().unwrap();
    let look = Look { dots: 960, ..WHOLE };
    opened.ask(look, &[part(0, 0, 0, 20, 20), part(0, 300, 100, 90, 90)]);
    let (_, held) = opened.picture();
    assert_eq!([colour(&held, 0, 0), colour(&held, 19, 19)], [RED, RED]);
    drop(held);
    let (_, held) = opened.picture();
    assert_eq!([colour(&held, 5, 5), colour(&held, 89, 89)], [GREEN, YELLOW]);
}

/// What a camera writes for each way in which it was held, and how the picture then stands.
pub fn upright() {
    let stands = [
        [RED, GREEN, BLUE, YELLOW],
        [GREEN, RED, YELLOW, BLUE],
        [YELLOW, BLUE, GREEN, RED],
        [BLUE, YELLOW, RED, GREEN],
        [RED, BLUE, GREEN, YELLOW],
        [BLUE, RED, YELLOW, GREEN],
        [YELLOW, GREEN, BLUE, RED],
        [GREEN, YELLOW, RED, BLUE],
    ];
    for (number, wanted) in (1..).zip(stands) {
        let mut opened = open(&held_as(number));
        let sides = if number < 5 { (40, 30) } else { (30, 40) };
        assert_eq!(opened.sizes().unwrap(), [Size::new(sides.0 * 75, sides.1 * 75)]);
        let found = quarters(&mut opened, WHOLE, sides);
        assert!(near(found, wanted), "{number}: {found:?}");
        // And once more to the right, as a person does it.
        let [above_left, above_right, below_left, below_right] = wanted;
        let found = quarters(&mut opened, Look { quarters: 1, ..WHOLE }, (sides.1, sides.0));
        let wanted = [below_left, above_left, below_right, above_right];
        assert!(near(found, wanted), "{number}, turned: {found:?}");
    }
}

/// The JPEG with the number of a camera in front.
fn held_as(number: u8) -> Vec<u8> {
    let tags = [b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0", &[number, 0, 0, 0][..]].concat();
    let length = (tags.len() as u16 + 8).to_be_bytes();
    [&JPEG[..2], &[255, 225], &length, b"Exif\0\0", &tags, &JPEG[2..]].concat()
}

pub fn on_paper() {
    let mut opened = open(include_bytes!("../files/clear.png"));
    opened.sizes().unwrap();
    let found = quarters(&mut opened, WHOLE, (40, 30));
    assert_eq!(found, [RED, WHITE, BLUE, WHITE]);
    let mut opened = open(include_bytes!("../files/clear.avif"));
    opened.sizes().unwrap();
    let found = quarters(&mut opened, WHOLE, (40, 30));
    assert!(near(found, [RED, WHITE, BLUE, WHITE]), "{found:?}");
}

pub fn refused() {
    // Its head says how large it is, before anything makes room for it.
    let mut huge = PNG.to_vec();
    huge[16..24].copy_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0]);
    assert_eq!(open(&huge).sizes(), Err(Trouble::Large));
    for file in [PNG, TIFF] {
        assert_eq!(open(&file[..file.len() / 2]).sizes(), Err(Trouble::Broken));
    }
    assert_eq!(open(&JPEG[..3]).sizes(), Err(Trouble::Broken));
    // The sides stand behind the word `ispe` and four more bytes.
    let sides = AVIF.windows(4).position(|name| name == b"ispe").unwrap() + 8;
    for (side, trouble) in [(20_000_u32, Trouble::Large), (0, Trouble::Broken)] {
        let mut changed = AVIF.to_vec();
        changed[sides..sides + 4].copy_from_slice(&side.to_be_bytes());
        changed[sides + 4..sides + 8].copy_from_slice(&side.to_be_bytes());
        assert_eq!(open(&changed).sizes(), Err(trouble), "{side}");
    }
    assert_eq!(open(&AVIF[..12]).sizes(), Err(Trouble::Broken));
    // Long and thin: few points, but one side is more than can be drawn.
    huge[16..24].copy_from_slice(&[0, 1, 0, 0, 0, 0, 0, 1]);
    assert!(open(&huge).sizes().is_err());
}

/// Good files that were cut or changed.
pub fn changed() -> Vec<Vec<u8>> {
    let mut files = Vec::new();
    for good in [PNG, JPEG, TIFF, AVIF] {
        files.extend((0..good.len()).step_by(41).map(|at| good[..at].to_vec()));
        files.extend((0..good.len()).step_by(17).map(|at| {
            let mut changed = good.to_vec();
            changed[at] ^= 0x15;
            changed
        }));
    }
    files
}
