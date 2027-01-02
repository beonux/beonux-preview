// SPDX-License-Identifier: GPL-3.0-or-later
//! What a file says about itself and where its links lead, from a reader that a file has taken
//! over: refused, or something that is safe to show and to open.

use beonux_preview_core::link::{self, To};
use beonux_preview_core::photo::{about, about_tags};
use beonux_preview_core::{info, text::Area};

/// The check itself. It panics when something is wrong.
pub fn check(bytes: &[u8]) {
    if let Some(facts) = info::read(bytes) {
        for (_, text) in &facts {
            assert!(!text.is_empty() && !text.chars().any(char::is_control));
        }
        assert_eq!(info::read(&info::write(&facts)), Some(facts));
    }
    if let Some((_, links)) = link::read(bytes, 9) {
        links.iter().for_each(|link| is_safe(&link.to));
    }
    if let Ok(words) = std::str::from_utf8(bytes) {
        let link = link::Link::out(Area::new([0, 0, 9, 9]), words);
        link.iter().for_each(|link| assert!(matches!(link.to, To::Address(_))));
    }
    for about in [about(bytes), about_tags(bytes)] {
        if let Some([north, east]) = about.place {
            assert!(north.abs() <= 90.0 && east.abs() <= 180.0);
        }
    }
}

/// A page that the file has, or an address of a kind that may open.
fn is_safe(to: &To) {
    match to {
        To::Page(page) => assert!(*page < 9),
        To::Address(address) => {
            assert!(address.is_ascii() && address.contains(link::goes_to(address)));
            let small = address.to_lowercase();
            assert!(
                ["https:", "http:", "mailto:"]
                    .iter()
                    .any(|kind| small.starts_with(kind))
            );
        }
    }
}
