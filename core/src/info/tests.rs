// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn facts_come_back_as_they_were() {
    let facts: Vec<(Fact, String)> = Fact::ALL
        .into_iter()
        .map(|fact| (fact, format!("Été {}", fact as u8)))
        .collect();
    assert_eq!(read(&write(&facts)), Some(facts));
    assert_eq!(read(&[]), Some(Vec::new()));
}

#[test]
fn a_text_becomes_one_plain_line() {
    let fact = |text: &str| read(&write(&[(Fact::Title, text.to_owned())])).unwrap();
    assert_eq!(fact(" The\n long\u{202e} way\0 ")[0].1, "The long way");
    assert_eq!(fact(" \n\u{200b}"), Vec::new());
    assert_eq!(fact(&"é".repeat(2_000))[0].1, "é".repeat(512));
}

#[test]
fn what_is_no_fact_gives_nothing() {
    let one = write(&[(Fact::Author, "Ada".to_owned())]);
    assert_eq!(read(&[&one[..], &one].concat()), None, "one fact twice");
    for end in 1..one.len() {
        assert_eq!(read(&one[..end]), None, "{end}");
    }
    let of = |number: u64, text: &str| {
        let mut writer = Writer::default();
        writer.add_number(number);
        writer.add_text(text, LONG);
        writer.bytes()
    };
    assert_eq!(read(&of(9, "x")), None);
    assert_eq!(read(&of(0, "\n")), None);
}
