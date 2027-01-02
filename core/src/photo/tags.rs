// SPDX-License-Identifier: GPL-3.0-or-later
//! The tags of a TIFF, which cameras write into other pictures too. A stranger wrote them, so
//! every place that they name may lie outside of the file.

use super::TIFF;

pub(super) const WIDTH: u16 = 256;
pub(super) const HEIGHT: u16 = 257;
pub(super) const STANDS: u16 = 274;

/// A list of tags of a TIFF. Cameras write some into a JPEG or a PNG too.
#[derive(Clone, Copy)]
pub(super) struct Tags<'a> {
    /// Whether the last byte of a number is its largest.
    little: bool,
    /// Everything, as a long value stands somewhere else.
    whole: &'a [u8],
    /// Twelve bytes for each: name, kind, count, value.
    list: &'a [u8],
}

/// One tag. Four bytes hold its value, or the place where that stands.
struct Tag<'a> {
    kind: u16,
    count: u32,
    four: &'a [u8; 4],
}

impl<'a> Tags<'a> {
    /// The first list.
    pub(super) fn new(bytes: &'a [u8]) -> Option<Self> {
        let little = bytes.starts_with(TIFF[0]);
        if !little && !bytes.starts_with(TIFF[1]) {
            return None;
        }
        let empty = Self {
            little,
            whole: bytes,
            list: &[],
        };
        let [_, _, _, _, at @ ..] = *bytes.first_chunk::<8>()?;
        empty.list_at(empty.long(at))
    }

    /// Another list of the same file.
    fn list_at(&self, at: u32) -> Option<Self> {
        let (count, list) = self.whole.get(at as usize..)?.split_first_chunk()?;
        let count = usize::from(self.short(*count));
        // A list that is cut off keeps what is there.
        Some(Self {
            list: &list[..list.len().min(count * 12)],
            ..*self
        })
    }

    /// The list that a tag of this one leads to.
    pub(super) fn list(&self, name: u16) -> Option<Self> {
        self.number(name).and_then(|at| self.list_at(at))
    }

    fn tag(&self, name: u16) -> Option<Tag<'a>> {
        let mut tags = self.list.chunks_exact(12).filter_map(<[u8]>::first_chunk::<12>);
        tags.find_map(|[n0, n1, k0, k1, c0, c1, c2, c3, four @ ..]| {
            (self.short([*n0, *n1]) == name).then(|| Tag {
                kind: self.short([*k0, *k1]),
                count: self.long([*c0, *c1, *c2, *c3]),
                four,
            })
        })
    }

    /// The value of a tag of this kind, with so many bytes for each of its parts.
    fn value(&self, name: u16, kind: u16, each: usize) -> Option<&'a [u8]> {
        let tag = self.tag(name).filter(|tag| tag.kind == kind)?;
        let length = (tag.count as usize).saturating_mul(each);
        // Four bytes find room in the tag itself.
        if length <= 4 {
            return tag.four.get(..length);
        }
        self.whole.get(self.long(*tag.four) as usize..)?.get(..length)
    }

    /// The value of a tag that is a text, without the empty bytes behind it.
    pub(super) fn text(&self, name: u16) -> Option<&'a str> {
        let text = self.value(name, 2, 1)?;
        let end = text.iter().position(|&byte| byte == 0).unwrap_or(text.len());
        let text = std::str::from_utf8(&text[..end]).ok()?.trim();
        (!text.is_empty()).then_some(text)
    }

    /// The value of a tag that is three fractions, such as degrees, minutes and seconds.
    pub(super) fn three(&self, name: u16) -> Option<[f64; 3]> {
        let value = self.value(name, 5, 8)?.first_chunk::<24>()?;
        let long = |at: usize| self.long([value[at], value[at + 1], value[at + 2], value[at + 3]]);
        let part = |at: usize| {
            let (above, below) = (long(8 * at), long(8 * at + 4));
            (below > 0).then(|| f64::from(above) / f64::from(below))
        };
        Some([part(0)?, part(1)?, part(2)?])
    }

    /// The value of a tag that is one whole number.
    pub(super) fn number(&self, name: u16) -> Option<u32> {
        let tag = self.tag(name)?;
        match tag.kind {
            3 => Some(self.short([tag.four[0], tag.four[1]]).into()),
            4 => Some(self.long(*tag.four)),
            _ => None,
        }
    }

    fn short(&self, two: [u8; 2]) -> u16 {
        if self.little {
            u16::from_le_bytes(two)
        } else {
            u16::from_be_bytes(two)
        }
    }

    fn long(&self, four: [u8; 4]) -> u32 {
        if self.little {
            u32::from_le_bytes(four)
        } else {
            u32::from_be_bytes(four)
        }
    }
}
