// SPDX-License-Identifier: GPL-3.0-or-later
//! What the file says about itself, beside the pages, with what can be done with all of it.

use beonux_preview_core::info::Fact;
use gtk::glib;
use gtk::prelude::*;

use crate::words::say;

/// The panel.
#[derive(Debug)]
pub struct About {
    /// Everything.
    pub all: gtk::Box,
    room: gtk::ScrolledWindow,
}

impl About {
    /// A panel that is not shown yet.
    pub fn new() -> Self {
        let room = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .build();
        let all = column(21);
        all.set_css_classes(&["card", "about"]);
        all.set_halign(gtk::Align::End);
        all.set_valign(gtk::Align::Start);
        all.set_visible(false);
        all.append(&room);
        for (words, action) in [("Print…", "win.print"), ("Open with another app…", "win.share")] {
            let button = gtk::Button::builder()
                .label(say(words))
                .action_name(action)
                .css_classes(["plain"])
                .build();
            beonux_look::button::wrap(&button);
            all.append(&button);
        }
        Self { all, room }
    }

    /// Show what is known: the name, the size on the disk, how many pages, and what the file says.
    pub fn fill(&self, name: &str, bytes: u64, pages: usize, facts: &[(Fact, String)]) {
        let rows = column(13);
        rows.append(&row("Name", name));
        rows.append(&row("Size", &glib::format_size(bytes)));
        if pages > 1 {
            rows.append(&row("Number of pages", &pages.to_string()));
        }
        for (fact, text) in facts {
            let text = match fact {
                Fact::Written | Fact::Taken => day(text),
                Fact::Place => say(text),
                _ => text.clone(),
            };
            rows.append(&row(label(*fact), &text));
        }
        self.room.set_child(Some(&rows));
    }
}

/// What it is, and below it the value.
fn row(name: &str, value: &str) -> gtk::Box {
    let row = column(2);
    let line = |text: &str, class: &str| {
        gtk::Label::builder()
            .label(text)
            .css_classes([class])
            .xalign(0.0)
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .build()
    };
    let value = line(value, "name");
    // So a place or a title can be copied.
    value.set_selectable(true);
    row.append(&line(&say(name), "quiet"));
    row.append(&value);
    row
}

fn column(spacing: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Vertical, spacing)
}

/// What a fact is, for a person.
pub fn label(fact: Fact) -> &'static str {
    match fact {
        Fact::Kind => "Kind",
        Fact::Title => "Title",
        Fact::Author => "Author",
        Fact::Program => "Made with",
        Fact::Written => "Made on",
        Fact::Points => "Width and height",
        Fact::Camera => "Camera",
        Fact::Taken => "Taken on",
        Fact::Place => "Place",
    }
}

/// `2026-12-29 14:05` as a person writes it. A day that is in no calendar stays as it is.
fn day(text: &str) -> String {
    let clock = format!("{}:00", text.replace(' ', "T"));
    let day = glib::DateTime::from_iso8601(&clock, Some(&glib::TimeZone::utc()));
    let words = day.and_then(|day| day.format("%-d %B %Y, %H:%M"));
    words.map_or_else(|_| text.to_owned(), String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_written_with_its_month() {
        assert_eq!(day("2026-12-09 14:05"), "9 December 2026, 14:05");
        assert_eq!(day("2026-02-31 14:05"), "2026-02-31 14:05");
    }
}
