// SPDX-License-Identifier: GPL-3.0-or-later
//! The conversation with the window.

use std::io::{Error, Result};
use std::os::fd::{AsRawFd, IntoRawFd, OwnedFd, RawFd};
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use beonux_common::handover::words::{Bytes, Order, Picture, Piece, Points};
use beonux_common::handover::{Orders, Reader, received};
use beonux_common::lock::{Rules, lock};
use beonux_preview_core::ask::{
    COUNT, DRAW, EACH, LOOK, Look, PAGES, SIZES, TROUBLE, Trouble, WHERE, read_part, write_sizes,
};
use beonux_preview_core::view::{Part, Size};
use poppler::Document;

use crate::page;

/// What poppler and its fonts read. The person's own folders are not among them.
const SYSTEM: &[&str] = &["/usr/lib", "/usr/share", "/etc/fonts", "/var/cache/fontconfig"];

/// The colours of a screen (sRGB), with the full range.
const COLOURS: [u8; 4] = [1, 13, 2, 1];

/// A part to draw, in the turn it belongs to.
struct Wish {
    turn: u32,
    look: Look,
    part: Part,
}

/// Lock this process in, open the file and draw until the window is gone.
pub fn run() -> Result<()> {
    let [count, size] = numbers()?;
    let files = received()?;
    let keep: Vec<RawFd> = files.iter().map(AsRawFd::as_raw_fd).collect();
    let read: Vec<&Path> = SYSTEM.iter().map(Path::new).collect();
    // Nothing of the file was read until here.
    lock(&Rules {
        keep: &keep,
        read: &read,
        devices: &[],
    })?;
    let mut files = files.into_iter();
    let file = files.next().ok_or_else(|| Error::other("no file came"))?;
    let ends: Vec<OwnedFd> = files.collect();
    let ends = ends.try_into().map_err(|_| Error::other("three ends are needed"))?;
    let count = u8::try_from(count).map_err(Error::other)?;
    let (reader, orders) = Reader::new(ends, count, size)?;
    let (tell, wishes) = channel();
    thread::spawn(move || listen(orders, &tell));
    match open(file) {
        Ok(document) => show(&document, &reader, size, &wishes),
        Err(trouble) => {
            reader.note(0, TROUBLE, trouble.number())?;
            // The window ends this process, when it has heard why.
            wishes.iter().for_each(drop);
            Ok(())
        }
    }
}

/// The two numbers after the name of the program.
fn numbers() -> Result<[usize; 2]> {
    let mut words = std::env::args().skip(1);
    let mut next = || {
        let word = words.next().ok_or_else(|| Error::other("COUNT and SIZE are needed"))?;
        word.parse().map_err(Error::other)
    };
    Ok([next()?, next()?])
}

/// Put the notes of the window together. It ends when the window is gone.
fn listen(mut orders: Orders, tell: &Sender<Wish>) {
    let (mut turn, mut look, mut at) = (0, None, 0);
    while let Ok(order) = orders.hear() {
        match order {
            Order::Turn(new) => (turn, look) = (new, None),
            Order::Note { about: LOOK, value } => look = Look::from_number(value),
            Order::Note { about: WHERE, value } => at = value,
            Order::Note { about: DRAW, value } => {
                if let (Some(look), Some(part)) = (look, read_part([at, value])) {
                    // It fails only when the drawing has ended, and then so does this process.
                    let _ = tell.send(Wish { turn, look, part });
                }
            }
            // A place that is free again, or a note that this reader does not know.
            _ => {}
        }
    }
}

fn open(file: OwnedFd) -> std::result::Result<Document, Trouble> {
    let document = Document::from_fd(file.into_raw_fd(), None).map_err(|error| {
        if error.matches(poppler::Error::Encrypted) {
            Trouble::Locked
        } else {
            Trouble::Broken
        }
    })?;
    match usize::try_from(document.n_pages()) {
        Ok(1..=PAGES) => Ok(document),
        Ok(0) | Err(_) => Err(Trouble::Empty),
        Ok(_) => Err(Trouble::Large),
    }
}

/// Say how large the pages are, then draw what is asked for.
fn show(document: &Document, reader: &Reader, size: usize, wishes: &Receiver<Wish>) -> Result<()> {
    let count = document.n_pages();
    reader.note(0, COUNT, count as u64)?;
    // A page that cannot be read gets a size all the same, and stays white.
    let sizes: Vec<Size> = (0..count)
        .map(|number| document.page(number).map_or(Size::new(0, 0), |page| page::size(&page)))
        .collect();
    for some in sizes.chunks((size / EACH).max(1)) {
        let bytes = write_sizes(some);
        // The window begins no turn before it has every size, so there always is room.
        let Some(mut room) = reader.room(0, 0)? else { break };
        room.write(0, &bytes)?;
        let length = bytes.len() as u32;
        room.send(Piece::Bytes(Bytes { about: SIZES, length }), 0)?;
    }
    for wish in wishes {
        draw(document, reader, &wish)?;
    }
    Ok(())
}

/// Draw one part, if it is still wanted.
fn draw(document: &Document, reader: &Reader, wish: &Wish) -> Result<()> {
    // The place is taken first, so that nothing is drawn which nobody waits for.
    let Some(mut room) = reader.room(wish.turn, 0)? else {
        return Ok(());
    };
    // A wish always gets its answer: a page that cannot be read is white paper.
    let page = document.page(wish.part.page as i32);
    let mut surface = page::draw(page.as_ref(), wish.look, wish.part).map_err(Error::other)?;
    let picture = Picture {
        points: Points::Bgra,
        width: wish.part.width,
        height: wish.part.height,
        row: surface.stride() as u32,
        colours: COLOURS,
    };
    room.write(0, &surface.data().map_err(Error::other)?)?;
    room.send(Piece::Picture(picture), wish.part.page as u64)
}
