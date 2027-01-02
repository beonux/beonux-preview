// SPDX-License-Identifier: GPL-3.0-or-later
//! A card over the pages: a question with two answers, or something to know.

use beonux_preview_core::link::{Link, To, goes_to};
use gtk::prelude::*;

use crate::words::say;

/// Two texts and two buttons.
#[derive(Clone, Debug)]
pub struct Card {
    /// Everything. It is there only while it has something to say.
    pub all: gtk::Box,
    title: gtk::Label,
    about: gtk::Label,
    yes: gtk::Button,
    no: gtk::Button,
}

impl Card {
    /// A card that is not shown yet.
    pub fn new() -> Self {
        let line = |class: &str| {
            gtk::Label::builder()
                .css_classes([class])
                .wrap(true)
                .wrap_mode(gtk::pango::WrapMode::WordChar)
                .max_width_chars(55)
                .xalign(0.0)
                .build()
        };
        let (title, about) = (line("heading"), line("address"));
        title.set_accessible_role(gtk::AccessibleRole::Heading);
        // An address may be longer than the window is high.
        let room = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .propagate_natural_width(true)
            .max_content_height(144)
            .child(&about)
            .build();
        let button =
            |class: &str, action: &str| gtk::Button::builder().css_classes([class]).action_name(action).build();
        let (yes, no) = (button("main", "win.follow"), button("plain", "win.away"));
        let answers = gtk::Box::builder().spacing(13).halign(gtk::Align::End).build();
        answers.append(&no);
        answers.append(&yes);
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["card"])
            .halign(gtk::Align::Center)
            .valign(gtk::Align::End)
            .spacing(13)
            .visible(false)
            .build();
        all.append(&title);
        all.append(&room);
        all.append(&answers);
        Self {
            all,
            title,
            about,
            yes,
            no,
        }
    }

    /// Say something. `end` is on the only button.
    pub fn say(&self, title: &str, about: &str, end: &str) {
        self.title.set_label(title);
        self.about.set_label(about);
        self.yes.set_visible(false);
        self.no.set_label(end);
        if !self.all.is_visible() {
            self.all.set_visible(true);
            self.no.grab_focus();
        }
    }

    /// Ask before a link is followed. The whole address is there to be read.
    pub fn ask(&self, link: &Link) {
        let (title, about, yes) = match &link.to {
            To::Address(address) => (
                say(&format!("Open {}?", goes_to(address))),
                address.clone(),
                say("Open"),
            ),
            To::Page(page) => (say(&format!("Go to page {}?", page + 1)), String::new(), say("Go")),
        };
        self.say(&title, &about, &say("Not now"));
        self.yes.set_label(&yes);
        self.yes.set_visible(true);
        self.yes.grab_focus();
    }
}
