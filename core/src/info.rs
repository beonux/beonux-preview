// SPDX-License-Identifier: GPL-3.0-or-later
//! What a file says about itself, on its way from the reader to the window.

use beonux_common::fields::{Reader, Writer};

/// The longest text of a fact, in bytes. A longer title loses its end.
const LONG: u32 = 1_024;

/// What a text is about, in the order in which a person sees them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    /// The kind of file, such as `PDF`.
    Kind,
    /// The title of a PDF.
    Title,
    /// Who wrote it.
    Author,
    /// The program that made it.
    Program,
    /// The day and the time when it was made, such as `2026-12-29 14:05`.
    Written,
    /// Width and height of a picture, in points, such as `4000 × 3000`.
    Points,
    /// The camera.
    Camera,
    /// The day and the time on the clock of the camera, as [`Fact::Written`].
    Taken,
    /// Degrees to the north and to the east, such as `48.85820, 2.29450`.
    Place,
}

impl Fact {
    /// Each of them.
    pub const ALL: [Self; 9] = [
        Self::Kind,
        Self::Title,
        Self::Author,
        Self::Program,
        Self::Written,
        Self::Points,
        Self::Camera,
        Self::Taken,
        Self::Place,
    ];
}

/// Facts as bytes. A text without letters is left out.
#[must_use]
pub fn write(facts: &[(Fact, String)]) -> Vec<u8> {
    let mut writer = Writer::default();
    for (fact, text) in facts {
        let text = plain(text);
        if !text.is_empty() {
            writer.add_number(*fact as u64);
            writer.add_text(&text, LONG);
        }
    }
    writer.bytes()
}

/// The facts of these bytes. Nothing when they are none.
///
/// The locked process may say anything, so each fact is taken once, and its text is made plain
/// again.
#[must_use]
pub fn read(bytes: &[u8]) -> Option<Vec<(Fact, String)>> {
    let mut reader = Reader::new(bytes);
    let mut facts: Vec<(Fact, String)> = Vec::new();
    while !reader.is_over() {
        let number = reader.number()?;
        let fact = Fact::ALL.into_iter().find(|&fact| fact as u64 == number)?;
        let text = plain(reader.text(LONG)?);
        if text.is_empty() || facts.iter().any(|(before, _)| *before == fact) {
            return None;
        }
        facts.push((fact, text));
    }
    Some(facts)
}

/// One line without signs that nobody sees. Some of them turn the text around, so that it would
/// say something else than it is.
fn plain(text: &str) -> String {
    let seen = text.chars().map(|sign| if sign.is_whitespace() { ' ' } else { sign });
    let seen: String = seen.filter(|&sign| !hidden(sign)).collect();
    seen.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn hidden(sign: char) -> bool {
    sign.is_control()
        || matches!(sign, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}

#[cfg(test)]
mod tests;
