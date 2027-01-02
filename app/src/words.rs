// SPDX-License-Identifier: GPL-3.0-or-later
//! What the app says, in the language of the person.

use std::sync::LazyLock;

use beonux_preview_core::ask::Trouble;
use beonux_texts::Language;

const FRENCH: &str = include_str!("../languages/fr.txt");

static LANGUAGE: LazyLock<Language> = LazyLock::new(|| Language::chosen(FRENCH));

/// A text of the app in the language of the person.
pub fn say(text: &str) -> String {
    LANGUAGE.say(text)
}

/// Whether the person reads French.
pub fn is_french() -> bool {
    LANGUAGE.is_other()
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
    use beonux_preview_core::info::Fact;

    use super::*;

    /// Every text that the app says, as it stands in the code.
    fn texts() -> Vec<String> {
        let code = [
            include_str!("about.rs"),
            include_str!("bar.rs"),
            include_str!("card.rs"),
            include_str!("find.rs"),
            include_str!("start.rs"),
            include_str!("tell.rs"),
            include_str!("window.rs"),
            include_str!("lib.rs"),
            include_str!("window/whole.rs"),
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
        let facts = Fact::ALL.map(crate::about::label);
        let panel = ["Name", "Size", "Number of pages", "Print…", "Open with another app…"];
        for text in texts
            .iter()
            .map(String::as_str)
            .chain(reasons)
            .chain(facts)
            .chain(panel)
        {
            // The one word that is the same in both.
            assert_ne!(french.say(text), text);
        }
        assert_eq!(french.say("Page 3 of 12, 75%"), "Page 3 sur 12, 75\u{a0}%");
        assert_eq!(french.say("80%"), "80\u{a0}%");
        assert_eq!(french.say("bill.pdf is locked"), "bill.pdf est protégé");
        // The entry of the app names itself with the same words, and the same kinds of file.
        let entry = include_str!("../../share/org.beonux.Preview.desktop");
        assert!(entry.contains(&format!("\nName[fr]={}\n", french.say("Preview"))));
        let kinds = crate::window::KINDS.join(";");
        assert!(entry.contains(&format!("\nMimeType={kinds};\n")));
        assert_eq!(french.say("48.85820° N, 2.29450° W"), "48,85820° N, 2,29450° O");
    }
}
