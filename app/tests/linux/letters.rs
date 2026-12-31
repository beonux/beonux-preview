// SPDX-License-Identifier: GPL-3.0-or-later
//! Searching, choosing and copying letters, by mouse, finger and key.

use beonux_preview::sheet::Sheet;

use super::*;

/// One line of large letters near the top of each page.
fn file(lines: &[&str]) -> Vec<u8> {
    let drawing = |line: &&str| format!("BT /F 60 Tf 50 700 Td ({line}) Tj ET");
    drawn(&lines.iter().map(drawing).collect::<Vec<_>>())
}

fn sheet(seen: &Seen) -> Sheet {
    seen.sheet().downcast().unwrap()
}

fn act(seen: &Seen, name: &str) {
    gio::prelude::ActionGroupExt::activate_action(&action_group(seen), name, None);
}

/// The field of the search, when its row has moved in.
fn search_field(seen: &Seen) -> gtk::SearchEntry {
    until("the row is there", || !seen.parts::<gtk::SearchEntry>().is_empty());
    seen.parts().remove(0)
}

/// Open the file and wait until its letters are there.
fn open(app: &gtk::Application, lines: &[&str]) -> Seen {
    let seen = Seen::open(app, "Words.pdf", &file(lines));
    until("the page is shown", || seen.parts::<gtk::Button>().len() > 5);
    until("its letters are there", || sheet(&seen).has_letters());
    until("the page has its size", || seen.sheet().width() > 1);
    until("they can be chosen", || {
        act(&seen, "choose-all");
        sheet(&seen).chosen().is_some()
    });
    seen
}

/// A place in the first line of the first page: 0 is its left end, 1 the right end of the page.
fn at(seen: &Seen, across: f64) -> (f64, f64) {
    let sheet = seen.sheet();
    let (width, height) = (f64::from(sheet.width()), f64::from(sheet.height()));
    let page = height * 0.75;
    ((width - page) / 2.0 + page * across, height * 0.1)
}

pub fn search(app: &gtk::Application) {
    let seen = open(app, &["one two", "none", "two Two", "last"]);
    seen.press("Search in this file");
    let field = search_field(&seen);
    assert!(!seen.button("The next place").is_sensitive());
    field.set_text("TWO");
    seen.wait_for("1 of 3");
    field.emit_activate();
    seen.wait_for("2 of 3");
    seen.wait_for("3 of 4");
    // The place that is shown has a stronger colour than the others.
    let coloured = |seen: &Seen| {
        let places = (20..80).map(|at| seen.colour(at as f32 / 100.0, 0.42));
        places.filter(|colour| colour[0] == 255 && colour[2] < 200).count()
    };
    until("a mark at the golden section", || coloured(&seen) > 0);
    seen.press("The place before");
    seen.wait_for("1 of 3");
    seen.press("The place before");
    seen.wait_for("3 of 3");
    seen.press("The next place");
    seen.wait_for("1 of 3");
    for (words, said) in [("zebra", "Nothing found"), ("last", "1 of 1"), ("t", "4 of 4")] {
        field.set_text(words);
        seen.wait_for(said);
    }
    // Typed and ended at once: GTK tells of the last word only after the row is away.
    field.set_text("two");
    field.emit_by_name::<()>("stop-search", &[]);
    assert_eq!(sheet(&seen).found(), None);
    until("the row is gone", || seen.parts::<gtk::SearchEntry>().is_empty());
    std::thread::sleep(Duration::from_millis(200));
    until("the marks are gone", || coloured(&seen) == 0);
    assert_eq!(sheet(&seen).found(), None);
    seen.close(app);

    let line = format!("({}) Tj 0 -20 Td ", "e".repeat(180));
    let many = format!("BT /F 5 Tf 50 700 Td {} ET", line.repeat(30));
    let seen = Seen::open(app, "Many.pdf", &drawn(&[many.clone(), many]));
    seen.wait_for("1 of 2");
    act(&seen, "search");
    search_field(&seen).set_text("e");
    seen.wait_for("1 of 10000 or more");
    seen.close(app);
}

fn is_on_the_clipboard(seen: &Seen, wanted: &str) {
    let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let into = std::rc::Rc::clone(&copied);
    seen.0
        .clipboard()
        .read_text_async(gio::Cancellable::NONE, move |words| {
            into.replace(words.unwrap().unwrap().into());
        });
    until("it is on the clipboard", || *copied.borrow() == wanted);
}

pub fn mouse(app: &gtk::Application) {
    let seen = open(app, &["Beonux Preview"]);
    let sheet = sheet(&seen);
    let controllers = sheet.observe_controllers();
    let mut controllers = controllers.iter::<glib::Object>().flatten();
    let drag = controllers.find(|one| one.is::<gtk::GestureDrag>()).unwrap();
    let (x, y) = at(&seen, 0.0);
    drag.emit_by_name::<()>("drag-begin", &[&x, &y]);
    assert_eq!(sheet.chosen(), None, "a click chooses nothing");
    let copy = |seen: &Seen| {
        seen.parts::<gtk::Button>()
            .iter()
            .any(|button| button.label().is_some())
    };
    until("nothing can be copied", || !copy(&seen));
    // Without a real mouse the drag has no beginning, so this is from the corner.
    drag.emit_by_name::<()>("drag-update", &[&at(&seen, 0.99).0, &y]);
    assert_eq!(sheet.chosen().unwrap(), "Beonux Preview");
    until("Copy is shown", || copy(&seen));
    let height = || seen.button("Copy").compute_bounds(&seen.0).unwrap().height();
    until("Copy has room for a finger", || height() >= 44.0);
    seen.press("Copy");
    is_on_the_clipboard(&seen, "Beonux Preview");
    sheet.hover(at(&seen, 0.1));
    assert_eq!(sheet.cursor().unwrap().name().unwrap(), "text");
    // With Shift it goes on from where it began.
    sheet.press(false, true, at(&seen, 0.0));
    assert_eq!(sheet.chosen().unwrap(), "B");
    seen.close(app);
}

pub fn finger(app: &gtk::Application) {
    let seen = open(app, &["Beonux Preview"]);
    let sheet = sheet(&seen);
    sheet.press(true, false, at(&seen, 0.1));
    sheet.release(true, 1, at(&seen, 0.1));
    assert_eq!(sheet.chosen(), None, "a tap ends the choice");
    sheet.press(true, false, at(&seen, 0.1));
    sheet.move_on(true, at(&seen, 0.9));
    assert_eq!(sheet.chosen(), None, "a finger that moves at once scrolls");
    let controllers = sheet.observe_controllers();
    let mut all = (0..controllers.n_items()).filter_map(|at| controllers.item(at));
    let rest = all.find(|one| one.is::<gtk::GestureLongPress>()).unwrap();
    let (x, y) = at(&seen, 0.2);
    rest.emit_by_name::<()>("pressed", &[&x, &y]);
    assert_eq!(sheet.chosen().unwrap(), "Beonux");
    sheet.move_on(true, at(&seen, 0.99));
    assert_eq!(sheet.chosen().unwrap(), "Beonux Preview");
    sheet.release(true, 1, at(&seen, 0.99));
    assert_eq!(
        sheet.chosen().unwrap(),
        "Beonux Preview",
        "it stays when the finger is lifted"
    );
    seen.close(app);
}

pub fn clicks_and_keys(app: &gtk::Application) {
    let seen = open(app, &["Beonux Preview", "next"]);
    let sheet = sheet(&seen);
    let controllers = sheet.observe_controllers();
    let mut all = (0..controllers.n_items()).filter_map(|at| controllers.item(at));
    let click = all.find(|one| one.type_() == gtk::GestureClick::static_type()).unwrap();
    let (x, y) = at(&seen, 0.9);
    click.emit_by_name::<()>("released", &[&2, &x, &y]);
    assert_eq!(sheet.chosen().unwrap(), "Preview");
    act(&seen, "choose-all");
    assert_eq!(sheet.chosen().unwrap(), "Beonux Preview");
    // The choice stays when its page is not seen any more, and also when the page turns.
    act(&seen, "forward");
    act(&seen, "turn");
    seen.wait_for("2 of 2");
    assert_eq!(sheet.chosen().unwrap(), "Beonux Preview");
    // A pointer that goes on over another page changes nothing, and a new click there does.
    sheet.move_on(false, at(&seen, 0.9));
    assert_eq!(sheet.chosen().unwrap(), "Beonux Preview");
    until("two clicks choose there, once its letters are read", || {
        sheet.release(false, 2, at(&seen, 0.9));
        sheet.chosen().as_deref() == Some("next")
    });
    sheet.move_on(false, at(&seen, 0.1));
    assert_ne!(sheet.chosen().unwrap(), "Beonux Preview");
    seen.close(app);
}
