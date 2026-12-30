// SPDX-License-Identifier: GPL-3.0-or-later
//! What the head of a picture says: its kind, how large it is and which way is up.
//!
//! It is read before anything unpacks the picture, so one that is too large for the memory is
//! refused in time. Whatever the bytes are, this gives an answer or nothing.

mod about;
mod tags;

use crate::view::{LONGEST, Size};
pub use about::{About, about, about_tags};
use tags::{HEIGHT, STANDS, Tags, WIDTH};

/// The most points of a picture. Each takes four bytes once it is unpacked.
pub const POINTS: u64 = 100_000_000;

/// Hundredths of 1/72 inch in one point of a picture: at 96 dots for an inch, which is 100 %,
/// a point of the picture is a point of the screen.
const POINT: u32 = 75;

/// A picture as its head tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Photo {
    /// Points from left to right, as they are stored.
    pub width: u32,
    /// Points from top to bottom, as they are stored.
    pub height: u32,
    /// How it is turned to stand upright.
    pub stands: Stands,
}

/// How a picture is stored: first mirrored from left to right or not, then turned to the right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stands {
    /// Whether it is mirrored first.
    pub mirrored: bool,
    /// Quarter turns to the right, after that.
    pub quarters: u8,
}

impl Stands {
    /// From the number of a camera, 1 to 8. Any other means that it stands upright.
    fn from_number(number: u32) -> Self {
        let (mirrored, quarters) = match number {
            2 => (true, 0),
            3 => (false, 2),
            4 => (true, 2),
            5 => (true, 3),
            6 => (false, 1),
            7 => (true, 1),
            8 => (false, 3),
            _ => (false, 0),
        };
        Self { mirrored, quarters }
    }
}

impl Photo {
    /// A picture that is stored as it stands. Nothing when it has no points.
    #[must_use]
    pub fn upright(width: u32, height: u32) -> Option<Self> {
        (width > 0 && height > 0).then_some(Self {
            width,
            height,
            stands: Stands::default(),
        })
    }

    /// The size of the page that it makes, as it is stored. A picture that is longer than any
    /// page becomes smaller as a whole.
    #[must_use]
    pub fn paper(self) -> Size {
        let longest = u64::from(self.width.max(self.height));
        let point = (u64::from(LONGEST) / longest.max(1)).min(u64::from(POINT));
        let side = |points: u32| {
            if point == u64::from(POINT) {
                points * POINT
            } else {
                (u64::from(points) * u64::from(LONGEST) / longest) as u32
            }
        };
        Size::new(side(self.width), side(self.height))
    }

    /// The size of its page once it stands upright.
    #[must_use]
    pub fn page(self) -> Size {
        self.paper().turned(self.stands.quarters)
    }

    /// Whether it has more points than [`POINTS`].
    #[must_use]
    pub fn is_too_large(self) -> bool {
        u64::from(self.width) * u64::from(self.height) > POINTS
    }
}

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const JPEG: &[u8] = b"\xff\xd8\xff";
const TIFF: [&[u8]; 2] = [b"II*\0", b"MM\0*"];

/// The names of HEIF at the ninth byte, and what people call them. Phones write the first two.
const HEIF: [(&[u8], &str); 6] = [
    (b"heic", "HEIC"),
    (b"heix", "HEIC"),
    (b"heim", "HEIC"),
    (b"heis", "HEIC"),
    (b"mif1", "HEIF"),
    (b"avif", "AVIF"),
];

/// Which HEIF a file is that starts like this.
fn heif(start: &[u8]) -> Option<&'static str> {
    let name = start.get(4..12)?.strip_prefix(b"ftyp")?;
    HEIF.iter().find(|(sign, _)| *sign == name).map(|(_, kind)| *kind)
}

/// Whether libheif has to unpack a picture that starts like this.
#[must_use]
pub fn is_heif(start: &[u8]) -> bool {
    heif(start).is_some()
}

/// Whether a file that starts like this is a picture that Preview reads. Twelve bytes are enough.
#[must_use]
pub fn is_photo(start: &[u8]) -> bool {
    is_heif(start)
        || start.starts_with(PNG)
        || start.starts_with(JPEG)
        || TIFF.iter().any(|sign| start.starts_with(sign))
}

/// Read the head of a picture. Nothing when it is damaged or of another kind.
#[must_use]
pub fn read(bytes: &[u8]) -> Option<Photo> {
    let (width, height, tags) = head(bytes)?;
    let number = tags.and_then(|tags| tags.number(STANDS));
    (width > 0 && height > 0).then(|| Photo {
        width,
        height,
        stands: Stands::from_number(number.unwrap_or(1)),
    })
}

/// Width, height and what the camera wrote.
type Head<'a> = (u32, u32, Option<Tags<'a>>);

/// The kind of a picture, as people call it.
#[must_use]
pub fn kind(bytes: &[u8]) -> &'static str {
    if let Some(kind) = heif(bytes) {
        kind
    } else if bytes.starts_with(PNG) {
        "PNG"
    } else if bytes.starts_with(JPEG) {
        "JPEG"
    } else {
        "TIFF"
    }
}

fn head(bytes: &[u8]) -> Option<Head<'_>> {
    if bytes.starts_with(PNG) {
        png(bytes)
    } else if bytes.starts_with(JPEG) {
        jpeg(bytes)
    } else {
        let tags = Tags::new(bytes)?;
        Some((tags.number(WIDTH)?, tags.number(HEIGHT)?, Some(tags)))
    }
}

/// A PNG is a row of chunks: a length, a name of four letters, the content and a sum of four bytes.
fn png(bytes: &[u8]) -> Option<Head<'_>> {
    let mut rest = bytes.get(PNG.len()..)?;
    let mut sides = None;
    let mut tags = None;
    while let Some((length, after)) = rest.split_first_chunk::<4>() {
        let length = u32::from_be_bytes(*length) as usize;
        let Some((name, after)) = after.split_first_chunk::<4>() else {
            break;
        };
        let Some(content) = after.get(..length) else { break };
        match name {
            b"IHDR" => sides = Some((big(content)?, big(content.get(4..)?)?)),
            b"eXIf" => tags = Tags::new(content),
            _ => {}
        }
        rest = after.get(length + 4..).unwrap_or_default();
    }
    let (width, height) = sides?;
    Some((width, height, tags))
}

fn big(bytes: &[u8]) -> Option<u32> {
    bytes.first_chunk().map(|four| u32::from_be_bytes(*four))
}

/// A JPEG is a row of parts: 255, a number, a length that counts itself, and the content.
fn jpeg(bytes: &[u8]) -> Option<Head<'_>> {
    let mut tags = None;
    let mut rest = bytes.get(2..)?;
    loop {
        // More than one 255 may stand in front of a part.
        let [255, after @ ..] = rest else { return None };
        let (&mark, after) = after.split_first()?;
        if mark == 255 {
            rest = &rest[1..];
            continue;
        }
        let length = u16::from_be_bytes(*after.first_chunk()?) as usize;
        let content = after.get(2..length)?;
        match mark {
            // The marks of a picture's size. 196, 200 and 204 lie among them and are others.
            192..=207 if !matches!(mark, 196 | 200 | 204) => {
                let [_, h1, h2, w1, w2, ..] = *content else { return None };
                return Some((
                    u16::from_be_bytes([w1, w2]).into(),
                    u16::from_be_bytes([h1, h2]).into(),
                    tags,
                ));
            }
            225 => {
                tags = tags.or(content.strip_prefix(b"Exif\0\0").and_then(Tags::new));
            }
            _ => {}
        }
        rest = &after[length..];
    }
}

#[cfg(test)]
mod tests;
