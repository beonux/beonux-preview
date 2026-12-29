// SPDX-License-Identifier: GPL-3.0-or-later
//! A PDF for a printer, written by the reader into a file of the window. Nothing else is asked
//! of the reader meanwhile, as a new question would end it.

use std::fs::File;
use std::io::Write;

use beonux_common::handover::Held;
use beonux_preview_core::ask::read_head;
use gtk::subclass::prelude::ObjectSubclassIsExt;

use super::{News, Sheet};

/// The file that is written, and the page it has come to.
#[derive(Debug)]
pub struct Paper {
    into: File,
    page: usize,
}

impl Sheet {
    /// Write a PDF of every page into this file. [`News::Paper`] says when it is there.
    pub fn print(&self, into: File) {
        let own = self.imp();
        own.paper.replace(Some(Paper { into, page: 0 }));
        // When it cannot be sent, the reader has stopped, and `hear` tells it.
        own.book.borrow().iter().for_each(|book| drop(book.print()));
    }

    /// The page that is being written, from 0.
    #[must_use]
    pub fn printing(&self) -> Option<usize> {
        self.imp().paper.borrow().as_ref().map(|paper| paper.page)
    }

    /// Write no more. The next question to the reader ends its work on it.
    pub fn stop_printing(&self) {
        let own = self.imp();
        own.paper.take();
        // What was asked before may have got lost with it.
        own.asked.take();
        own.waiting.set(0);
        own.letters.take();
        own.text.take();
        self.ask();
    }

    pub(super) fn take_paper(&self, held: &Held) {
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        let mut paper = self.imp().paper.borrow_mut();
        // Without one nobody asked for it.
        let (Some(open), Some((page, more, some))) = (paper.as_mut(), read_head(&bytes)) else {
            return;
        };
        let written = open.into.write_all(some).is_ok();
        open.page = page;
        drop(paper);
        if written && more {
            return self.tell(News::Moved);
        }
        self.stop_printing();
        self.tell(News::Paper(written));
    }
}
