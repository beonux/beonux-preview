// SPDX-License-Identifier: GPL-3.0-or-later
//! The window in each of its widths: nothing is cut off.

use beonux_preview::words::say;

use super::*;

/// Every button and every text that is seen lies inside the window.
fn all_fits(seen: &Seen, at: &str) {
    // GTK gives the places a little later than the width. What is still cut off after a second stays so.
    let end = Instant::now() + Duration::from_millis(100);
    until("the parts have their places", || Instant::now() > end);
    let end = end + Duration::from_secs(1);
    until("all lies in the window", || {
        cut_off(seen).is_empty() || Instant::now() > end
    });
    let cut = cut_off(seen);
    assert!(cut.is_empty(), "{at}: {cut:#?}");
}

fn cut_off(seen: &Seen) -> Vec<String> {
    let width = seen.0.width() as f32;
    let widgets = all(seen.0.upcast_ref()).into_iter();
    let widgets =
        widgets.filter(|one| one.is::<gtk::Button>() || one.is::<gtk::Label>() || one.is::<gtk::SearchEntry>());
    let cut = widgets.filter(|one| one.is_mapped()).filter_map(|one| {
        let place = one.compute_bounds(&seen.0).unwrap();
        let is_in = place.x() >= -0.5 && place.x() + place.width() <= width + 0.5;
        (!is_in).then(|| format!("{:?} {place:?}", one.tooltip_text()))
    });
    cut.collect()
}

/// Save what the window looks like, when somebody wants to see it.
fn shoot(seen: &Seen, name: &str) {
    let Some(folder) = std::env::var_os("SHOTS") else {
        return;
    };
    let (width, height) = (f64::from(seen.0.width()), f64::from(seen.0.height()));
    let snapshot = gtk::Snapshot::new();
    snapshot.scale(2.0, 2.0);
    gtk::WidgetPaintable::new(Some(&seen.0)).snapshot(&snapshot, width, height);
    // GTK gives nothing while it draws.
    let Some(node) = snapshot.to_node() else { return };
    let texture = seen.0.renderer().unwrap().render_texture(node, None);
    let language = std::env::var("LC_ALL").unwrap_or_default();
    let file = format!("{}-{name}.png", language.get(..2).unwrap_or("en"));
    texture.save_to_png(std::path::Path::new(&folder).join(file)).unwrap();
}

/// A quarter of a screen of 1280 points is 304 wide, and half of it is 620. There the buttons at
/// the end of the bar were once cut off.
pub fn every(app: &gtk::Application) {
    let seen = Seen::open(
        app,
        "Long.pdf",
        &drawn(&vec!["BT /F 60 Tf 50 700 Td (two) Tj ET".to_owned(); 12]),
    );
    seen.wait_for(&say("1 of 12"));
    until("there is something to search", || {
        seen.button(&say("Search in this file")).is_visible()
    });
    let mut rows = Vec::new();
    for width in [987, 612, 420, 302, 987] {
        seen.0.set_default_size(width, 610);
        until("the window has this width", || seen.0.width() == width);
        all_fits(&seen, &format!("{width}"));
        shoot(&seen, &format!("{width}"));
        rows.push(
            all(seen.0.upcast_ref())
                .iter()
                .find(|one| one.has_css_class("bar"))
                .unwrap()
                .height(),
        );
        seen.press(&say("Search in this file"));
        until("the row is there", || !seen.parts::<gtk::SearchEntry>().is_empty());
        seen.parts::<gtk::SearchEntry>()[0].set_text("two");
        seen.wait_for(&say("1 of 12"));
        let end = Instant::now() + Duration::from_millis(400);
        until("the row has moved in", || Instant::now() > end);
        all_fits(&seen, &format!("search at {width}"));
        shoot(&seen, &format!("{width}-search"));
        seen.press(&say("About this file, print"));
        all_fits(&seen, &format!("about at {width}"));
        shoot(&seen, &format!("{width}-about"));
        seen.press(&say("About this file, print"));
        seen.press(&say("End the search"));
        assert_eq!(seen.0.width(), width);
    }
    assert!(rows[0] < rows[1] && rows[1] == rows[2] && rows[2] < rows[3], "{rows:?}");
    assert_eq!(rows[0], rows[4], "all in one row again");
    seen.close(app);
}

/// Run this with the largest letters that System Settings offers.
fn with_large_letters(attempt: impl FnOnce()) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    settings.set_gtk_xft_dpi(usual * 3 / 2);
    attempt();
    settings.set_gtk_xft_dpi(usual);
}

pub fn large(app: &gtk::Application) {
    with_large_letters(|| every(app));
}

pub fn room_for_a_finger(app: &gtk::Application) {
    let seen = Seen::open(app, "Two.pdf", &pdf(2));
    seen.wait_for("1 of 2");
    until("the buttons have their size", || seen.button("Larger").width() > 0);
    let buttons = seen.parts::<gtk::Button>();
    assert_eq!(buttons.len(), 9);
    for button in buttons {
        let name = name(&button);
        // With its padding, which `width` leaves out.
        let edge = button.compute_bounds(&seen.0).unwrap();
        assert!(edge.width() >= 44.0 && edge.height() >= 44.0, "{name}: {edge:?}");
    }
    seen.close(app);
}
