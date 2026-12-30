// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person does with the whole file: read about it, print it, give it to another app,
//! and follow a link out of it.

use std::rc::Rc;

use beonux_preview_core::link::To;
use gtk::glib;
use gtk::prelude::*;

use super::{Opened, Window};
use crate::paper::Paper;
use crate::words::say;

impl Window {
    pub(super) fn tell_about(&self) {
        let count = self.sheet.state().map_or(0, |(_, count, _)| count);
        self.file.borrow().iter().for_each(|Opened { file, name, .. }| {
            let bytes = file.metadata().map_or(0, |about| about.len());
            self.about.fill(name, bytes, count, &self.sheet.facts());
        });
    }

    /// Put away what lies over the pages, the last one first.
    pub(super) fn put_away(&self) {
        if self.sheet.printing().is_some() {
            self.sheet.stop_printing();
            self.paper.take();
        }
        if self.card.all.is_visible() {
            self.card.all.set_visible(false);
            self.sheet.forget_link();
            self.sheet.grab_focus();
        } else if self.bar.about.is_active() {
            self.bar.about.set_active(false);
        } else {
            self.find.close();
        }
        self.update();
    }

    /// Follow the link that the card asks about.
    pub(super) fn follow(self: &Rc<Self>) {
        let link = self.sheet.link();
        self.put_away();
        match link.map(|link| link.to) {
            Some(To::Page(page)) => self.sheet.show_page(page),
            Some(To::Address(address)) => {
                let sorry = self.sorry(&say("No app opens this address."));
                gtk::UriLauncher::new(&address).launch(Some(&self.window), Some(&self.ends), sorry);
            }
            None => {}
        }
    }

    /// Let the person choose another app for the file.
    pub(super) fn share(self: &Rc<Self>) {
        self.file.borrow().iter().for_each(|Opened { place, .. }| {
            let sorry = self.sorry(&say("No app opens this file."));
            let launcher = gtk::FileLauncher::new(Some(place));
            launcher.set_always_ask(true);
            launcher.launch(Some(&self.window), Some(&self.ends), sorry);
        });
    }

    /// Say this if it did not work, unless the person changed their mind.
    fn sorry(self: &Rc<Self>, words: &str) -> impl FnOnce(Result<(), glib::Error>) + 'static {
        let (card, words) = (self.card.clone(), words.to_owned());
        let ended = self.wait();
        move |done| {
            let failed = done.err().filter(|error| !error.matches(gtk::DialogError::Dismissed));
            failed.iter().for_each(|_| card.say(&words, "", &say("Close")));
            ended();
        }
    }

    /// Prepare the pages for the printer. The desktop asks for the printer when they are there.
    pub(super) fn print(&self) {
        if self.sheet.state().is_none() || self.sheet.printing().is_some() {
            return;
        }
        match Paper::new() {
            Ok((paper, file, room)) => {
                self.paper.replace(Some(paper));
                self.sheet.print(file, room);
                self.update();
            }
            Err(_) => self.no_room(),
        }
    }

    /// How far it is.
    pub(super) fn say_printing(&self, count: usize) {
        self.sheet.printing().iter().for_each(|page| {
            let title = say("Preparing the pages for the printer…");
            self.card
                .say(&title, &say(&format!("{} of {count}", page + 1)), &say("Stop"));
        });
    }

    /// The pages are there, or there was no room for them.
    pub(super) fn give_paper(self: &Rc<Self>, written: bool) {
        self.put_away();
        let paper = self.paper.take().filter(|_| written);
        match paper {
            Some(paper) => paper.print(&self.window, &say("Print"), &self.ends, self.wait()),
            None => self.no_room(),
        }
    }

    fn no_room(&self) {
        let about = say("There may be no room left on this computer. Delete something, and try again.");
        self.card
            .say(&say("The pages could not be prepared"), &about, &say("Close"));
    }
}
