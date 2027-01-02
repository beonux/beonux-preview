// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of Beonux Preview. Each file gets a window of its own.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

mod about;
mod bar;
mod book;
mod card;
mod find;
mod guide;
mod paper;
pub mod sheet;
mod start;
mod tell;
mod window;
pub mod words;

use gtk::prelude::*;
use gtk::{gio, glib};

/// The app, ready to run. It opens the files that it is given.
#[must_use]
pub fn app() -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Preview")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    app.connect_startup(|app| {
        glib::set_application_name(&words::say("Preview"));
        beonux_look::style::install(include_str!("style.css"));
        for (action, keys) in window::KEYS {
            app.set_accels_for_action(action, keys);
        }
        let quit = gio::SimpleAction::new("quit", None);
        let application = app.clone();
        quit.connect_activate(move |_, _| {
            for window in application.windows() {
                window.close();
            }
            application.quit();
        });
        app.add_action(&quit);
    });
    app.connect_activate(|app| window::Window::present(app, None));
    app.connect_open(|app, files, _| {
        for file in files {
            window::Window::present(app, Some(file));
        }
    });
    app
}
