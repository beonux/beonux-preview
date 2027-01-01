// SPDX-License-Identifier: GPL-3.0-or-later
//! The window on Preview itself, behind the last line of its menu.

use beonux_look::about::{self, About};
use gtk::prelude::*;

use crate::words::say;

/// Open it over the window of the app.
pub fn open(over: &impl IsA<gtk::Window>) -> gtk::Window {
    let licence = [
        say("© 2026 Sebastien Rousseau and Beonux contributors"),
        say(concat!("Free software, ", env!("CARGO_PKG_LICENSE"))),
    ];
    about::open(
        over,
        &About {
            title: &say("About Preview"),
            name: &say("Preview"),
            version: &say(concat!("Version ", env!("CARGO_PKG_VERSION"))),
            sentence: &say("Look at pictures and PDF files"),
            licence: &licence.join("\n"),
            page: (&say("Website"), "https://beonux.com"),
            close: &say("Close"),
        },
    )
}
