// SPDX-License-Identifier: GPL-3.0-or-later
//! What a file says about itself.

use beonux_preview_core::info::Fact;
use beonux_preview_core::photo::{About, Photo};
use poppler::Document;

/// Everything that is known, in the order in which a person sees it.
pub type Facts = Vec<(Fact, String)>;

fn known(all: impl IntoIterator<Item = (Fact, Option<String>)>) -> Facts {
    all.into_iter().filter_map(|(fact, text)| Some((fact, text?))).collect()
}

/// The facts of a PDF. The day has the clock of the person who made it.
pub fn of_pdf(document: &Document) -> Facts {
    let text = |text: Option<cairo::glib::GString>| text.map(String::from);
    let day = document.creation_datetime();
    known([
        (Fact::Kind, Some("PDF".to_owned())),
        (Fact::Title, text(document.title())),
        (Fact::Author, text(document.author())),
        (Fact::Program, text(document.creator())),
        (
            Fact::Written,
            text(day.and_then(|day| day.format("%Y-%m-%d %H:%M").ok())),
        ),
    ])
}

/// The facts of a picture.
pub fn of_picture(kind: &str, photo: Photo, about: About) -> Facts {
    let side = |far: f64, names: [&str; 2]| format!("{:.5}° {}", far.abs(), names[usize::from(far < 0.0)]);
    let place = |[north, east]: [f64; 2]| format!("{}, {}", side(north, ["N", "S"]), side(east, ["E", "W"]));
    known([
        (Fact::Kind, Some(kind.to_owned())),
        (Fact::Points, Some(format!("{} × {}", photo.width, photo.height))),
        (Fact::Camera, about.camera),
        (Fact::Taken, about.taken),
        (Fact::Place, about.place.map(place)),
    ])
}
