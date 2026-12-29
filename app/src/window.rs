// SPDX-License-Identifier: GPL-3.0-or-later
//! One window with one file.

use std::cell::{Cell, RefCell};
use std::fs::File;
use std::rc::Rc;

use beonux_preview_core::ask::Trouble;
use beonux_preview_core::sight::Zoom;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::bar::{Bar, beside};
use crate::find::Find;
use crate::sheet::{News, Sheet};
use crate::start::Start;
use crate::words::{reason, say};

/// The keys of each action.
pub const KEYS: [(&str, &[&str]); 11] = [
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
    ("window.close", &["<Control>w", "<Control>q"]),
];

/// The width and the height at first: the golden ratio.
const SIZE: (i32, i32) = (987, 610);

/// The name of an action, and what it does.
type Action = (&'static str, fn(&Rc<Window>));

/// Everything in one window.
pub struct Window {
    window: gtk::ApplicationWindow,
    stack: gtk::Stack,
    sheet: Sheet,
    bar: Bar,
    find: Find,
    copy: gtk::Button,
    start: Start,
    file: RefCell<Option<(File, String)>>,
    /// A password was given for this file.
    tried: Cell<bool>,
}

impl Window {
    /// Open a window, with a file or without.
    pub fn present(app: &gtk::Application, file: Option<&gio::File>) {
        let this = Rc::new_cyclic(|weak: &std::rc::Weak<Self>| {
            let on = weak.clone();
            let sheet = Sheet::new(move |news| {
                // The news may come while the sheet still changes, so they are read a moment later.
                let on = on.clone();
                glib::idle_add_local_once(move || on.upgrade().iter().for_each(|this| this.hear(news)));
            });
            let on = weak.clone();
            let start = Start::new(move |password| on.upgrade().iter().for_each(|this| this.unlock(password)));
            let bar = Bar::new(&sheet);
            let scrolled = gtk::ScrolledWindow::builder()
                .child(&sheet)
                .hexpand(true)
                .vexpand(true)
                .build();
            let pages = gtk::Box::new(gtk::Orientation::Vertical, 0);
            pages.append(&bar.all);
            let find = Find::new(&sheet);
            pages.append(&find.all);
            let copy = gtk::Button::builder()
                .label(say("Copy"))
                .action_name("win.copy")
                .css_classes(["main", "copy"])
                .halign(gtk::Align::Center)
                .valign(gtk::Align::End)
                .visible(false)
                .build();
            let over = gtk::Overlay::builder().child(&scrolled).build();
            over.add_overlay(&copy);
            pages.append(&over);
            let stack = gtk::Stack::new();
            stack.add_named(&start.all, Some("start"));
            stack.add_named(&pages, Some("pages"));
            let window = gtk::ApplicationWindow::builder()
                .application(app)
                .title(say("Preview"))
                .default_width(SIZE.0)
                .default_height(SIZE.1)
                .decorated(false)
                .child(&stack)
                .css_classes(["beonux"])
                .build();
            Self {
                window,
                stack,
                sheet,
                bar,
                find,
                copy,
                start,
                file: RefCell::default(),
                tried: Cell::default(),
            }
        });
        this.add_actions();
        if let Some(file) = file {
            this.open(file);
        }
        // The window holds what is in it, until it is closed. `destroy` would come too late: GTK
        // sends it when nobody holds the window any more, and the reader would live on.
        let held = RefCell::new(Some(Rc::clone(&this)));
        this.window.connect_close_request(move |_| {
            drop(held.take());
            glib::Propagation::Proceed
        });
        this.window.present();
    }

    fn add_actions(self: &Rc<Self>) {
        let actions: [Action; 11] = [
            ("open", Self::choose),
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
        ];
        for (name, work) in actions {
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
        for kind in ["application/pdf", "image/png", "image/jpeg", "image/tiff"] {
            filter.add_mime_type(kind);
        }
        let dialog = gtk::FileDialog::builder()
            .title(say("Open a picture or a PDF"))
            .default_filter(&filter)
            .build();
        let on = Rc::downgrade(self);
        dialog.open(Some(&self.window), gio::Cancellable::NONE, move |chosen| {
            // An error means that the person closed it.
            let both = on.upgrade().zip(chosen.ok());
            both.iter().for_each(|(this, file)| this.open(file));
        });
    }

    fn open(&self, file: &gio::File) {
        let name = file
            .basename()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        self.window.set_title(Some(&name));
        self.tried.set(false);
        let opened = file.path().and_then(|path| File::open(path).ok());
        // A folder opens as well, but nobody can read it like a file.
        match opened.filter(|file| file.metadata().is_ok_and(|about| about.is_file())) {
            Some(file) => {
                self.file.replace(Some((file, name)));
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
        self.file.borrow().iter().for_each(|(file, _)| {
            self.start.wait();
            self.stack.set_visible_child_name("start");
            self.sheet.open(file, password);
        });
    }

    fn unlock(&self, password: &str) {
        self.tried.set(true);
        self.read(password);
    }

    fn hear(&self, news: News) {
        match news {
            News::Ready => {
                self.stack.set_visible_child_name("pages");
                self.sheet.grab_focus();
                self.update();
            }
            News::Moved => self.update(),
            News::Found => {
                self.sheet.show_place();
                self.update();
            }
            News::Trouble(trouble) => self.explain(trouble),
        }
    }

    fn update(&self) {
        self.sheet.state().iter().for_each(|&state| {
            self.bar.update(state);
            self.bar.has_letters(self.sheet.has_letters());
            self.find.update();
            self.copy.set_visible(self.sheet.chosen().is_some());
            let (page, count, percent) = state;
            let said = say(&format!("Page {} of {count}, {percent} %", page + 1));
            self.sheet.update_property(&[gtk::accessible::Property::Label(&said)]);
        });
    }

    fn explain(&self, trouble: Trouble) {
        let name = self
            .file
            .borrow()
            .as_ref()
            .map_or_else(String::new, |(_, name)| name.clone());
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
