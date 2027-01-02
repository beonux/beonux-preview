// SPDX-License-Identifier: GPL-3.0-or-later
//! The links of a page: where they are and where they lead.
//!
//! A person sees the whole address before anything opens, so an address must read as what it
//! is. Only the signs that every address may hold are taken; a letter of another alphabet
//! that looks like one of them is not. Only pages of the web and mail open.

use beonux_common::fields::{Reader, Writer};

use crate::ask::PAGES;
use crate::text::Area;

/// The most links that Preview takes from one page.
pub const MOST: usize = 2_000;
/// The longest address in bytes. A longer one is no link.
const LONG: u32 = 2_048;

/// Where a link leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum To {
    /// To a page of the same file, from 0.
    Page(usize),
    /// Out of the file.
    Address(String),
}

/// A place on a page that a person can press.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// Where it is on the page that is not turned.
    pub area: Area,
    /// Where it leads.
    pub to: To,
}

impl Link {
    /// A link out of the file, if its address may open.
    #[must_use]
    pub fn out(area: Area, address: &str) -> Option<Self> {
        (is_known(address) && is_plain(address)).then(|| Self {
            area,
            to: To::Address(address.to_owned()),
        })
    }

    /// A link to a page of the file, if it has that page.
    #[must_use]
    pub fn within(area: Area, page: usize, count: usize) -> Option<Self> {
        crate::limit::fits_page(page, count, PAGES).then_some(Self {
            area,
            to: To::Page(page),
        })
    }
}

/// Whether it is a page of the web or somebody's mail, and names one.
fn is_known(address: &str) -> bool {
    let begins = |start: &str| {
        let head = address.get(..start.len());
        head.is_some_and(|head| head.eq_ignore_ascii_case(start)) && address.len() > start.len()
    };
    ["https://", "http://", "mailto:"].into_iter().any(begins) && !goes_to(address).is_empty()
}

/// Whether a person reads in it what opens. A browser reads \ as /, so the name before it would not be the one.
fn is_plain(address: &str) -> bool {
    let plain = |sign: u8| sign.is_ascii_graphic() && sign != b'\\';
    address.len() <= LONG as usize && address.bytes().all(plain) && !hides_others(address)
}

/// Whose address it is: the computer, or the person that a mail goes to. In
/// `https://bank.example@other.example/login` that is `other.example`.
#[must_use]
pub fn goes_to(address: &str) -> &str {
    let (kind, rest) = address.split_once(':').unwrap_or_default();
    if kind.eq_ignore_ascii_case("mailto") {
        return rest.split('?').next().unwrap_or_default();
    }
    let place = rest.trim_start_matches('/');
    let place = place.split(['/', '?', '#']).next().unwrap_or_default();
    place.rsplit('@').next().unwrap_or_default()
}

/// Whether a mail would go to more people than the one that [`goes_to`] names, such as with `?bcc=`.
fn hides_others(address: &str) -> bool {
    let (kind, rest) = address.split_once(':').unwrap_or_default();
    let (to, more) = rest.split_once('?').unwrap_or((rest, ""));
    let is_harmless = |field: &str| {
        let name = field.split('=').next().unwrap_or_default();
        ["", "subject", "body"]
            .iter()
            .any(|known| name.eq_ignore_ascii_case(known))
    };
    let several = to.contains([',', ';', '%']);
    kind.eq_ignore_ascii_case("mailto") && (several || !more.split('&').all(is_harmless))
}

/// The link at a point of the page. Of two that lie on each other the later one is on top.
#[must_use]
pub fn at(links: &[Link], [across, down]: [u32; 2]) -> Option<&Link> {
    let inside = |link: &&Link| {
        let Area {
            left,
            top,
            right,
            bottom,
        } = link.area;
        crate::inside::between(u64::from(across), u64::from(left), u64::from(right))
            && crate::inside::between(u64::from(down), u64::from(top), u64::from(bottom))
    };
    links.iter().rev().find(inside)
}

/// The links of a page as bytes.
#[must_use]
pub fn write(page: usize, links: &[Link]) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.add_number(page as u64);
    for Link { area, to } in links.iter().take(MOST) {
        for [first, second] in [[area.left, area.top], [area.right, area.bottom]] {
            writer.add_number(u64::from(first) << 32 | u64::from(second));
        }
        let (number, address) = match to {
            To::Page(page) => (*page as u64, ""),
            To::Address(address) => (u64::MAX, address.as_str()),
        };
        writer.add_number(number);
        writer.add_text(address, LONG);
    }
    writer.bytes()
}

/// The page and its links, in a file with so many pages. Nothing when there can be none such.
#[must_use]
pub fn read(bytes: &[u8], count: usize) -> Option<(usize, Vec<Link>)> {
    let mut reader = Reader::new(bytes);
    let page = usize::try_from(reader.number()?).ok().filter(|&page| page < count)?;
    let mut links = Vec::new();
    while !reader.is_over() {
        let link = read_one(&mut reader, count)?;
        links.push((links.len() < MOST).then_some(link)?);
    }
    Some((page, links))
}

fn read_one(reader: &mut Reader<'_>, count: usize) -> Option<Link> {
    let [first, second] = [reader.number()?, reader.number()?];
    let area = Area::new([first >> 32, first, second >> 32, second].map(|side| side as u32));
    let (number, address) = (reader.number()?, reader.text(LONG)?);
    if number == u64::MAX {
        return Link::out(area, address);
    }
    Link::within(area, usize::try_from(number).unwrap_or(usize::MAX), count)
}

#[cfg(test)]
mod tests;
