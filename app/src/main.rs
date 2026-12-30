// SPDX-License-Identifier: GPL-3.0-or-later
//! Beonux Preview: a picture or a PDF in one window.

use gtk::glib;
use gtk::prelude::*;

fn main() -> glib::ExitCode {
    beonux_preview::app().run()
}
