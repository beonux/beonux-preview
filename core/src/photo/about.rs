// SPDX-License-Identifier: GPL-3.0-or-later
//! What a camera wrote about a photo: the camera, the day and the place.

use super::head;
use super::tags::Tags;

const MAKER: u16 = 271;
const MODEL: u16 = 272;
const CHANGED: u16 = 306;
const CAMERA: u16 = 34_665;
const PLACE: u16 = 34_853;
const TAKEN: u16 = 36_867;

/// What a photo says about itself. Most pictures say nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct About {
    /// Maker and model.
    pub camera: Option<String>,
    /// The day and the time on the clock of the camera, such as `2026-12-29 14:05`.
    pub taken: Option<String>,
    /// Degrees to the north and to the east. Below nothing they are south and west.
    pub place: Option<[f64; 2]>,
}

/// Read what a photo says. Whatever the bytes are, it is something that can be.
#[must_use]
pub fn about(bytes: &[u8]) -> About {
    head(bytes).and_then(|(.., tags)| tags).map(said).unwrap_or_default()
}

/// The same for the block that a HEIF has: how many bytes to leave out, those, and the tags.
#[must_use]
pub fn about_tags(block: &[u8]) -> About {
    let tags = || {
        let (skip, rest) = block.split_first_chunk()?;
        Tags::new(rest.get(u32::from_be_bytes(*skip) as usize..)?)
    };
    tags().map(said).unwrap_or_default()
}

fn said(tags: Tags) -> About {
    let day = tags.list(CAMERA).and_then(|list| list.text(TAKEN));
    About {
        camera: camera(tags.text(MAKER), tags.text(MODEL)),
        taken: day.or_else(|| tags.text(CHANGED)).and_then(day_of),
        place: tags.list(PLACE).as_ref().and_then(place),
    }
}

/// Many models begin with the name of their maker. It is said once.
fn camera(maker: Option<&str>, model: Option<&str>) -> Option<String> {
    match (maker, model) {
        (Some(maker), Some(model)) if !model.to_lowercase().starts_with(&maker.to_lowercase()) => {
            Some(format!("{maker} {model}"))
        }
        (maker, model) => model.or(maker).map(str::to_owned),
    }
}

/// `2026:12:29 14:05:31`, as cameras write it, without the seconds. A camera whose clock was
/// never set writes zeros.
fn day_of(text: &str) -> Option<String> {
    let mut parts = text.splitn(6, [':', ' ']).map(str::parse::<u32>);
    let mut next = |least: u32, most: u32| parts.next()?.ok().filter(|part| (least..=most).contains(part));
    let (year, month, day) = (next(1, 9_999)?, next(1, 12)?, next(1, 31)?);
    let (hour, minute) = (next(0, 23)?, next(0, 59)?);
    Some(format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}"))
}

fn place(tags: &Tags) -> Option<[f64; 2]> {
    let side = |sign: u16, value: u16, back: &str, most: f64| {
        let [degrees, minutes, seconds] = tags.three(value)?;
        let far = degrees + minutes / 60.0 + seconds / 3_600.0;
        let far = if tags.text(sign)? == back { -far } else { far };
        (far.abs() <= most).then_some(far)
    };
    Some([side(1, 2, "S", 90.0)?, side(3, 4, "W", 180.0)?])
}

#[cfg(test)]
mod tests;
