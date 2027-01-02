// SPDX-License-Identifier: GPL-3.0-or-later
//! One window with one file.

use std::cell::{Cell, RefCell};
use std::fs::File;
use std::rc::{Rc, Weak};

use beonux_preview_core::ask::Trouble;
use beonux_preview_core::sight::Zoom;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::about::About;
use crate::bar::{Bar, beside};
use crate::card::Card;
use crate::find::Find;
use crate::paper::Paper;
use crate::sheet::{News, Sheet};
use crate::start::Start;
use crate::words::{reason, say};

mod whole;

/// The keys of each action.
pub const KEYS: [(&str, &[&str]); 17] = [
    ("win.open", &["<Control>o"]),
    ("win.larger", &["<Control>plus", "<Control>equal", "<Control>KP_Add"]),
    ("win.smaller", &["<Control>minus", "<Control>KP_Subtract"]),
    ("win.plain", &["<Control>0", "<Control>KP_0"]),
    ("win.turn", &["<Control>r"]),
    ("win.back", &["<Alt>Up"]),
    ("win.forward", &["<Alt>Down"]),
    ("win.search", &["<Control>f"]),
    ("win.copy", &["<Control>c"]),
    ("win.choose-all", &["<Control>a"]),
    ("win.info", &["<Control>i"]),
    ("win.print", &["<Control>p"]),
    ("win.next-link", &["<Control>l"]),
    ("win.away", &["Escape"]),
    ("win.guide", &["F1"]),
    ("window.close", &["<Control>w"]),
    ("app.quit", &["<Control>q"]),
];

/// The width and the height at first: the golden ratio.
const SIZE: (i32, i32) = (987, 610);

/// What Preview opens, by the names that the desktop has for them. The entry of the app has the same.
pub const KINDS: [&str; 7] = [
    "application/pdf",
    "image/avif",
    "image/heic",
    "image/heif",
    "image/jpeg",
    "image/png",
    "image/tiff",
];

/// The name of an action, and what it does.
type Action = (&'static str, fn(&Rc<Window>));

/// What each action does.
const ACTIONS: [Action; 19] = [
    ("open", Window::choose),
    ("larger", |this| this.sheet.step(true, None)),
    ("smaller", |this| this.sheet.step(false, None)),
    ("plain", |this| {
        this.sheet.zoom(Zoom::Dots(beonux_preview_core::view::PLAIN))
    }),
    ("turn", |this| this.sheet.turn()),
    ("back", |this| beside(&this.sheet, false)),
    ("forward", |this| beside(&this.sheet, true)),
    ("search", |this| this.find.open()),
    ("end-search", |this| this.find.close()),
    ("copy", |this| this.copy()),
    ("choose-all", |this| this.sheet.pick_all()),
    ("info", |this| this.bar.about.set_active(!this.bar.about.is_active())),
    ("guide", |this| {
        crate::tell::guide(&this.window);
    }),
    ("about", |this| {
        crate::tell::open(&this.window);
    }),
    ("print", |this| this.print()),
    ("share", |this| this.share()),
    ("next-link", |this| this.sheet.next_link()),
    ("follow", |this| this.follow()),
    ("away", |this| this.put_away()),
];

/// The file that is shown.
struct Opened {
    file: File,
    name: String,
    /// Where it was, for another app.
    place: gio::File,
}

/// Everything in one window.
pub struct Window {
    window: gtk::ApplicationWindow,
    stack: gtk::Stack,
    sheet: Sheet,
    bar: Bar,
    find: Find,
    copy: gtk::Button,
    card: Card,
    about: About,
    start: Start,
    file: RefCell<Option<Opened>>,
    /// What is being written for a printer.
    paper: RefCell<Option<Paper>>,
    /// A password was given for this file.
    tried: Cell<bool>,
    /// What the desktop still does for this window, and what ends all of it.
    waits: Cell<u32>,
    ends: gio::Cancellable,
}

impl Window {
    /// Open a window, with a file or without.
    pub fn present(app: &gtk::Application, file: Option<&gio::File>) {
        let this = Rc::new_cyclic(|weak| Self::new(app, weak));
        this.add_actions();
        if let Some(file) = file {
            this.open(file);
        }
        this.live();
        this.window.present();
    }

    fn new(app: &gtk::Application, weak: &Weak<Self>) -> Self {
        let on = weak.clone();
        let sheet = Sheet::new(move |news| {
            // The news may come while the sheet still changes, so they are read a moment later.
            let on = on.clone();
            glib::idle_add_local_once(move || on.upgrade().iter().for_each(|this| this.hear(news)));
        });
        let on = weak.clone();
        let start = Start::new(move |password| on.upgrade().iter().for_each(|this| this.unlock(password)));
        let (bar, find) = (Bar::new(&sheet), Find::new(&sheet));
        let (card, about) = (Card::new(), About::new());
        let copy = gtk::Button::builder()
            .label(say("Copy"))
            .action_name("win.copy")
            .css_classes(["plain", "copy"])
            .halign(gtk::Align::Center)
            .valign(gtk::Align::End)
            .visible(false)
            .build();
        bar.about
            .bind_property("active", &about.all, "visible")
            .bidirectional()
            .build();
        let pages = gtk::Box::new(gtk::Orientation::Vertical, 0);
        pages.append(&bar.all);
        pages.append(&find.all);
        pages.append(&over(
            &sheet,
            &[copy.upcast_ref(), about.all.upcast_ref(), card.all.upcast_ref()],
        ));
        let stack = gtk::Stack::new();
        stack.add_named(&start.all, Some("start"));
        stack.add_named(&pages, Some("pages"));
        Self {
            window: framed(app, &stack),
            stack,
            sheet,
            bar,
            find,
            copy,
            card,
            about,
            start,
            file: RefCell::default(),
            paper: RefCell::default(),
            tried: Cell::default(),
            waits: Cell::default(),
            ends: gio::Cancellable::new(),
        }
    }

    /// The window holds what is in it, until it is closed. `destroy` would come too late: GTK sends it when nobody
    /// holds the window any more, and the reader would live on.
    fn live(self: &Rc<Self>) {
        let held = RefCell::new(Some(Rc::clone(self)));
        self.window.connect_close_request(move |window| {
            if held.borrow().as_ref().is_some_and(|this| this.must_wait()) {
                window.set_visible(false);
                return glib::Propagation::Stop;
            }
            drop(held.take());
            glib::Propagation::Proceed
        });
        let weak = Rc::downgrade(self);
        self.window.connect_realize(move |window| {
            window.surface().iter().for_each(|surface| fits(surface, &weak));
        });
    }

    /// Put the parts where the width of the window has room for them.
    fn fit(&self) {
        self.bar.fit(self.window.width());
        self.find.fit(self.window.width());
    }

    /// End what the desktop does for this window, and say whether something still has to end.
    /// GTK 4.24 crashes when a window goes while it asks the desktop to open a file for it.
    fn must_wait(&self) -> bool {
        self.ends.cancel();
        self.waits.get() > 0
    }

    /// The desktop does something for this window. What this gives back is called when it is done.
    fn wait(self: &Rc<Self>) -> impl FnOnce() + 'static {
        self.waits.set(self.waits.get() + 1);
        let this = Rc::clone(self);
        move || {
            this.waits.set(this.waits.get() - 1);
            if this.ends.is_cancelled() {
                this.window.close();
            }
        }
    }

    fn add_actions(self: &Rc<Self>) {
        for (name, work) in ACTIONS {
            let action = gio::SimpleAction::new(name, None);
            let on = Rc::downgrade(self);
            action.connect_activate(move |_, _| on.upgrade().iter().for_each(work));
            self.window.add_action(&action);
        }
    }

    /// Put the chosen letters on the clipboard.
    fn copy(&self) {
        let words = self.sheet.chosen();
        words.iter().for_each(|words| self.window.clipboard().set_text(words));
    }

    /// Let the person choose a file.
    fn choose(self: &Rc<Self>) {
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(&say("Pictures and PDF files")));
        KINDS.iter().for_each(|kind| filter.add_mime_type(kind));
        let dialog = gtk::FileDialog::builder()
            .title(say("Open a picture or a PDF"))
            .default_filter(&filter)
            .build();
        let (on, done) = (Rc::downgrade(self), self.wait());
        dialog.open(Some(&self.window), Some(&self.ends), move |chosen| {
            // An error means that the person closed it.
            let both = on.upgrade().zip(chosen.ok());
            both.iter().for_each(|(this, file)| this.open(file));
            done();
        });
    }

    fn open(&self, place: &gio::File) {
        let name = place
            .basename()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        self.window.set_title(Some(&name));
        self.tried.set(false);
        // A folder opens as well, but nobody can read it like a file. Opening a pipe would wait for its other end.
        let is_file = |path: &std::path::PathBuf| path.is_file();
        match place.path().filter(is_file).and_then(|path| File::open(path).ok()) {
            Some(file) => {
                let place = place.clone();
                self.file.replace(Some(Opened { file, name, place }));
                self.read("");
            }
            None => {
                self.sheet.close();
                let about = say("It could not be opened. Check that it is still there and that you may read it.");
                self.start.say(&say(&format!("{name} cannot be shown")), &about);
                self.stack.set_visible_child_name("start");
            }
        }
    }

    fn read(&self, password: &str) {
        self.file.borrow().iter().for_each(|Opened { file, .. }| {
            self.start.wait();
            self.stack.set_visible_child_name("start");
            self.sheet.open(file, password);
        });
    }

    fn unlock(&self, password: &str) {
        self.tried.set(true);
        self.read(password);
    }

    fn hear(self: &Rc<Self>, news: News) {
        match news {
            News::Ready => {
                self.tell_about();
                self.stack.set_visible_child_name("pages");
                self.sheet.grab_focus();
                self.update();
            }
            News::Moved => self.update(),
            News::Found => {
                self.sheet.show_place();
                self.update();
            }
            News::Link => self.sheet.link().iter().for_each(|link| self.card.ask(link)),
            News::Paper(written) => self.give_paper(written),
            News::Trouble(trouble) => self.explain(trouble),
        }
    }

    fn update(&self) {
        self.sheet.state().iter().for_each(|&state| {
            self.bar.update(state);
            self.bar.has_letters(self.sheet.has_letters());
            self.find.update();
            self.fit();
            let (page, count, percent) = state;
            self.say_printing(count);
            self.copy
                .set_visible(self.sheet.chosen().is_some() && !self.card.all.is_visible());
            let said = say(&format!("Page {} of {count}, {percent}%", page + 1));
            self.sheet.update_property(&[gtk::accessible::Property::Label(&said)]);
        });
    }

    fn explain(&self, trouble: Trouble) {
        let name = self
            .file
            .borrow()
            .as_ref()
            .map_or_else(String::new, |opened| opened.name.clone());
        self.paper.take();
        self.card.all.set_visible(false);
        self.stack.set_visible_child_name("start");
        if trouble == Trouble::Locked {
            let about = if self.tried.get() {
                "This password does not open it. Try again."
            } else {
                reason(trouble)
            };
            self.start.ask(&say(&format!("{name} is locked")), &say(about));
        } else {
            self.start
                .say(&say(&format!("{name} cannot be shown")), &say(reason(trouble)));
        }
    }
}

/// The pages, and what lies on them.
fn over(sheet: &Sheet, parts: &[&gtk::Widget]) -> gtk::Overlay {
    let scrolled = gtk::ScrolledWindow::builder()
        .child(sheet)
        .hexpand(true)
        .vexpand(true)
        .build();
    let over = gtk::Overlay::builder().child(&scrolled).build();
    parts.iter().for_each(|part| over.add_overlay(*part));
    over
}

/// Tell the window when it has another size.
fn fits(surface: &gtk::gdk::Surface, weak: &Weak<Window>) {
    let weak = weak.clone();
    surface.connect_layout(move |_, _, _| {
        let weak = weak.clone();
        // The parts have their new size after this.
        glib::idle_add_local_once(move || weak.upgrade().iter().for_each(|this| this.fit()));
    });
}

fn framed(app: &gtk::Application, all: &gtk::Stack) -> gtk::ApplicationWindow {
    // It lets the window become narrower than its parts, which then stand below each other.
    let room = gtk::ScrolledWindow::builder()
        .child(all)
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .build();
    gtk::ApplicationWindow::builder()
        .application(app)
        .title(say("Preview"))
        .default_width(SIZE.0)
        .default_height(SIZE.1)
        .decorated(false)
        .child(&room)
        .css_classes(["beonux"])
        .build()
}
