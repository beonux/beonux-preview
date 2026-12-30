// SPDX-License-Identifier: GPL-3.0-or-later
//! The app as a person uses it, in a real GTK on a screen that nobody sees.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(not(target_os = "linux"), allow(missing_docs))]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use gtk::prelude::*;
    use gtk::{gdk, gio, glib, graphene};

    mod hostile;
    mod letters;
    mod whole;

    const LOCKED: &[u8] = include_bytes!("../../reader/tests/files/locked.pdf");

    type Try = fn(&gtk::Application);

    pub fn main() {
        if std::env::args().next().unwrap().ends_with("beonux-preview-reader") {
            return hostile::main();
        }
        // The app looks for its reader beside itself. Cargo puts it beside the app, and a test elsewhere.
        let beside = std::env::current_exe().unwrap().with_file_name("beonux-preview-reader");
        let _ = std::fs::remove_file(&beside);
        let reader = PathBuf::from(env!("CARGO_BIN_EXE_beonux-preview")).with_file_name("beonux-preview-reader");
        assert!(reader.exists(), "run `make window`, which builds the reader first");
        std::os::unix::fs::symlink(reader, &beside).unwrap();
        // `run` owns the main loop as long as the app lives. Here nothing runs, so it is owned here.
        let work = glib::MainContext::default();
        let owner = work.acquire().unwrap();
        let app = beonux_preview::app();
        app.set_flags(app.flags() | gio::ApplicationFlags::NON_UNIQUE);
        app.register(gio::Cancellable::NONE).unwrap();
        let tries: [(&str, Try); 24] = [
            ("without a file the window says how to open one", without_a_file),
            ("the first page is drawn in its colours", colours),
            ("every button has room for a finger", room_for_a_finger),
            ("the buttons turn pages, sizes and the page itself", buttons),
            ("a pinch and the wheel enlarge", pinch_and_wheel),
            ("a picture has no pages to turn", picture),
            ("a locked file opens with its password and no other", locked),
            ("a file that cannot be shown says why", refused),
            ("a closed window ends its reader", ends),
            ("a hostile reader cannot stop the window", hostile_reader),
            ("two pages are drawn at once", two_pages),
            ("without a reader the window says so", no_reader),
            ("the program itself starts", program),
            ("the panel says what is known about the file", whole::about),
            ("the Beonux symbol opens the menu of the file", menu),
            ("a photo says its day and its place", whole::photo),
            ("a link shows where it leads before it opens", whole::links),
            ("the keys reach every link", whole::link_keys),
            ("every page is prepared for the printer", whole::print),
            (
                "printing can be stopped, and says when there is no room",
                whole::no_print,
            ),
            ("words are found in the whole file", letters::search),
            ("a mouse chooses letters, and they are copied", letters::mouse),
            ("a finger chooses letters only after a rest", letters::finger),
            ("two clicks and the keys choose too", letters::clicks_and_keys),
        ];
        for (name, attempt) in tries {
            attempt(&app);
            println!("ok    {name}");
        }
        drop(owner);
        hostile::a_reader_is_heard_when_nobody_owns_the_loop(&app);
    }

    /// Let GTK work until this holds.
    fn until(what: &str, holds: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        while !holds() {
            assert!(Instant::now() < end, "still not: {what}");
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Everything in a widget that is seen.
    fn all(inside: &gtk::Widget) -> Vec<gtk::Widget> {
        let mut found = vec![inside.clone()];
        let mut child = inside.first_child();
        while let Some(widget) = child {
            if widget.is_child_visible() && widget.is_visible() {
                found.extend(all(&widget));
            }
            child = widget.next_sibling();
        }
        found
    }

    /// What a button is called. The menu has its name on the part around its button.
    fn name(button: &gtk::Button) -> glib::GString {
        let around = || button.parent()?.tooltip_text();
        button.tooltip_text().or_else(around).unwrap()
    }

    struct Seen(gtk::Window);

    impl Seen {
        fn open(app: &gtk::Application, name: &str, bytes: &[u8]) -> Self {
            let place = std::env::temp_dir().join(format!("{}-{name}", std::process::id()));
            std::fs::write(&place, bytes).unwrap();
            let seen = Self::open_at(app, &place);
            // The window holds the open file, not its name.
            std::fs::remove_file(place).unwrap();
            seen
        }

        fn open_at(app: &gtk::Application, place: &PathBuf) -> Self {
            app.open(&[gio::File::for_path(place)], "");
            Self(app.windows().remove(0))
        }

        fn parts<T: IsA<gtk::Widget>>(&self) -> Vec<T> {
            all(self.0.upcast_ref())
                .into_iter()
                .filter_map(|part| part.downcast().ok())
                .collect()
        }

        fn says(&self, text: &str) -> bool {
            self.parts::<gtk::Label>().iter().any(|label| label.label() == text)
        }

        fn wait_for(&self, text: &str) {
            until(text, || self.says(text));
        }

        fn button(&self, name: &str) -> gtk::Button {
            let mut buttons = self.parts::<gtk::Button>().into_iter();
            let named = |button: &gtk::Button| {
                button.tooltip_text().is_some_and(|text| text == name)
                    || button.label().is_some_and(|text| text == name)
            };
            buttons.find(named).unwrap_or_else(|| panic!("no button {name}"))
        }

        fn press(&self, name: &str) {
            self.button(name).emit_clicked();
        }

        fn sheet(&self) -> gtk::Widget {
            let mut parts = self.parts::<gtk::Widget>().into_iter();
            parts.find(|part| part.type_().name() == "BeonuxPreviewSheet").unwrap()
        }

        /// The colour in the middle of the window's pages, and the one of the page's upper left.
        fn colour(&self, across: f32, down: f32) -> [u8; 3] {
            let sheet = self.sheet();
            let (width, height) = (sheet.width() as f32, sheet.height() as f32);
            let snapshot = gtk::Snapshot::new();
            gtk::WidgetPaintable::new(Some(&sheet)).snapshot(&snapshot, width.into(), height.into());
            let Some(node) = snapshot.to_node() else { return [1; 3] };
            let room = graphene::Rect::new(0.0, 0.0, width, height);
            let texture = self.0.renderer().unwrap().render_texture(&node, Some(&room));
            let mut loader = gdk::TextureDownloader::new(&texture);
            loader.set_format(gdk::MemoryFormat::R8g8b8a8);
            let (bytes, row) = loader.download_bytes();
            let at = (height * down) as usize * row + (width * across) as usize * 4;
            [bytes[at], bytes[at + 1], bytes[at + 2]]
        }

        fn close(self, app: &gtk::Application) {
            self.0.close();
            until("the window is closed", || app.windows().is_empty());
        }
    }

    fn menu(app: &gtk::Application) {
        let seen = Seen::open(app, "menu.pdf", &pdf(1));
        until("the bar is there", || !seen.parts::<gtk::MenuButton>().is_empty());
        let bee = seen.parts::<gtk::MenuButton>().remove(0);
        let place = bee.compute_bounds(&seen.0).unwrap();
        assert!(place.x() < 21.0 && place.y() < 21.0, "top left: {place:?}");
        bee.popup();
        let popover = bee.popover().unwrap();
        let rows: Vec<gtk::Button> = all(popover.upcast_ref())
            .into_iter()
            .filter_map(|part| part.downcast().ok())
            .collect();
        let does: Vec<_> = rows.iter().filter_map(|row| row.action_name()).collect();
        assert_eq!(does, ["win.open", "win.print", "win.about"]);
        assert!(rows.iter().all(|row| row.is_sensitive()));
        rows[2].emit_clicked();
        until("the panel about the file", || seen.says("Print…"));
        assert!(!bee.is_active(), "the menu is closed again");
        seen.close(app);
    }

    /// A PDF whose pages have a red upper half and a blue lower one.
    fn pdf(count: usize) -> Vec<u8> {
        drawn(&vec![
            "0 0 1 rg 0 0 600 800 re f 1 0 0 rg 0 400 600 400 re f".to_owned();
            count
        ])
    }

    /// A PDF with these drawings on pages of 600 by 800, and a font F.
    fn drawn(drawings: &[String]) -> Vec<u8> {
        let mut objects = vec!["<</Type/Catalog/Pages 2 0 R>>".to_owned(), String::new()];
        let mut kids = String::new();
        let count = drawings.len();
        for drawing in drawings {
            objects.push(format!("<</Length {}>>stream\n{drawing}\nendstream", drawing.len()));
            let font = "/Resources<</Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>>>>>";
            let page = format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 800]{font}/Contents");
            objects.push(format!("{page} {} 0 R>>", objects.len()));
            kids += &format!("{} 0 R ", objects.len());
        }
        objects[1] = format!("<</Type/Pages/Kids[{kids}]/Count {count}>>");
        file_of(&objects, "")
    }

    /// A PDF with these objects, the first of which is its catalogue.
    fn file_of(objects: &[String], more: &str) -> Vec<u8> {
        let mut file = "%PDF-1.4\n".to_owned();
        let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
        for (number, object) in objects.iter().enumerate() {
            table += &format!("{:010} 00000 n \n", file.len());
            file += &format!("{} 0 obj{object}endobj\n", number + 1);
        }
        let start = file.len();
        let end = format!(
            "trailer<</Size {}/Root 1 0 R{more}>>\nstartxref\n{start}\n%%EOF\n",
            objects.len() + 1
        );
        (file + &table + &end).into_bytes()
    }

    fn without_a_file(app: &gtk::Application) {
        app.activate();
        let seen = Seen(app.windows().remove(0));
        seen.wait_for("Open a picture or a PDF");
        gio::prelude::ActionGroupExt::activate_action(&action_group(&seen), "forward", None);
        seen.press("Open…");
        until("the window to choose a file", || {
            gtk::Window::list_toplevels().len() > 1
        });
        for window in gtk::Window::list_toplevels() {
            let window: gtk::Window = window.downcast().unwrap();
            if window != seen.0 {
                window.close();
            }
        }
        until("it is closed", || gtk::Window::list_toplevels().len() == 1);
        assert!(seen.says("Open a picture or a PDF"), "nothing was chosen");
        seen.close(app);
    }

    fn colours(app: &gtk::Application) {
        let seen = Seen::open(app, "Two.pdf", &pdf(2));
        assert!(seen.0.title().unwrap().ends_with("Two.pdf"));
        seen.wait_for("1 of 2");
        until("red above", || seen.colour(0.5, 0.2) == [255, 0, 0]);
        until("blue below", || seen.colour(0.5, 0.8) == [0, 0, 255]);
        // The page beside it shows nothing of the paper.
        assert_ne!(seen.colour(0.02, 0.5), [255; 3]);
        seen.close(app);
    }

    fn room_for_a_finger(app: &gtk::Application) {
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

    fn buttons(app: &gtk::Application) {
        let seen = Seen::open(app, "Three.pdf", &pdf(3));
        seen.wait_for("1 of 3");
        assert!(!seen.button("Previous page").is_sensitive());
        seen.press("Next page");
        seen.wait_for("2 of 3");
        gio::prelude::ActionGroupExt::activate_action(&action_group(&seen), "forward", None);
        seen.wait_for("3 of 3");
        assert!(!seen.button("Next page").is_sensitive());
        gio::prelude::ActionGroupExt::activate_action(&action_group(&seen), "back", None);
        seen.wait_for("2 of 3");
        seen.press("Previous page");
        seen.wait_for("1 of 3");
        gio::prelude::ActionGroupExt::activate_action(&action_group(&seen), "plain", None);
        seen.wait_for("100 %");
        seen.press("Larger");
        seen.wait_for("128 %");
        seen.press("Smaller");
        seen.wait_for("100 %");
        seen.press("As wide as the window");
        until("the page fills the width", || seen.colour(0.01, 0.1) == [255, 0, 0]);
        seen.press("As wide as the window");
        until("the whole page is seen", || seen.colour(0.01, 0.1) != [255, 0, 0]);
        seen.press("Turn to the right");
        // The red half is on the right side now.
        until("red on the right", || seen.colour(0.7, 0.5) == [255, 0, 0]);
        assert_eq!(seen.colour(0.3, 0.5), [0, 0, 255]);
        seen.close(app);
    }

    fn action_group(seen: &Seen) -> gio::ActionGroup {
        seen.0.clone().dynamic_cast().unwrap()
    }

    fn pinch_and_wheel(app: &gtk::Application) {
        let seen = Seen::open(app, "Three.pdf", &pdf(3));
        gio::prelude::ActionGroupExt::activate_action(&action_group(&seen), "plain", None);
        seen.wait_for("1 of 3");
        gio::prelude::ActionGroupExt::activate_action(&action_group(&seen), "plain", None);
        seen.wait_for("100 %");
        let controllers = seen.sheet().observe_controllers();
        let all: Vec<glib::Object> = (0..controllers.n_items())
            .filter_map(|at| controllers.item(at))
            .collect();
        let pinch = all.iter().find(|one| one.is::<gtk::GestureZoom>()).unwrap();
        pinch.emit_by_name::<()>("begin", &[&None::<gdk::EventSequence>]);
        pinch.emit_by_name::<()>("scale-changed", &[&2.0]);
        seen.wait_for("200 %");
        pinch.emit_by_name::<()>("scale-changed", &[&0.5]);
        seen.wait_for("50 %");
        let pointer = all.iter().find(|one| one.is::<gtk::EventControllerMotion>()).unwrap();
        pointer.emit_by_name::<()>("motion", &[&50.0, &50.0]);
        let wheel = all.iter().find(|one| one.is::<gtk::EventControllerScroll>()).unwrap();
        assert!(
            !wheel.emit_by_name::<bool>("scroll", &[&0.0, &1.0]),
            "without Ctrl it scrolls"
        );
        let sheet: beonux_preview::sheet::Sheet = seen.sheet().downcast().unwrap();
        assert_eq!(
            sheet.turn_wheel(true, -1.0, Some((50.0, 50.0))),
            glib::Propagation::Stop
        );
        seen.wait_for("65 %");
        assert_eq!(sheet.turn_wheel(true, 0.0, None), glib::Propagation::Proceed);
        let bar = seen.sheet().property::<Option<gtk::Adjustment>>("vadjustment").unwrap();
        bar.set_value(bar.upper());
        seen.wait_for("3 of 3");
        assert!((bar.value() + bar.page_size() - bar.upper()).abs() < 1.0);
        seen.close(app);
    }

    fn picture(app: &gtk::Application) {
        let green = gdk::MemoryTexture::new(
            40,
            20,
            gdk::MemoryFormat::R8g8b8,
            &glib::Bytes::from_owned([0, 128, 0].repeat(800)),
            120,
        );
        let seen = Seen::open(app, "Green.png", &green.save_to_png_bytes());
        seen.wait_for("100 %");
        until("green", || seen.colour(0.5, 0.5) == [0, 128, 0]);
        assert_eq!(seen.parts::<gtk::Button>().len(), 6, "no buttons for pages");
        seen.close(app);
    }

    fn locked(app: &gtk::Application) {
        let seen = Seen::open(app, "Bill.pdf", LOCKED);
        let title = format!("{}-Bill.pdf is locked", std::process::id());
        seen.wait_for(&title);
        assert!(seen.says("Its password opens it. Preview does not keep it."));
        let field = seen.parts::<gtk::PasswordEntry>().remove(0);
        seen.press("Open");
        assert!(seen.says(&title), "an empty password is no try");
        // Far more than the reader takes, and it does not wait for ever.
        field.set_text(&"x".repeat(100_000));
        seen.press("Open");
        assert_eq!(field.text(), "", "it is not kept");
        seen.wait_for("This password does not open it. Try again.");
        field.set_text("sésame");
        field.emit_activate();
        seen.wait_for("100 %");
        seen.close(app);
    }

    fn refused(app: &gtk::Application) {
        for (name, bytes, reason) in [
            (
                "Torn.pdf",
                &b"%PDF-1.4\nnothing"[..],
                "It is damaged, or it is neither a picture nor a PDF.",
            ),
            ("Empty.pdf", &pdf(0), "It has no pages."),
        ] {
            let seen = Seen::open(app, name, bytes);
            seen.wait_for(reason);
            assert!(seen.says(&format!("{}-{name} cannot be shown", std::process::id())));
            seen.close(app);
        }
        // Nobody writes into the pipe, so whoever opens it waits for ever.
        let pipe = std::env::temp_dir().join(format!("beonux-preview-pipe-{}.pdf", std::process::id()));
        assert!(
            std::process::Command::new("mkfifo")
                .arg(&pipe)
                .status()
                .unwrap()
                .success()
        );
        for place in [PathBuf::from("/nowhere/Lost.pdf"), "/usr".into(), pipe.clone()] {
            let seen = Seen::open_at(app, &place);
            let reason = "It could not be opened. Check that it is still there and that you may read it.";
            assert!(seen.says(reason), "{}", place.display());
            seen.close(app);
        }
        std::fs::remove_file(pipe).unwrap();
    }

    /// How many readers this process has. A process that has ended has no words left.
    fn readers() -> usize {
        let children = format!("/proc/self/task/{}/children", std::process::id());
        let children = std::fs::read_to_string(children).unwrap();
        let words = |child: &str| std::fs::read_to_string(format!("/proc/{child}/cmdline")).unwrap_or_default();
        let names: Vec<String> = children.split_whitespace().map(words).collect();
        names
            .iter()
            .filter(|name| name.contains("beonux-preview-reader"))
            .count()
    }

    fn ends(app: &gtk::Application) {
        until("no reader is left from before", || readers() == 0);
        let one = Seen::open(app, "One.pdf", &pdf(1));
        until("the page is shown", || one.parts::<gtk::Button>().len() == 6);
        assert_eq!(readers(), 1);
        one.close(app);
        until("its reader has ended", || readers() == 0);
    }

    /// The reader in these tries is this program, with its own ideas. See [`hostile`].
    fn hostile_reader(app: &gtk::Application) {
        let beside = std::env::current_exe().unwrap().with_file_name("beonux-preview-reader");
        let right = std::fs::read_link(&beside).unwrap();
        std::fs::remove_file(&beside).unwrap();
        std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &beside).unwrap();
        for word in [
            hostile::GONE,
            hostile::TOO_MANY,
            hostile::WRONG_PART,
            hostile::WRONG_LETTERS,
            hostile::WRONG_LINKS,
            hostile::WRONG_FACTS,
        ] {
            let seen = Seen::open(app, "Any.pdf", word.as_bytes());
            seen.wait_for("It is damaged, or it is neither a picture nor a PDF.");
            seen.close(app);
        }
        whole::said_twice(app);
        whole::long_paper(app);
        let seen = Seen::open(app, "Any.pdf", hostile::SILENT.as_bytes());
        seen.wait_for("Opening…");
        assert!(seen.button("Open…").is_sensitive(), "another file can be opened");
        seen.close(app);
        until("the silent one has ended", || readers() == 0);
        std::fs::remove_file(&beside).unwrap();
        std::os::unix::fs::symlink(right, &beside).unwrap();
    }

    fn two_pages(app: &gtk::Application) {
        let seen = Seen::open(app, "Three.pdf", &pdf(3));
        seen.wait_for("1 of 3");
        let sheet = seen.sheet();
        let bar = sheet.property::<Option<gtk::Adjustment>>("vadjustment").unwrap();
        bar.set_value(bar.upper() / 6.0);
        until("blue above", || seen.colour(0.5, 0.2) == [0, 0, 255]);
        until("red below", || seen.colour(0.5, 0.8) == [255, 0, 0]);
        sheet.set_property("vscroll-policy", gtk::ScrollablePolicy::Natural);
        assert_eq!(
            sheet.property::<gtk::ScrollablePolicy>("vscroll-policy"),
            gtk::ScrollablePolicy::Minimum
        );
        seen.close(app);
    }

    fn no_reader(app: &gtk::Application) {
        let beside = std::env::current_exe().unwrap().with_file_name("beonux-preview-reader");
        let right = std::fs::read_link(&beside).unwrap();
        std::fs::remove_file(&beside).unwrap();
        let seen = Seen::open(app, "One.pdf", &pdf(1));
        // Also where the app is installed, its reader refuses to be called without a file.
        if !PathBuf::from("/usr/libexec/beonux-preview-reader").exists() {
            seen.wait_for("It is damaged, or it is neither a picture nor a PDF.");
        }
        seen.close(app);
        std::os::unix::fs::symlink(right, &beside).unwrap();
    }

    fn program(_: &gtk::Application) {
        let ended = std::process::Command::new(env!("CARGO_BIN_EXE_beonux-preview"))
            .arg("--help")
            .output();
        assert!(ended.unwrap().status.success());
    }
}
