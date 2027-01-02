// SPDX-License-Identifier: GPL-3.0-or-later
//! The conversation with the window.

use std::fs::File;
use std::io::{Error, Read, Result};
use std::os::fd::{AsRawFd, IntoRawFd, OwnedFd, RawFd};
use std::os::unix::fs::FileExt;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use beonux_common::handover::words::{Bytes, Order, Picture, Piece, Points};
use beonux_common::handover::{Orders, Reader, received};
use beonux_common::lock::{Rules, lock};
use beonux_preview_core::ask::{
    ABOUT, COUNT, DRAW, EACH, HEAD, LETTERS, LINKS, LOOK, Look, PAGES, PAPER, PASSWORD, PRINT, SIZES, TEXT, TROUBLE,
    Trouble, WHERE, read_part, write_head, write_sizes,
};
use beonux_preview_core::photo::is_photo;
use beonux_preview_core::view::{Part, Size};
use beonux_preview_core::{info, link, text};
use poppler::Document;

use crate::facts::{self, Facts};
use crate::links::links;
use crate::page::{self, Leaf};
use crate::picture::Unpacked;
use crate::print::print;

/// What poppler and its fonts read. The person's own folders are not among them.
/// Fedora keeps its libraries in `/usr/lib64`, and where that is the same folder it does no harm.
const SYSTEM: &[&str] = &[
    "/usr/lib",
    "/usr/lib64",
    "/usr/share",
    "/etc/fonts",
    "/var/cache/fontconfig",
];

/// The colours of a screen (sRGB), with the full range.
const COLOURS: [u8; 4] = [1, 13, 2, 1];

/// The most bytes of a PDF for a printer in one piece.
const PIECE: usize = 1 << 20;

/// What to do, in the turn it belongs to.
struct Wish {
    turn: u32,
    what: What,
}

enum What {
    /// Draw a part.
    Draw(Look, Part),
    /// Hand over the letters of a page.
    Letters(usize),
    /// Write a PDF of everything.
    Print,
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
    let Ok([file, words, memory, pieces, orders]) = <[OwnedFd; 5]>::try_from(files) else {
        return Err(Error::other("five open files are needed"));
    };
    let password = password(words)?;
    let count = u8::try_from(count).map_err(Error::other)?;
    let (reader, orders) = Reader::new([memory, pieces, orders], count, size)?;
    serve(open(&file, password.as_deref()), &reader, orders, size)
}

/// Do what the window asks for, or say why the file is not shown.
fn serve(content: std::result::Result<Content, Trouble>, reader: &Reader, orders: Orders, size: usize) -> Result<()> {
    let (tell, wishes) = channel();
    thread::spawn(move || listen(orders, &tell));
    match content {
        Ok(content) => Shown {
            content: &content,
            reader,
            size,
        }
        .all(&wishes),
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

/// What the window wrote into the pipe for the password. Nothing when it closed it at once.
fn password(pipe: OwnedFd) -> Result<Option<String>> {
    let mut bytes = Vec::new();
    File::from(pipe).take(PASSWORD as u64).read_to_end(&mut bytes)?;
    Ok(String::from_utf8(bytes).ok().filter(|words| !words.is_empty()))
}

/// Put the notes of the window together. It ends when the window is gone.
fn listen(mut orders: Orders, tell: &Sender<Wish>) {
    let (mut turn, mut look, mut at) = (0, None, 0);
    while let Ok(order) = orders.hear() {
        match order {
            Order::Turn(new) => (turn, look) = (new, None),
            Order::Note { about: LOOK, value } => look = Look::from_number(value),
            Order::Note { about: WHERE, value } => at = value,
            order => {
                let what = what(order, look, at);
                // It fails only when the work has ended, and then so does this process.
                what.into_iter().for_each(|what| drop(tell.send(Wish { turn, what })));
            }
        }
    }
}

/// What a note asks for. Nothing when this reader does not know it.
fn what(order: Order, look: Option<Look>, at: u64) -> Option<What> {
    match order {
        Order::Note { about: DRAW, value } => {
            let (look, part) = look.zip(read_part([at, value]))?;
            Some(What::Draw(look, part))
        }
        Order::Note { about: LETTERS, value } => (value < PAGES as u64).then_some(What::Letters(value as usize)),
        Order::Note { about: PRINT, .. } => Some(What::Print),
        _ => None,
    }
}

/// What is in the file.
enum Content {
    Pdf(Document),
    Picture(Unpacked),
}

impl Content {
    fn count(&self) -> usize {
        match self {
            Self::Pdf(document) => document.n_pages() as usize,
            Self::Picture(_) => 1,
        }
    }

    fn facts(&self) -> Facts {
        match self {
            Self::Pdf(document) => facts::of_pdf(document),
            Self::Picture(picture) => picture.facts.clone(),
        }
    }

    /// The links of a page as bytes. Far more than a page has would find no room, and go.
    fn links(&self, number: usize, room: usize) -> Vec<u8> {
        let links = match self {
            Self::Pdf(document) => document.page(number as i32).map(|page| links(document, &page)),
            Self::Picture(_) => None,
        };
        let bytes = link::write(number, &links.unwrap_or_default());
        if bytes.len() > room {
            link::write(number, &[])
        } else {
            bytes
        }
    }

    /// A page, if it can be read.
    fn page(&self, number: usize) -> Option<Leaf<'_>> {
        match self {
            Self::Pdf(document) => document.page(number as i32).map(Leaf::Pdf),
            Self::Picture(picture) => (number == 0).then_some(Leaf::Picture(picture)),
        }
    }
}

/// Open the file. Its first bytes say what it is, never its name.
fn open(file: &OwnedFd, password: Option<&str>) -> std::result::Result<Content, Trouble> {
    let mut start = [0; 12];
    let again = File::from(file.try_clone().map_err(|_| Trouble::Broken)?);
    // A file that is shorter leaves zeros, which begin no picture.
    let _ = again.read_at(&mut start, 0);
    if is_photo(&start) {
        Unpacked::open(again).map(Content::Picture)
    } else {
        open_pdf(file, password).map(Content::Pdf)
    }
}

/// Open a PDF, with a password if it is locked.
///
/// A file may have been locked with the bytes of UTF-8 or with those of Latin-1. poppler turns
/// the password into Latin-1 and tries again with UTF-8 when that is wrong, but its second try
/// does not work: 26.07 finds no pages then, and 24.02 calls the file broken. So both are first
/// tries here. For UTF-8 poppler gets words whose Latin-1 is the UTF-8 of the password.
fn open_pdf(file: &OwnedFd, password: Option<&str>) -> std::result::Result<Document, Trouble> {
    let document = match (open_once(file, None), password) {
        (Err(Trouble::Locked), Some(words)) => {
            let bytes: String = words.bytes().map(char::from).collect();
            open_once(file, Some(&bytes))
                .or_else(|_| open_once(file, Some(words)))
                // The file asked for a password, so it is not broken: the password is wrong.
                .map_err(|_| Trouble::Locked)
        }
        (found, _) => found,
    }?;
    match usize::try_from(document.n_pages()) {
        Ok(1..=PAGES) => Ok(document),
        Ok(0) | Err(_) => Err(Trouble::Empty),
        Ok(_) => Err(Trouble::Large),
    }
}

fn open_once(file: &OwnedFd, password: Option<&str>) -> std::result::Result<Document, Trouble> {
    let again = file.try_clone().map_err(|_| Trouble::Broken)?;
    Document::from_fd(again.into_raw_fd(), password).map_err(|error| {
        if error.matches(poppler::Error::Encrypted) {
            Trouble::Locked
        } else {
            Trouble::Broken
        }
    })
}

/// An open file and the window that looks at it.
struct Shown<'a> {
    content: &'a Content,
    reader: &'a Reader,
    /// Bytes in each place of the shared memory.
    size: usize,
}

impl Shown<'_> {
    /// Say how large the pages are, then do what is asked for.
    fn all(&self, wishes: &Receiver<Wish>) -> Result<()> {
        self.bytes(0, ABOUT, &info::write(&self.content.facts()))?;
        self.sizes()?;
        for wish in wishes {
            match wish.what {
                What::Draw(look, part) => self.draw(wish.turn, look, part)?,
                What::Letters(page) => self.letters(wish.turn, page)?,
                What::Print => self.print(wish.turn)?,
            }
        }
        Ok(())
    }

    fn sizes(&self) -> Result<()> {
        let count = self.content.count();
        self.reader.note(0, COUNT, count as u64)?;
        // A page that cannot be read gets a size all the same, and stays white.
        let sizes: Vec<Size> = (0..count)
            .map(|number| self.content.page(number).map_or(Size::new(0, 0), |page| page.size()))
            .collect();
        for some in sizes.chunks((self.size / EACH).max(1)) {
            // The window begins no turn before it has every size, so they are always wanted.
            self.bytes(0, SIZES, &write_sizes(some))?;
        }
        Ok(())
    }

    /// Send bytes. False when the window has begun another turn.
    fn bytes(&self, turn: u32, about: u8, bytes: &[u8]) -> Result<bool> {
        let Some(mut room) = self.reader.room(turn, 0)? else {
            return Ok(false);
        };
        room.write(0, bytes)?;
        let length = bytes.len() as u32;
        room.send(Piece::Bytes(Bytes { about, length }), 0)?;
        Ok(true)
    }

    /// The links of a page and then its letters, in as many pieces as they need. A page without letters has one too.
    fn letters(&self, turn: u32, page: usize) -> Result<()> {
        self.bytes(turn, LINKS, &self.content.links(page, self.size))?;
        let letters = self.content.page(page).map_or(Vec::new(), |page| page.letters());
        let each = (self.size.saturating_sub(HEAD) / text::EACH).max(1);
        let last = letters.len().div_ceil(each).max(1) - 1;
        for number in 0..=last {
            let some: Vec<_> = letters.iter().skip(number * each).take(each).copied().collect();
            let bytes = [&write_head(page, number < last)[..], &text::write(&some)].concat();
            if !self.bytes(turn, TEXT, &bytes)? {
                break;
            }
        }
        Ok(())
    }

    /// Hand over a PDF of every page, in pieces. The last one says that nothing follows.
    fn print(&self, turn: u32) -> Result<()> {
        let count = self.content.count();
        let each = PIECE.min(self.size - HEAD);
        let mut wanted = true;
        print((0..count).map(|number| self.content.page(number)), |page, bytes| {
            for some in bytes.chunks(each) {
                wanted = wanted && self.bytes(turn, PAPER, &[&write_head(page, true)[..], some].concat())?;
            }
            Ok(wanted)
        })?;
        if wanted {
            self.bytes(turn, PAPER, &write_head(count - 1, false))?;
        }
        Ok(())
    }

    /// Draw one part, if it is still wanted.
    fn draw(&self, turn: u32, look: Look, part: Part) -> Result<()> {
        // The place is taken first, so that nothing is drawn which nobody waits for.
        let Some(mut room) = self.reader.room(turn, 0)? else {
            return Ok(());
        };
        // A wish always gets its answer: a page that cannot be read is white paper.
        let page = self.content.page(part.page);
        let mut surface = page::draw(page.as_ref(), look, part).map_err(Error::other)?;
        let picture = Picture {
            points: Points::Bgra,
            width: part.width,
            height: part.height,
            row: surface.stride() as u32,
            colours: COLOURS,
        };
        room.write(0, &surface.data().map_err(Error::other)?)?;
        room.send(Piece::Picture(picture), part.page as u64)
    }
}
