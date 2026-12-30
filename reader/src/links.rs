// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the links of a page are and where they lead. poppler-rs shows neither.
#![allow(unsafe_code)]

use std::ffi::{CStr, c_char};

use beonux_preview_core::link::{Link, MOST};
use beonux_preview_core::text::Area;
use cairo::glib::translate::ToGlibPtr;
use poppler::{Document, Page, ffi};

/// The links of a page that may open. Programs, films, forms and other files stay closed.
pub fn links(document: &Document, page: &Page) -> Vec<Link> {
    let (_, height) = page.size();
    let count = usize::try_from(document.n_pages()).unwrap_or_default();
    let all = page.link_mapping();
    // poppler gives the last one of the file first.
    let known = all.iter().rev().filter_map(|mapping| {
        // SAFETY: the mapping belongs to `all`, which lives longer, and nobody changes it.
        let ffi::PopplerLinkMapping { area, action } = unsafe { *ToGlibPtr::<*const _>::to_glib_none(mapping).0 };
        // poppler counts from the lower end of the page.
        let area = [area.x1, height - area.y2, area.x2, height - area.y1];
        let area = Area::new(area.map(|side| (side * 100.0).round() as u32));
        // SAFETY: as above.
        unsafe { leads(document, action, area, count) }
    });
    known.take(MOST).collect()
}

/// # Safety
///
/// The action is none, or one that poppler filled.
unsafe fn leads(document: &Document, action: *const ffi::PopplerAction, area: Area, count: usize) -> Option<Link> {
    // SAFETY: each kind of action has the fields that belong to it, says poppler.
    unsafe {
        match action.as_ref()?.type_ {
            ffi::POPPLER_ACTION_URI => Link::out(area, &words((*action).uri.uri)?),
            ffi::POPPLER_ACTION_GOTO_DEST => {
                let page = page_of(document, (*action).goto_dest.dest)?;
                Link::within(area, page, count)
            }
            _ => None,
        }
    }
}

/// The page of a place, from 0.
///
/// # Safety
///
/// The place is none, or one that poppler filled.
unsafe fn page_of(document: &Document, place: *const ffi::PopplerDest) -> Option<usize> {
    // SAFETY: the caller promises it, and what poppler finds by name is ours until it is freed.
    unsafe {
        let mut number = place.as_ref()?.page_num;
        if (*place).type_ == ffi::POPPLER_DEST_NAMED {
            let found = ffi::poppler_document_find_dest(document.to_glib_none().0, (*place).named_dest);
            number = found.as_ref()?.page_num;
            ffi::poppler_dest_free(found);
        }
        usize::try_from(number).ok()?.checked_sub(1)
    }
}

/// # Safety
///
/// It is none, or a text of C.
unsafe fn words(text: *const c_char) -> Option<String> {
    // SAFETY: the caller promises it.
    let text = (!text.is_null()).then(|| unsafe { CStr::from_ptr(text) })?;
    text.to_str().ok().map(str::to_owned)
}
