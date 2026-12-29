// SPDX-License-Identifier: GPL-3.0-or-later
//! Where poppler puts each letter. poppler-rs has no safe function for it.
#![allow(unsafe_code)]

use cairo::glib;
use glib::translate::ToGlibPtr;
use poppler::{Page, ffi};

/// Left, top, right and bottom of each letter, in points.
pub fn places(page: &Page) -> Vec<[f64; 4]> {
    let mut first = std::ptr::null_mut::<ffi::PopplerRectangle>();
    let mut count = 0;
    // SAFETY: the page lives as long as the call, and poppler writes both results.
    let found = unsafe { ffi::poppler_page_get_text_layout(page.to_glib_none().0, &raw mut first, &raw mut count) };
    if found == glib::ffi::GFALSE || first.is_null() {
        return Vec::new();
    }
    // SAFETY: poppler gave this many rectangles in a row, and nobody else has them.
    let all = unsafe { std::slice::from_raw_parts(first, count as usize) };
    let places = all.iter().map(|at| [at.x1, at.y1, at.x2, at.y2]).collect();
    // SAFETY: the documentation of poppler says to free them so. They are not used again.
    unsafe { glib::ffi::g_free(first.cast()) };
    places
}
