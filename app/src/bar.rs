// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar above the pages.

use beonux_look::button::{round, toggle};
use beonux_look::menu::Line;
use beonux_preview_core::sight::Zoom;
use gtk::prelude::*;

use crate::guide::{self, MenuFooter};
use crate::sheet::Sheet;
use crate::words::say;

/// The space at both ends of a row.
pub const EDGES: i32 = 2 * 13;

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
    menu: gtk::MenuButton,
    turn: gtk::Button,
    /// The pages and the sizes, in the first row or below it.
    middle: gtk::Box,
    sizes: gtk::Box,
    rows: [gtk::Box; 2],
}

/// A row and a second one below it for what has no room in the first.
pub fn two_rows(classes: &[&str], spacing: i32) -> (gtk::Box, [gtk::Box; 2]) {
    let all = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(classes.to_vec())
        .build();
    let rows = [spacing, 0].map(|spacing| gtk::Box::builder().spacing(spacing).build());
    rows.iter().for_each(|row| all.append(row));
    (all, rows)
}

/// The room that a part needs, none while it is hidden.
pub fn need(part: &impl IsA<gtk::Widget>) -> i32 {
    part.measure(gtk::Orientation::Horizontal, -1).0
}

/// Put a part into this row, behind another one, unless it is there.
pub fn put(part: &impl IsA<gtk::Widget>, row: &gtk::Box, behind: Option<&gtk::Widget>) {
    let old = part.parent().and_downcast::<gtk::Box>();
    if old.as_ref() != Some(row) {
        old.iter().for_each(|old| old.remove(part));
        row.insert_child_after(part, behind);
    }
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
        let (all, rows) = two_rows(&["bar"], 13);
        let menu = menu(true);
        rows[0].append(&menu);
        let middle = gtk::Box::builder()
            .hexpand(true)
            .halign(gtk::Align::Center)
            .spacing(21)
            .build();
        middle.append(&pages);
        let sizes = group(&sizes);
        middle.append(&sizes);
        rows[0].append(&middle);
        rows[0].append(&turn);
        rows[0].append(&search);
        rows[0].append(&about);
        Self {
            all,
            pages,
            search,
            about,
            back,
            forward,
            page,
            percent,
            menu,
            turn,
            middle,
            sizes,
            rows,
        }
    }

    /// Where the window has no room for all in one row, the pages and the sizes stand below it, and in a very narrow
    /// one below each other.
    pub fn fit(&self, width: i32) {
        let middle = need(&self.pages) + need(&self.sizes) + self.middle.spacing();
        let others = need(&self.menu) + need(&self.turn) + need(&self.search) + need(&self.about);
        let is_low = width < middle + others + 4 * self.rows[0].spacing() + EDGES;
        self.menu.set_hexpand(is_low);
        self.menu.set_halign(gtk::Align::Start);
        self.rows[1].set_visible(is_low);
        self.middle.set_orientation(if width < middle + EDGES {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        });
        let behind = (!is_low).then(|| self.menu.upcast_ref());
        put(&self.middle, &self.rows[usize::from(is_low)], behind);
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
        self.percent.set_label(&say(&format!("{percent}%")));
    }
}

/// Show the page before or behind this one.
pub fn beside(sheet: &Sheet, forward: bool) {
    if let Some((page, ..)) = sheet.state() {
        sheet.show_page(if forward { page + 1 } else { page.saturating_sub(1) });
    }
}

/// The bar of a window without pages. The Beonux symbol stands where it stands above pages.
pub fn without_pages() -> gtk::Box {
    let bar = gtk::Box::builder().css_classes(["bar", "empty"]).build();
    bar.append(&menu(false));
    bar
}

/// What a person does with the whole file, behind the Beonux symbol. Without pages there is only one to open, then the guide, about and quit.
fn menu(has_pages: bool) -> gtk::MenuButton {
    let (open, print, about) = (say("Open…"), say("Print…"), say("About this file"));
    let (guide_label, tell, quit) = (say("Preview User Guide"), say("About Preview"), say("Quit Preview"));
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    let of_the_file = [
        line("printer-symbolic", &print, "Ctrl P", "win.print"),
        line("help-about-symbolic", &about, "Ctrl I", "win.about"),
    ];
    let mut lines = vec![line("document-open-symbolic", &open, "Ctrl O", "win.open")];
    lines.extend(of_the_file.iter().filter(|_| has_pages));
    let footer = MenuFooter {
        guide_label: &guide_label,
        about_label: &tell,
        about_action: "win.tell",
        quit_label: &quit,
    };
    guide::build_menu(&say("App menu"), &lines, &footer)
}

fn group(parts: &[&gtk::Widget]) -> gtk::Box {
    let group = gtk::Box::builder().spacing(2).build();
    for part in parts {
        group.append(*part);
    }
    group
}
