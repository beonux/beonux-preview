// SPDX-License-Identifier: GPL-3.0-or-later
//! What the app says, in the language of the person.

use std::sync::LazyLock;

use beonux_preview_core::ask::Trouble;
use beonux_texts::Language;

const FRENCH: &str = include_str!("../languages/fr.txt");

/// A text of the app in the language of the person.
pub fn say(text: &str) -> String {
    static LANGUAGE: LazyLock<Language> = LazyLock::new(|| Language::chosen(FRENCH));
    LANGUAGE.say(text)
}

/// Why a file is not shown, for a person.
pub fn reason(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::Locked => "Its password opens it. Preview does not keep it.",
        Trouble::Broken => "It is damaged, or it is neither a picture nor a PDF.",
        Trouble::Empty => "It has no pages.",
        Trouble::Large => "It has more than 100,000 pages.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every text that the app says, as it stands in the code.
    fn texts() -> Vec<String> {
        let code = [
            include_str!("bar.rs"),
            include_str!("find.rs"),
            include_str!("start.rs"),
            include_str!("window.rs"),
            include_str!("lib.rs"),
        ];
        let said = |code: &str| -> Vec<String> {
            let pieces = code.split("say(\"").skip(1);
            pieces
                .map(|piece| piece.split('"').next().unwrap().to_owned())
                .collect()
        };
        code.into_iter().flat_map(said).collect()
    }

    #[test]
    fn every_text_has_a_french_one() {
        let french = Language::new("fr", FRENCH);
        let texts = texts();
        assert!(texts.len() > 10, "{texts:?}");
        let reasons = [Trouble::Locked, Trouble::Broken, Trouble::Empty, Trouble::Large].map(reason);
        for text in texts.iter().map(String::as_str).chain(reasons) {
            // The one word that is the same in both.
            assert_ne!(french.say(text), text);
        }
        assert_eq!(french.say("Page 3 of 12, 75 %"), "Page 3 sur 12, 75\u{a0}%");
        assert_eq!(french.say("bill.pdf is locked"), "bill.pdf est protégé");
    }
}
