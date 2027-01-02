// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window shows without pages: how to open a file, why one is not shown, and the
//! question for a password.

use gtk::prelude::*;

use crate::bar::without_pages;
use crate::words::say;

/// A symbol, two lines, and a place for a password.
#[derive(Debug)]
pub struct Start {
    /// Everything.
    pub all: gtk::Box,
    title: gtk::Label,
    about: gtk::Label,
    password: gtk::PasswordEntry,
    open: gtk::Button,
}

impl Start {
    /// `unlock` gets the password.
    pub fn new(unlock: impl Fn(&str) + 'static) -> Self {
        let line = |class: &str| {
            gtk::Label::builder()
                .css_classes([class])
                .wrap(true)
                .wrap_mode(gtk::pango::WrapMode::WordChar)
                .justify(gtk::Justification::Center)
                .max_width_chars(55)
                .build()
        };
        let (title, about) = (line("title"), line("name"));
        let password = password(unlock);
        let open = gtk::Button::builder()
            .css_classes(["main"])
            .halign(gtk::Align::Center)
            .build();
        let middle = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["start"])
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .hexpand(true)
            .vexpand(true)
            .spacing(21)
            .build();
        middle.append(&gtk::Image::from_icon_name("image-x-generic-symbolic"));
        for part in [
            title.upcast_ref::<gtk::Widget>(),
            about.upcast_ref(),
            password.upcast_ref(),
            open.upcast_ref(),
        ] {
            middle.append(part);
        }
        let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
        all.append(&without_pages());
        all.append(&middle);
        let start = Self {
            all,
            title,
            about,
            password,
            open,
        };
        let field = start.password.clone();
        start.open.connect_clicked(move |open| {
            if field.is_visible() {
                field.emit_activate();
            } else {
                // Nobody listens only when the window is closing.
                let _ = open.activate_action("win.open", None);
            }
        });
        start.say(
            &say("Open a picture or a PDF"),
            &say("It is only shown. Nothing changes the file."),
        );
        start
    }

    /// Say something, with the button to open another file.
    pub fn say(&self, title: &str, about: &str) {
        self.title.set_label(title);
        self.about.set_label(about);
        self.password.set_visible(false);
        self.open.set_visible(true);
        self.open.set_label(&say("Open…"));
    }

    /// The file is being read. Another one can be opened, should this one never end.
    pub fn wait(&self) {
        self.say(&say("Opening…"), "");
    }

    /// Ask for the password of a file.
    pub fn ask(&self, title: &str, about: &str) {
        self.say(title, about);
        self.password.set_visible(true);
        self.open.set_label(&say("Open"));
        self.password.grab_focus();
    }
}

/// The field for a password. It is not kept: the field is empty before the file opens.
fn password(unlock: impl Fn(&str) + 'static) -> gtk::PasswordEntry {
    let password = gtk::PasswordEntry::builder()
        .css_classes(["field"])
        .show_peek_icon(true)
        .placeholder_text(say("Password"))
        .build();
    password.update_property(&[gtk::accessible::Property::Label(&say("Password"))]);
    password.connect_activate(move |password| {
        let words = password.text();
        if !words.is_empty() {
            password.set_text("");
            unlock(&words);
        }
    });
    password
}
