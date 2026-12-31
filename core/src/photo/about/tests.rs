// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// What a tag holds.
#[derive(Clone)]
enum Value {
    Text(&'static str),
    Three([(u32, u32); 3]),
    List(Vec<(u16, Value)>),
}

impl Value {
    /// Its kind, how many there are, and the bytes that stand at this place of the file.
    fn written(&self, far: usize) -> (u16, usize, Vec<u8>) {
        match self {
            Self::Text(text) => (2, text.len(), text.as_bytes().to_vec()),
            Self::Three(parts) => {
                let numbers = parts.iter().flat_map(|&(above, below)| [above, below]);
                (5, 3, numbers.flat_map(u32::to_be_bytes).collect())
            }
            Self::List(tags) => (4, 1, list(far, tags)),
        }
    }
}

/// A list of tags that stands at this place of the file, and behind it what its tags lead to.
fn list(at: usize, tags: &[(u16, Value)]) -> Vec<u8> {
    let mut far = at + 2 + 12 * tags.len();
    let (mut near, mut behind) = ((tags.len() as u16).to_be_bytes().to_vec(), Vec::new());
    for (name, value) in tags {
        let (kind, count, mut bytes) = value.written(far);
        near.extend([name.to_be_bytes(), kind.to_be_bytes()].concat());
        near.extend((count as u32).to_be_bytes());
        if kind == 2 && count <= 4 {
            bytes.resize(4, 0);
            near.extend(bytes);
        } else {
            near.extend((far as u32).to_be_bytes());
            far += bytes.len();
            behind.extend(bytes);
        }
    }
    near.extend(behind);
    near
}

/// A JPEG of 8 by 6 points with these tags.
fn photo(tags: &[(u16, Value)]) -> Vec<u8> {
    let tags = [b"Exif\0\0MM\0*\0\0\0\x08", &list(8, tags)[..]].concat();
    let length = (tags.len() as u16 + 2).to_be_bytes();
    let sides = [255, 192, 0, 8, 8, 0, 6, 0, 8, 3];
    [&[255, 216, 255, 225][..], &length, &tags, &sides].concat()
}

fn paris(north: &'static str, east: &'static str) -> Value {
    Value::List(vec![
        (1, Value::Text(north)),
        (2, Value::Three([(48, 1), (51, 1), (2_952, 100)])),
        (3, Value::Text(east)),
        (4, Value::Three([(2, 1), (17, 1), (402, 10)])),
    ])
}

#[test]
fn a_photo_says_its_camera_its_day_and_its_place() {
    let taken = Value::List(vec![(TAKEN, Value::Text("2026:12:29 14:05:31\0"))]);
    let tags = [
        (MAKER, Value::Text("Fine\0")),
        (MODEL, Value::Text("Camera 3\0")),
        (CHANGED, Value::Text("2027:01:01 00:00:00\0")),
        (CAMERA, taken),
        (PLACE, paris("N\0", "E\0")),
    ];
    let said = about(&photo(&tags));
    assert_eq!(said.camera.as_deref(), Some("Fine Camera 3"));
    assert_eq!(said.taken.as_deref(), Some("2026-12-29 14:05"));
    let [north, east] = said.place.unwrap();
    assert!(
        (north - 48.8582).abs() < 1e-9 && (east - 2.2945).abs() < 1e-9,
        "{north} {east}"
    );
    let south = about(&photo(&[(PLACE, paris("S", "W"))])).place.unwrap();
    assert_eq!(south, [-north, -east]);
}

#[test]
fn a_maker_is_named_once() {
    assert_eq!(camera(Some("NIKON"), Some("Nikon D5")).unwrap(), "Nikon D5");
    assert_eq!(camera(Some("NIKON"), None).unwrap(), "NIKON");
    assert_eq!(camera(None, None), None);
}

#[test]
fn a_day_that_cannot_be_is_not_said() {
    assert_eq!(day_of("2026:02:03 04:05").unwrap(), "2026-02-03 04:05");
    for text in [
        "0000:00:00 00:00:00",
        "2026:13:01 00:00:00",
        "2026:01:01 24:00:00",
        "2026:01:01",
        "today",
        "",
    ] {
        assert_eq!(day_of(text), None, "{text}");
    }
    let changed = about(&photo(&[(CHANGED, Value::Text("2027:01:01 00:00:00\0"))]));
    assert_eq!(changed.taken.as_deref(), Some("2027-01-01 00:00"));
}

#[test]
fn a_place_that_cannot_be_is_not_said() {
    let place = |degrees, sign| {
        let half = [(degrees, 1), (0, 1), (0, 1)];
        let tags = vec![
            (1, Value::Text(sign)),
            (2, Value::Three(half)),
            (3, Value::Text("E")),
            (4, Value::Three([(1, 1), (0, 1), (0, 1)])),
        ];
        about(&photo(&[(PLACE, Value::List(tags))])).place
    };
    assert_eq!(place(90, "N"), Some([90.0, 1.0]));
    assert_eq!(place(91, "N"), None);
    assert_eq!(place(1, "\0"), None);
    // Nothing below the line of a fraction, in the degrees, the minutes and the seconds.
    for wrong in 0..3 {
        let mut parts = [(1, 1); 3];
        parts[wrong].1 = 0;
        let nothing = Value::List(vec![(1, Value::Text("N")), (2, Value::Three(parts))]);
        assert_eq!(about(&photo(&[(PLACE, nothing)])).place, None);
    }
}

#[test]
fn a_place_with_two_fractions_is_no_place() {
    let mut bytes = photo(&[(PLACE, paris("N", "E"))]);
    let count = [0, 2, 0, 5, 0, 0, 0, 3];
    let at = bytes.windows(8).position(|eight| eight == count).unwrap();
    bytes[at + 7] = 2;
    assert_eq!(about(&bytes).place, None);
}

#[test]
fn a_photo_that_is_cut_or_changed_still_gives_something() {
    let whole = photo(&[(MAKER, Value::Text("Longer than four\0")), (PLACE, paris("N", "E"))]);
    for end in 0..whole.len() {
        let _ = about(&whole[..end]);
        let mut changed = whole.clone();
        changed[end] = 255;
        let _ = about(&changed);
    }
    assert_eq!(about(b"no picture"), About::default());
    assert_eq!(about(&photo(&[(MAKER, Value::Text("\0"))])), About::default());
}

#[test]
fn the_block_of_a_phone_says_how_much_comes_before_the_tags() {
    let tags = [b"MM\0*\0\0\0\x08", &list(8, &[(MODEL, Value::Text("Phone 3"))])[..]].concat();
    let block = |skip: u32, before: &[u8]| [&skip.to_be_bytes()[..], before, &tags].concat();
    for good in [block(0, b""), block(6, b"Exif\0\0")] {
        assert_eq!(about_tags(&good).camera.as_deref(), Some("Phone 3"));
    }
    for bad in [block(3, b""), block(u32::MAX, b""), vec![0; 3], Vec::new()] {
        assert_eq!(about_tags(&bad), About::default());
    }
}
