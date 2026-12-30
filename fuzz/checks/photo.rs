// SPDX-License-Identifier: GPL-3.0-or-later
//! Whatever a picture starts with, its head gives a size that can be drawn, or nothing.

use beonux_preview_core::photo::{is_heif, is_photo, read};
use beonux_preview_core::view::LONGEST;

fn one(bytes: &[u8]) {
    assert!(
        !is_heif(bytes) || read(bytes).is_none(),
        "libheif reads the head of these"
    );
    let Some(photo) = read(bytes) else { return };
    assert!(is_photo(bytes));
    assert!(photo.width > 0 && photo.height > 0 && photo.stands.quarters < 4);
    let (paper, page) = (photo.paper(), photo.page());
    assert_eq!(page, paper.turned(photo.stands.quarters));
    for side in [page.width(), page.height()] {
        assert!((1..=LONGEST).contains(&side));
    }
    assert!(photo.width <= photo.height || paper.width() >= paper.height());
}

/// The check itself. It panics when something is wrong.
pub fn check(bytes: &[u8]) {
    one(bytes);
    // The same bytes behind each beginning, so that all three kinds are reached.
    for start in [
        &b"\x89PNG\r\n\x1a\n"[..],
        b"\xff\xd8\xff",
        b"II*\0",
        b"MM\0*",
        b"\0\0\0\x18ftypheic",
    ] {
        one(&[start, bytes].concat());
    }
}
