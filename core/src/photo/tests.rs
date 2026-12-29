// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// A list of tags, each with its name, its kind and its value.
fn tags(little: bool, list: &[(u16, u16, u32)]) -> Vec<u8> {
    let short = |n: u16| if little { n.to_le_bytes() } else { n.to_be_bytes() };
    let long = |n: u32| if little { n.to_le_bytes() } else { n.to_be_bytes() };
    let mut bytes = TIFF[usize::from(!little)].to_vec();
    bytes.extend(long(8));
    bytes.extend(short(list.len() as u16));
    for &(name, kind, value) in list {
        bytes.extend([short(name), short(kind)].concat());
        bytes.extend(long(1));
        match kind {
            3 => bytes.extend([short(value as u16), [0, 0]].concat()),
            _ => bytes.extend(long(value)),
        }
    }
    bytes
}

fn chunk(name: &[u8; 4], content: &[u8]) -> Vec<u8> {
    [&(content.len() as u32).to_be_bytes()[..], name, content, &[0; 4]].concat()
}

fn png_of(width: u32, height: u32, more: &[u8]) -> Vec<u8> {
    let sides = [width.to_be_bytes(), height.to_be_bytes()].concat();
    [
        PNG,
        &chunk(b"IHDR", &[&sides[..], &[8, 6, 0, 0, 0]].concat()),
        more,
        &chunk(b"IEND", b""),
    ]
    .concat()
}

fn part(mark: u8, content: &[u8]) -> Vec<u8> {
    [&[255, mark][..], &(content.len() as u16 + 2).to_be_bytes(), content].concat()
}

fn jpeg_of(mark: u8, width: u16, height: u16, more: &[u8]) -> Vec<u8> {
    let [h1, h2] = height.to_be_bytes();
    let [w1, w2] = width.to_be_bytes();
    [
        &[255, 216][..],
        &part(224, b"JFIF\0"),
        more,
        &part(mark, &[8, h1, h2, w1, w2, 3]),
    ]
    .concat()
}

fn camera(number: u32) -> Vec<u8> {
    [b"Exif\0\0", &tags(true, &[(STANDS, 3, number)])[..]].concat()
}

#[test]
fn a_picture_has_the_name_of_its_kind() {
    let names = [PNG, JPEG, TIFF[0], TIFF[1]].map(kind);
    assert_eq!(names, ["PNG", "JPEG", "TIFF", "TIFF"]);
}

fn upright(width: u32, height: u32) -> Option<Photo> {
    Some(Photo {
        width,
        height,
        stands: Stands::default(),
    })
}

#[test]
fn every_kind_says_how_large_it_is() {
    assert_eq!(read(&png_of(640, 480, b"")), upright(640, 480));
    for mark in [192, 193, 194, 207] {
        assert_eq!(read(&jpeg_of(mark, 640, 480, b"")), upright(640, 480));
    }
    for little in [true, false] {
        assert_eq!(
            read(&tags(little, &[(WIDTH, 3, 640), (HEIGHT, 4, 480)])),
            upright(640, 480)
        );
    }
}

#[test]
fn a_picture_is_known_by_its_first_bytes() {
    let kinds = [
        png_of(1, 1, b""),
        jpeg_of(192, 1, 1, b""),
        tags(true, &[]),
        tags(false, &[]),
    ];
    assert!(kinds.iter().all(|file| is_photo(file)));
    assert!(
        [&b"%PDF-1.7"[..], b"", b"GIF89a", b"\x89PNG"]
            .iter()
            .all(|file| !is_photo(file))
    );
    assert_eq!(read(b"GIF89a"), None);
}

#[test]
fn a_photo_of_a_phone_is_known_by_its_name_inside() {
    let named = |name: &str| [b"\0\0\0\x24ftyp", name.as_bytes()].concat();
    for (name, wanted) in [("heic", "HEIC"), ("heix", "HEIC"), ("mif1", "HEIF"), ("avif", "AVIF")] {
        let file = named(name);
        assert!(is_heif(&file) && is_photo(&file), "{name}");
        assert_eq!(kind(&file), wanted);
        assert!(!is_heif(&file[..11]), "{name}, cut");
    }
    // A film begins in the same way, and a row of pictures is a film too.
    for name in ["isom", "mp42", "hevc", "avis", "HEIC"] {
        assert!(!is_photo(&named(name)), "{name}");
    }
    assert!(!is_heif(b"\0\0\0\x24moovheic"));
    assert_eq!(Photo::upright(4, 3), upright(4, 3));
    assert_eq!([Photo::upright(0, 3), Photo::upright(4, 0)], [None, None]);
}

#[test]
fn the_camera_says_which_way_is_up() {
    let expected = [
        (false, 0),
        (true, 0),
        (false, 2),
        (true, 2),
        (true, 3),
        (false, 1),
        (true, 1),
        (false, 3),
    ];
    for (number, (mirrored, quarters)) in (1..).zip(expected) {
        let stands = Stands { mirrored, quarters };
        let jpeg = jpeg_of(192, 40, 30, &part(225, &camera(number)));
        let png = png_of(40, 30, &chunk(b"eXIf", &tags(false, &[(STANDS, 3, number)])));
        let tiff = tags(true, &[(WIDTH, 3, 40), (HEIGHT, 3, 30), (STANDS, 3, number)]);
        for file in [jpeg, png, tiff] {
            let photo = read(&file).unwrap();
            assert_eq!((photo.width, photo.height, photo.stands), (40, 30, stands));
            let size = if quarters % 2 == 0 {
                Size::new(3000, 2250)
            } else {
                Size::new(2250, 3000)
            };
            assert_eq!(photo.page(), size);
        }
    }
}

#[test]
fn a_number_that_no_camera_writes_means_upright() {
    for number in [0, 9, 65_535] {
        assert_eq!(
            read(&jpeg_of(192, 40, 30, &part(225, &camera(number)))),
            upright(40, 30)
        );
    }
    let text = [b"Exif\0\0", &tags(true, &[(STANDS, 2, 6)])[..]].concat();
    assert_eq!(read(&jpeg_of(192, 40, 30, &part(225, &text))), upright(40, 30));
}

#[test]
fn other_parts_of_a_jpeg_are_passed_over() {
    let more = [
        &part(225, b"http://ns.adobe.com/xap/1.0/\0")[..],
        &part(225, &camera(6)),
        &part(225, &camera(3)),
    ];
    let more = [
        &more.concat()[..],
        &part(196, &[1; 9]),
        &[255, 255],
        &part(204, &[1; 9]),
    ]
    .concat();
    let photo = read(&jpeg_of(192, 40, 30, &more)).unwrap();
    assert_eq!((photo.width, photo.stands.quarters), (40, 1), "the first camera counts");
}

#[test]
fn a_damaged_head_gives_nothing_and_stops_nothing() {
    let camera = part(225, &camera(6));
    for whole in [
        png_of(640, 480, &chunk(b"eXIf", &tags(false, &[(STANDS, 3, 6)]))),
        jpeg_of(192, 640, 480, &camera),
        tags(true, &[(STANDS, 3, 6), (WIDTH, 3, 640), (HEIGHT, 4, 480)]),
    ] {
        for end in 0..whole.len() {
            let _ = read(&whole[..end]);
            for bit in 0..8 {
                let mut changed = whole.clone();
                changed[end] ^= 1 << bit;
                let _ = read(&changed);
            }
        }
        assert_eq!(read(&whole[..12]), None);
    }
    assert_eq!(read(&png_of(0, 480, b"")), None);
    assert_eq!(
        read(&[&[255, 216, 255][..], &[192, 0, 4, 8, 0]].concat()),
        None,
        "a size without sides"
    );
    assert_eq!(
        read(&[255, 216, 255, 224, 0, 1, 255]),
        None,
        "a part shorter than its own length"
    );
    assert_eq!(read(&[255, 216, 255, 224, 0, 2, 7]), None, "no mark where one must be");
    assert_eq!(
        read(&[&b"II*\0"[..], &[255; 4]].concat()),
        None,
        "a list outside of the file"
    );
}

#[test]
fn a_picture_with_too_many_points_is_known_before_it_is_unpacked() {
    let photo = |width, height| read(&png_of(width, height, b"")).unwrap();
    assert!(!photo(10_000, 10_000).is_too_large());
    assert!(photo(10_001, 10_000).is_too_large());
    assert!(photo(u32::MAX, u32::MAX).is_too_large());
    assert_eq!(photo(LONGEST / POINT, 2).page(), Size::new(LONGEST, 2 * POINT));
    assert_eq!(
        photo(38_400, 2_000).page(),
        Size::new(LONGEST, 75_000),
        "smaller as a whole"
    );
    assert_eq!(photo(1, u32::MAX).page(), Size::new(1, LONGEST));
}
