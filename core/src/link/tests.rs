// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn area(side: u32) -> Area {
    Area::new([side, side, side + 100, side + 50])
}

#[test]
fn only_the_web_and_mail_open() {
    for address in [
        "https://beonux.com/a?b=c#d",
        "HTTP://example.org",
        "mailto:ada@example.org",
    ] {
        assert_eq!(Link::out(area(0), address).unwrap().to, To::Address(address.to_owned()));
    }
    let long = format!("https://{}", "a".repeat(2_041));
    for address in [
        "",
        "https://",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "beonux.com",
        "https://exаmple.org", // The а is Cyrillic.
        "https://a b",
        "https://a\u{202e}b",
        "https://other.example\\@bank.example",
        "https:///",
        "mailto:?subject=x",
        "é",
        &long,
    ] {
        assert_eq!(Link::out(area(0), address), None, "{address}");
    }
}

#[test]
fn a_person_reads_whose_address_it_is() {
    for (address, whose) in [
        ("https://beonux.com", "beonux.com"),
        ("https://bank.example@other.example/login?bank.example", "other.example"),
        ("HTTP://a.example:8080#@bank.example", "a.example:8080"),
        ("mailto:ada@example.org?subject=a@b", "ada@example.org"),
    ] {
        assert_eq!(goes_to(address), whose);
        assert!(Link::out(area(0), address).is_some());
    }
}

#[test]
fn a_mail_link_that_names_more_than_one_person_does_not_open() {
    for address in [
        "mailto:ada@example.org?bcc=eve@example.org",
        "mailto:ada@example.org?subject=x&CC=eve@example.org",
        "mailto:ada@example.org?to=eve@example.org",
        "mailto:ada@example.org?b%63c=eve@example.org",
        "mailto:ada@example.org,eve@example.org",
        "mailto:ada@example.org%2Ceve@example.org",
        "MAILTO:ada@example.org;eve@example.org",
    ] {
        assert_eq!(Link::out(area(0), address), None, "{address}");
    }
    for address in [
        "mailto:ada@example.org?Subject=a&body=b",
        "https://example.org/?bcc=a,b",
    ] {
        assert!(Link::out(area(0), address).is_some(), "{address}");
    }
}

#[test]
fn a_link_is_found_under_the_finger_and_the_later_one_is_on_top() {
    let links = [
        Link::within(area(0), 1, 9).unwrap(),
        Link::within(area(40), 2, 9).unwrap(),
    ];
    assert_eq!(at(&links, [10, 10]).unwrap().to, To::Page(1));
    assert_eq!(at(&links, [60, 45]).unwrap().to, To::Page(2));
    assert_eq!(at(&links, [100, 45]).unwrap().to, To::Page(2));
    assert_eq!(at(&links, [10, 60]), None);
    assert_eq!(at(&[], [0, 0]), None);
}

#[test]
fn links_come_back_as_they_were() {
    let links = vec![
        Link::out(area(5), "https://beonux.com/").unwrap(),
        Link::within(area(7), 8, 9).unwrap(),
    ];
    assert_eq!(read(&write(3, &links), 9), Some((3, links)));
    assert_eq!(read(&write(0, &[]), 1), Some((0, Vec::new())));
    let many = vec![Link::within(area(7), 8, 9).unwrap(); MOST + 1];
    assert_eq!(read(&write(3, &many), 9).unwrap().1.len(), MOST);
}

#[test]
fn what_is_no_link_gives_nothing() {
    let link = Link::within(area(7), 8, 9).unwrap();
    let one = write(3, std::slice::from_ref(&link));
    for end in (0..one.len()).filter(|&end| end != 8) {
        assert_eq!(read(&one[..end], 9), None, "{end}");
    }
    assert_eq!(read(&one, 3), None, "no such page");
    assert_eq!(read(&one, 8), None, "it leads nowhere");
    let bad = Link {
        area: area(0),
        to: To::Address("file:///etc".to_owned()),
    };
    assert_eq!(read(&write(3, &[bad]), 9), None);
    let more = [write(3, &vec![link; MOST]), one[8..].to_vec()].concat();
    assert_eq!(read(&more, 9), None, "too many");
}
