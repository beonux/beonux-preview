// SPDX-License-Identifier: GPL-3.0-or-later
//! Beonux Preview: a picture or a PDF in one window.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use gtk::glib;

fn main() -> glib::ExitCode {
    beonux_look::portal::run(&beonux_preview::app())
}
