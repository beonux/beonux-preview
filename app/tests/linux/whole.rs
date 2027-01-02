// SPDX-License-Identifier: GPL-3.0-or-later
//! What the file says about itself, its links, and all of it on paper.

use beonux_preview::sheet::Sheet;

use super::*;

/// Two pages of 600 by 800. On the first one a link stands at the top and one in the middle.
fn file() -> Vec<u8> {
    let page = |more: &str| format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 800]{more}>>");
    let link = |place: &str, to: &str| format!("<</Type/Annot/Subtype/Link/Rect[{place}]{to}>>");
    let links = [
        link(
            "0 700 600 800",
            "/A<</S/URI/URI(https://bank.example@other.example/login)>>",
        ),
        link("0 350 600 450", "/Dest[4 0 R/Fit]"),
    ];
    file_of(
        &[
            "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
            "<</Type/Pages/Kids[3 0 R 4 0 R]/Count 2>>".to_owned(),
            page(&format!("/Annots[{}]", links.concat())),
            page(""),
            "<</Title(The long way)/CreationDate(D:20261229140500Z)>>".to_owned(),
        ],
        "/Info 5 0 R",
    )
}

/// The Beonux symbol at the top left, and the lines behind it.
pub fn open_menu(seen: &Seen, lines: &[&str]) -> (gtk::MenuButton, Vec<gtk::Button>) {
    let mut bees = seen.parts::<gtk::MenuButton>().into_iter();
    let bee = bees.next().unwrap();
    until("it has its place", || bee.is_mapped() && bee.width() > 0);
    let place = bee.compute_bounds(&seen.0).unwrap();
    assert_eq!((place.x(), place.y()), (13.0, 5.0), "top left on each page");
    bee.popup();
    let parts = all(bee.popover().unwrap().upcast_ref()).into_iter();
    let rows: Vec<gtk::Button> = parts.filter_map(|part| part.downcast().ok()).collect();
    let does: Vec<_> = rows.iter().filter_map(|row| row.action_name()).collect();
    assert_eq!(does, lines);
    assert!(rows.iter().all(|row| row.is_sensitive()));
    (bee, rows)
}

fn act(seen: &Seen, name: &str) {
    gio::prelude::ActionGroupExt::activate_action(&action_group(seen), name, None);
}

fn sheet(seen: &Seen) -> Sheet {
    seen.sheet().downcast().unwrap()
}

/// Open the file and wait until its links are there.
fn open(app: &gtk::Application) -> Seen {
    let seen = Seen::open(app, "Way.pdf", &file());
    seen.wait_for("1 of 2");
    until("its links are there", || {
        act(&seen, "next-link");
        sheet(&seen).link().is_some()
    });
    seen.wait_for("Open other.example?");
    let title = seen
        .parts::<gtk::Label>()
        .into_iter()
        .find(|label| label.label() == "Open other.example?");
    assert_eq!(title.unwrap().accessible_role(), gtk::AccessibleRole::Heading);
    act(&seen, "away");
    seen
}

fn room_for_a_finger(seen: &Seen, names: &[&str]) {
    for name in names {
        let height = || seen.button(name).compute_bounds(&seen.0).unwrap().height();
        until("the button has room for a finger", || height() >= 44.0);
    }
}

/// The window on the app itself, over that of the file.
pub fn tell(app: &gtk::Application) {
    let seen = open(app);
    act(&seen, "about");
    let windows = gtk::Window::list_toplevels().into_iter();
    let mut windows = windows.filter_map(|window| window.downcast::<gtk::Window>().ok());
    let window = windows.find(|window| window.is_modal() && window.is_visible()).unwrap();
    assert_eq!(window.title().as_deref(), Some("About Preview"));
    window.close();
    assert!(!window.is_visible());
    seen.close(app);
}

/// The Beonux menu opens actions, the user guide, and quits the app.
pub fn menu(app: &gtk::Application) {
    let seen = Seen::open(app, "menu.pdf", &pdf(1));
    let turns = |button: &gtk::Button| button.tooltip_text().is_some_and(|name| name == "Turn to the right");
    until("the page is there", || seen.parts::<gtk::Button>().iter().any(turns));
    let actions = [
        "win.open",
        "win.print",
        "win.info",
        "win.guide",
        "win.about",
        "app.quit",
    ];
    let (bee, rows) = open_menu(&seen, &actions);
    rows[2].emit_clicked();
    until("the panel about the file", || seen.says("Print…"));
    assert!(!bee.is_active(), "the menu is closed again");
    let (bee, rows) = open_menu(&seen, &actions);
    rows[3].emit_clicked();
    assert!(!bee.is_active(), "the menu closes after choosing the user guide");
    let windows = gtk::Window::list_toplevels().into_iter();
    let mut windows = windows.filter_map(|window| window.downcast::<gtk::Window>().ok());
    let guide = windows
        .find(|window| window.title().as_deref() == Some("Preview User Guide") && window.is_visible())
        .unwrap();
    guide.close();
    assert!(!guide.is_visible());
    seen.close(app);
    let quit_app = beonux_preview::app();
    quit_app.set_application_id(None);
    quit_app.set_flags(quit_app.flags() | gio::ApplicationFlags::NON_UNIQUE);
    quit_app.register(gio::Cancellable::NONE).unwrap();
    quit_app.activate();
    assert_eq!(quit_app.windows().len(), 1);
    gio::prelude::ActionGroupExt::activate_action(&quit_app, "quit", None);
    until("quit closes the window", || quit_app.windows().is_empty());
}

pub fn about(app: &gtk::Application) {
    let seen = open(app);
    assert!(!seen.says("Title"));
    seen.parts::<gtk::ToggleButton>()
        .iter()
        .find(|button| name(button.upcast_ref()) == "About this file, print")
        .unwrap()
        .emit_clicked();
    for said in [
        "Name",
        "Size",
        "Number of pages",
        "Kind",
        "PDF",
        "Title",
        "The long way",
        "Made on",
        "29 December 2026, 14:05",
    ] {
        assert!(seen.says(said), "{said}");
    }
    room_for_a_finger(&seen, &["Print…", "Open with another app…"]);
    act(&seen, "away");
    assert!(!seen.says("Title"));
    act(&seen, "info");
    assert!(seen.says("Title"));
    // Nothing in this test can open it, or a window asks. Neither may stop the app.
    seen.press("Open with another app…");
    act(&seen, "info");
    // With nothing else to put away, Escape ends the search.
    act(&seen, "search");
    act(&seen, "away");
    until("the row is gone", || seen.parts::<gtk::SearchEntry>().is_empty());
    seen.close(app);
}

pub fn photo(app: &gtk::Application) {
    let photo = include_bytes!("../../../reader/tests/files/place.jpg");
    let seen = Seen::open(app, "Place.jpg", photo);
    seen.wait_for("100%");
    act(&seen, "info");
    for said in ["Camera", "Beonux Test camera", "Taken on", "48.85820° N, 2.29450° W"] {
        assert!(seen.says(said), "{said}");
    }
    assert!(!seen.says("Number of pages"));
    act(&seen, "next-link");
    assert_eq!(sheet(&seen).link(), None);
    seen.close(app);
}

pub fn links(app: &gtk::Application) {
    let seen = open(app);
    let sheet = sheet(&seen);
    until("the page has its size", || sheet.width() > 1);
    let (width, height) = (f64::from(sheet.width()), f64::from(sheet.height()));
    let (top, middle, below) = (
        (width / 2.0, height * 0.05),
        (width / 2.0, height / 2.0),
        (width / 2.0, height * 0.8),
    );
    let cursor = |at| {
        sheet.hover(at);
        sheet.cursor().and_then(|cursor| cursor.name())
    };
    assert_eq!(cursor(top).as_deref(), Some("pointer"));
    assert_eq!(cursor(below), None);
    assert_eq!(cursor((2.0, top.1)), None, "beside the page there is no link");
    sheet.release(false, 1, below);
    assert_eq!(sheet.link(), None);
    for finger in [true, false] {
        sheet.press(finger, false, top);
        sheet.release(finger, 1, top);
        // It says whose address it is, and not whom it pretends to be.
        seen.wait_for("Open other.example?");
        assert!(seen.says("https://bank.example@other.example/login"));
        room_for_a_finger(&seen, &["Open", "Not now"]);
        seen.press("Not now");
        assert!(!seen.says("Open other.example?"));
        assert_eq!(sheet.link(), None);
    }
    sheet.release(false, 1, top);
    seen.wait_for("Open other.example?");
    seen.press("Open");
    assert_eq!(sheet.link(), None);
    // No app opens it here, and that is said.
    seen.wait_for("No app opens this address.");
    seen.press("Close");
    // One inside of the file is followed at once.
    sheet.release(true, 1, middle);
    seen.wait_for("2 of 2");
    seen.close(app);
}

pub fn link_keys(app: &gtk::Application) {
    let seen = open(app);
    act(&seen, "follow");
    assert!(seen.says("1 of 2"), "there is nothing to follow");
    act(&seen, "next-link");
    seen.wait_for("Open other.example?");
    act(&seen, "next-link");
    seen.wait_for("Go to page 2?");
    act(&seen, "next-link");
    seen.wait_for("Open other.example?");
    act(&seen, "next-link");
    seen.wait_for("Go to page 2?");
    seen.press("Go");
    seen.wait_for("2 of 2");
    seen.close(app);
}

/// The files for a printer that this process has now.
fn papers() -> usize {
    let start = format!("beonux-preview-{}-", std::process::id());
    let all = std::fs::read_dir(std::env::temp_dir()).unwrap();
    all.filter(|file| file.as_ref().unwrap().file_name().to_string_lossy().starts_with(&start))
        .count()
}

pub fn print(app: &gtk::Application) {
    let seen = open(app);
    act(&seen, "print");
    assert!(seen.says("Preparing the pages for the printer…"));
    act(&seen, "print");
    assert_eq!(papers(), 1, "it is prepared once");
    until("the window for the printer", || gtk::Window::list_toplevels().len() > 1);
    assert!(!seen.says("Preparing the pages for the printer…"));
    for window in gtk::Window::list_toplevels() {
        let window: gtk::Window = window.downcast().unwrap();
        if window != seen.0 {
            window.close();
        }
    }
    until("nothing is left on the disk", || papers() == 0);
    // The pages can be turned again.
    act(&seen, "forward");
    seen.wait_for("2 of 2");
    seen.close(app);
}

pub fn no_print(app: &gtk::Application) {
    app.activate();
    let empty = Seen(app.windows().remove(0));
    act(&empty, "print");
    act(&empty, "next-link");
    assert_eq!(papers(), 0, "there is nothing to print");
    empty.close(app);

    let page = format!("BT /F 8 Tf 9 9 Td {} ET", "(word) Tj ".repeat(500));
    let seen = Seen::open(app, "Long.pdf", &drawn(&vec![page; 400]));
    seen.wait_for("1 of 400");
    act(&seen, "print");
    // What a person reads, and not what the sheet knows: a fast computer may be a page further already.
    until("it says how far it is", || {
        let labels = seen.parts::<gtk::Label>();
        let mut pages = labels
            .iter()
            .filter_map(|label| label.text().strip_suffix(" of 400")?.parse().ok());
        pages.any(|page: usize| page > 5)
    });
    seen.press("Stop");
    assert_eq!((papers(), sheet(&seen).printing()), (0, None));
    act(&seen, "forward");
    seen.wait_for("2 of 400");
    until("its letters are there", || {
        act(&seen, "choose-all");
        sheet(&seen).chosen().is_some()
    });
    // Somebody else has files with the names that come next. They are not touched.
    let name = |number| std::env::temp_dir().join(format!("beonux-preview-{}-{number}.pdf", std::process::id()));
    (0..99).for_each(|number| std::fs::write(name(number), "theirs").unwrap());
    act(&seen, "print");
    seen.wait_for("The pages could not be prepared");
    seen.press("Close");
    for number in 0..99 {
        assert_eq!(std::fs::read(name(number)).unwrap(), b"theirs");
        std::fs::remove_file(name(number)).unwrap();
    }
    // A disk without room, as Linux offers one for tests.
    sheet(&seen).print(
        std::fs::File::options().write(true).open("/dev/full").unwrap(),
        u64::MAX,
    );
    seen.wait_for("The pages could not be prepared");
    seen.press("Close");
    seen.close(app);
}

/// Whoever says the links of a page again and again fills no memory with them: the last ones count.
pub fn said_twice(app: &gtk::Application) {
    let seen = Seen::open(app, "Any.pdf", hostile::LINKS_TWICE.as_bytes());
    seen.wait_for("1 of 3");
    let sheet = sheet(&seen);
    let middle = || (f64::from(sheet.width()) / 2.0, f64::from(sheet.height()) / 2.0);
    until("the links are there", || {
        sheet.hover(middle());
        sheet.cursor().and_then(|cursor| cursor.name()).as_deref() == Some("pointer")
    });
    sheet.release(false, 1, middle());
    until("a page is shown", || !seen.says("1 of 3"));
    assert!(
        seen.says("3 of 3"),
        "the links that were said last are the ones that are kept"
    );
    seen.close(app);
}

/// Paper that does not end stops at the room that it was given.
pub fn long_paper(app: &gtk::Application) {
    const ROOM: u64 = 5 << 20;
    let seen = Seen::open(app, "Any.pdf", hostile::LONG_PAPER.as_bytes());
    seen.wait_for("1 of 3");
    let (mut read, write) = std::io::pipe().unwrap();
    let count = std::thread::spawn(move || std::io::copy(&mut read, &mut std::io::sink()).unwrap());
    let sheet = sheet(&seen);
    sheet.print(std::fs::File::from(std::os::fd::OwnedFd::from(write)), ROOM);
    until("it has stopped", || sheet.printing().is_none());
    assert!(
        count.join().unwrap() <= ROOM,
        "no more was written than there was room for"
    );
    seen.wait_for("The pages could not be prepared");
    seen.close(app);
}
