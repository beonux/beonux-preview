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
        empty.list_at(empty.long(bytes.get(4..)?)?)
    }

    /// Another list of the same file.
    fn list_at(&self, at: u32) -> Option<Self> {
        let list = self.whole.get(at as usize..)?;
        let count = usize::from(self.short(list)?);
        let list = &list[2..];
        // A list that is cut off keeps what is there.
        Some(Self {
            list: &list[..list.len().min(count * 12)],
            ..*self
        })
    }

    /// The list that a tag of this one leads to.
    pub(super) fn list(&self, name: u16) -> Option<Self> {
        self.list_at(self.number(name)?)
    }

    fn tag(&self, name: u16) -> Option<&'a [u8]> {
        self.list.chunks_exact(12).find(|tag| self.short(tag) == Some(name))
    }

    /// The value of a tag of this kind, with so many bytes for each of its parts.
    fn value(&self, name: u16, kind: u16, each: usize) -> Option<&'a [u8]> {
        let tag = self.tag(name).filter(|tag| self.short(&tag[2..]) == Some(kind))?;
        let length = (self.long(&tag[4..])? as usize).checked_mul(each)?;
        // Four bytes find room in the tag itself.
        if length <= 4 {
            return tag[8..].get(..length);
        }
        self.whole.get(self.long(&tag[8..])? as usize..)?.get(..length)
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
        let value = self.value(name, 5, 8)?;
        let part = |at: usize| {
            let above = self.long(value.get(8 * at..)?)?;
            let below = self.long(value.get(8 * at + 4..)?)?;
            (below > 0).then(|| f64::from(above) / f64::from(below))
        };
        Some([part(0)?, part(1)?, part(2)?])
    }

    /// The value of a tag that is one whole number.
    pub(super) fn number(&self, name: u16) -> Option<u32> {
        let tag = self.tag(name)?;
        match self.short(&tag[2..])? {
            3 => self.short(&tag[8..]).map(u32::from),
            4 => self.long(&tag[8..]),
            _ => None,
        }
    }

    fn short(&self, bytes: &[u8]) -> Option<u16> {
        let two = *bytes.first_chunk()?;
        Some(if self.little {
            u16::from_le_bytes(two)
        } else {
            u16::from_be_bytes(two)
        })
    }

    fn long(&self, bytes: &[u8]) -> Option<u32> {
        let four = *bytes.first_chunk()?;
        Some(if self.little {
            u32::from_le_bytes(four)
        } else {
            u32::from_be_bytes(four)
        })
    }
}
