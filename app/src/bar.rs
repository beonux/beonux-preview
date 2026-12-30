// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar above the pages.

use beonux_look::button::{round, toggle};
use beonux_look::menu::{self, Line};
use beonux_preview_core::sight::Zoom;
use gtk::prelude::*;

use crate::sheet::Sheet;
use crate::words::say;

/// The buttons and what they say.
#[derive(Debug)]
pub struct Bar {
    /// Everything.
    pub all: gtk::Box,
    pages: gtk::Box,
    search: gtk::Button,
    /// Shows the panel about the file, or puts it away.
    pub about: gtk::ToggleButton,
    back: gtk::Button,
    forward: gtk::Button,
    page: gtk::Label,
    percent: gtk::Label,
}

impl Bar {
    /// A bar that works on this sheet.
    pub fn new(sheet: &Sheet) -> Self {
        let back = round("go-up-symbolic", &say("Previous page"));
        let forward = round("go-down-symbolic", &say("Next page"));
        let smaller = round("zoom-out-symbolic", &say("Smaller"));
        let larger = round("zoom-in-symbolic", &say("Larger"));
        let wide = toggle("zoom-fit-best-symbolic", &say("As wide as the window"));
        let turn = round("object-rotate-right-symbolic", &say("Turn to the right"));
        let search = round("system-search-symbolic", &say("Search in this file"));
        search.set_action_name(Some("win.search"));
        let about = toggle("help-about-symbolic", &say("About this file, print"));
        smaller.set_action_name(Some("win.smaller"));
        larger.set_action_name(Some("win.larger"));
        turn.set_action_name(Some("win.turn"));
        let on = sheet.clone();
        back.connect_clicked(move |_| beside(&on, false));
        let on = sheet.clone();
        forward.connect_clicked(move |_| beside(&on, true));
        let on = sheet.clone();
        wide.connect_clicked(move |wide| {
            on.zoom(if wide.is_active() { Zoom::Width } else { Zoom::Page });
        });
        let (page, percent) = (gtk::Label::new(None), gtk::Label::new(None));
        let pages = group(&[back.upcast_ref(), page.upcast_ref(), forward.upcast_ref()]);
        let sizes = [
            smaller.upcast_ref(),
            percent.upcast_ref(),
            larger.upcast_ref(),
            wide.upcast_ref(),
        ];
        let all = gtk::Box::builder().css_classes(["bar"]).spacing(13).build();
        all.append(&menu());
        let middle = gtk::Box::builder()
            .hexpand(true)
            .halign(gtk::Align::Center)
            .spacing(21)
            .build();
        middle.append(&pages);
        middle.append(&group(&sizes));
        all.append(&middle);
        all.append(&turn);
        all.append(&search);
        all.append(&about);
        Self {
            all,
            pages,
            search,
            about,
            back,
            forward,
            page,
            percent,
        }
    }

    /// A picture has no letters, so there is nothing to search.
    pub fn has_letters(&self, any: bool) {
        self.search.set_visible(any);
    }

    /// Say what is seen now: the page from 0, how many there are, and the size.
    pub fn update(&self, (page, count, percent): (usize, usize, u32)) {
        self.pages.set_visible(count > 1);
        self.back.set_sensitive(page > 0);
        self.forward.set_sensitive(page + 1 < count);
        self.page.set_label(&say(&format!("{} of {count}", page + 1)));
        self.percent.set_label(&say(&format!("{percent} %")));
    }
}

/// Show the page before or behind this one.
pub fn beside(sheet: &Sheet, forward: bool) {
    if let Some((page, ..)) = sheet.state() {
        sheet.show_page(if forward { page + 1 } else { page.saturating_sub(1) });
    }
}

/// What a person does with the whole file, behind the Beonux symbol.
fn menu() -> gtk::MenuButton {
    let (open, print, about) = (say("Open…"), say("Print…"), say("About this file"));
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    menu::of(
        &say("App menu"),
        &[
            line("document-open-symbolic", &open, "Ctrl O", "win.open"),
            line("printer-symbolic", &print, "Ctrl P", "win.print"),
            line("help-about-symbolic", &about, "Ctrl I", "win.about"),
        ],
    )
}

fn group(parts: &[&gtk::Widget]) -> gtk::Box {
    let group = gtk::Box::builder().spacing(2).build();
    for part in parts {
        group.append(*part);
    }
    group
}
