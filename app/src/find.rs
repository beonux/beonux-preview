// SPDX-License-Identifier: GPL-3.0-or-later
//! The row for the search, below the bar.

use beonux_look::button::round;
use beonux_preview_core::search::Found;
use gtk::prelude::*;

use crate::bar::{EDGES, need, put, two_rows};
use crate::sheet::Sheet;
use crate::words::say;

/// The room for what the search says.
const WORDS: i32 = 144;

/// The field and what it found.
#[derive(Debug)]
pub struct Find {
    /// Everything. It moves in and out.
    pub all: gtk::Revealer,
    field: gtk::SearchEntry,
    count: gtk::Label,
    before: gtk::Button,
    next: gtk::Button,
    /// The second one is for what it found, where the first has no room for it.
    rows: [gtk::Box; 2],
    sheet: Sheet,
}

impl Find {
    /// A row that searches this sheet.
    pub fn new(sheet: &Sheet) -> Self {
        let words = say("Search in this file");
        let field = gtk::SearchEntry::builder()
            .placeholder_text(&words)
            .css_classes(["field"])
            .hexpand(true)
            .valign(gtk::Align::Center)
            .build();
        field.update_property(&[gtk::accessible::Property::Label(&words)]);
        for (forward, signal) in [(true, "activate"), (true, "next-match"), (false, "previous-match")] {
            let on = sheet.clone();
            field.connect_local(signal, false, move |_| {
                on.next_place(forward);
                None
            });
        }
        let before = round("go-up-symbolic", &say("The place before"));
        let next = round("go-down-symbolic", &say("The next place"));
        for (button, forward) in [(&before, false), (&next, true)] {
            let on = sheet.clone();
            button.connect_clicked(move |_| on.next_place(forward));
        }
        let close = round("window-close-symbolic", &say("End the search"));
        close.set_action_name(Some("win.end-search"));
        field.connect_stop_search(|field| {
            let _ = field.activate_action("win.end-search", None);
        });
        let count = gtk::Label::builder()
            .accessible_role(gtk::AccessibleRole::Status)
            .build();
        let (both, rows) = two_rows(&["bar", "find"], 5);
        rows[1].set_halign(gtk::Align::Center);
        let parts: [&gtk::Widget; 5] = [
            field.upcast_ref(),
            count.upcast_ref(),
            before.upcast_ref(),
            next.upcast_ref(),
            close.upcast_ref(),
        ];
        parts.into_iter().for_each(|part| rows[0].append(part));
        let all = gtk::Revealer::builder().child(&both).build();
        let (on, opened) = (sheet.clone(), all.downgrade());
        field.connect_search_changed(move |field| {
            // GTK tells it a moment after the last key. The row may have been put away since.
            let open = opened.upgrade().is_some_and(|row| row.reveals_child());
            let words = field.text();
            on.search(if open { &words } else { "" });
        });
        Self {
            all,
            field,
            count,
            before,
            next,
            rows,
            sheet: sheet.clone(),
        }
    }

    /// Where the window has no room for it, what was found stands below the field.
    pub fn fit(&self, width: i32) {
        let gaps = 4 * self.rows[0].spacing() + EDGES;
        // The words that it says have different lengths. It stays where it is while they change.
        let is_low = width < need(&self.field) + WORDS + 3 * need(&self.next) + gaps;
        self.rows[1].set_visible(is_low);
        put(
            &self.count,
            &self.rows[usize::from(is_low)],
            (!is_low).then(|| self.field.upcast_ref()),
        );
    }

    /// Show the row, with the last words chosen, so that typing replaces them.
    pub fn open(&self) {
        self.all.set_reveal_child(true);
        self.field.grab_focus();
        self.field.select_region(0, -1);
        self.sheet.search(&self.field.text());
    }

    /// Put it away, with its marks. The words stay for the next time.
    pub fn close(&self) {
        self.all.set_reveal_child(false);
        self.sheet.search("");
        self.sheet.grab_focus();
    }

    /// Say how many places there are.
    pub fn update(&self) {
        let found = self.sheet.found();
        let any = matches!(found, Some(Found::Place(..) | Found::Many(..)));
        self.before.set_sensitive(any);
        self.next.set_sensitive(any);
        self.count.set_label(&match found {
            None => String::new(),
            Some(Found::Searching) => say("Searching…"),
            Some(Found::Nothing) => say("Nothing found"),
            Some(Found::Place(at, count)) => say(&format!("{at} of {count}")),
            Some(Found::Many(at, count)) => say(&format!("{at} of {count} or more")),
        });
    }
}
