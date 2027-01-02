// SPDX-License-Identifier: GPL-3.0-or-later
//! A reader that a damaged file has taken over. The first word of the file says what it does.

use std::fs::File;
use std::io::Read;
use std::os::fd::OwnedFd;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use beonux_common::handover::words::{Bytes, Order, Picture, Piece, Points};
use beonux_common::handover::{Orders, Reader, received};
use beonux_preview_core::ask::{
    ABOUT, COUNT, DRAW, LETTERS, LINKS, PAPER, PRINT, SIZES, TEXT, write_head, write_sizes,
};
use beonux_preview_core::link::{self, Link, To};
use beonux_preview_core::text::Area;
use beonux_preview_core::view::Size;

use super::{Seen, pdf, until};

/// It ends at once.
pub const GONE: &str = "gone";
/// It says things that nobody asked for, and more sizes than pages.
pub const TOO_MANY: &str = "many";
/// It draws a part with other sides than those that were asked for.
pub const WRONG_PART: &str = "part";
/// It hands over the letters of a page that nobody asked for.
pub const WRONG_LETTERS: &str = "text";
/// It hands over the links of a page that nobody asked for.
pub const WRONG_LINKS: &str = "link";
/// It hands over the links of the right page twice. First they lead to page 2, and then to page 3.
pub const LINKS_TWICE: &str = "both";
/// It writes 64 MB of paper for a page.
pub const LONG_PAPER: &str = "roll";
/// What it says about the file cannot be read, and it sends paper that nobody wants.
pub const WRONG_FACTS: &str = "fact";
/// It says nothing and never ends.
pub const SILENT: &str = "none";

pub fn main() {
    let [file, _, memory, pieces, orders] = <[OwnedFd; 5]>::try_from(received().unwrap()).unwrap();
    let mut word = String::new();
    File::from(file).read_to_string(&mut word).unwrap();
    let size = std::env::args().nth(2).unwrap().parse().unwrap();
    let (reader, orders) = Reader::new([memory, pieces, orders], 3, size).unwrap();
    match word.as_str() {
        GONE => {}
        TOO_MANY => {
            hear_nothing(orders);
            too_many(&reader);
        }
        WRONG_FACTS => {
            hear_nothing(orders);
            send(&reader, PAPER, &write_head(0, true));
            send(&reader, ABOUT, &[7]);
            thread::sleep(MINUTE);
        }
        LINKS_TWICE | LONG_PAPER => answer(&reader, orders, 3, whole),
        WRONG_PART => answer(&reader, orders, 1, wrong_part),
        WRONG_LETTERS => answer(&reader, orders, 1, wrong_letters),
        WRONG_LINKS => answer(&reader, orders, 1, wrong_links),
        _ => thread::sleep(MINUTE),
    }
}

const MINUTE: Duration = Duration::from_secs(60);

fn hear_nothing(mut orders: Orders) {
    thread::spawn(move || while orders.hear().is_ok() {});
}

/// The parts, the letters and the paper that were asked for. The links come twice, and the paper is long.
fn whole(reader: &Reader, turn: u32, about: u8, value: u64) {
    match about {
        DRAW => draw(reader, turn, sides(value)),
        LETTERS => letters_and_links(reader, turn, value as usize),
        PRINT => long_paper(reader, turn),
        _ => {}
    }
}

fn wrong_part(reader: &Reader, turn: u32, about: u8, value: u64) {
    match about {
        DRAW => draw(reader, turn, [3, 3]),
        _ => whole(reader, turn, about, value),
    }
}

fn wrong_links(reader: &Reader, turn: u32, about: u8, value: u64) {
    match about {
        LETTERS => send_in(reader, turn, LINKS, &7_u64.to_le_bytes()),
        _ => whole(reader, turn, about, value),
    }
}

fn sides(value: u64) -> [u32; 2] {
    [(value >> 32) as u32, value as u32]
}

/// One page of two, and then two more.
fn too_many(reader: &Reader) {
    reader.note(0, 99, 1).unwrap();
    reader.note(0, COUNT, 2).unwrap();
    send(reader, 99, &[7]);
    let page = Size::new(60_000, 80_000);
    send(reader, SIZES, &write_sizes(&[page]));
    send(reader, SIZES, &write_sizes(&[page; 2]));
    thread::sleep(MINUTE);
}

/// Say that there are so many pages, and answer each note of the window: the turn, what it is about, and its value.
fn answer(reader: &Reader, mut orders: Orders, pages: usize, with: fn(&Reader, u32, u8, u64)) {
    reader.note(0, COUNT, pages as u64).unwrap();
    send(reader, SIZES, &write_sizes(&vec![Size::new(60_000, 80_000); pages]));
    // One thread only listens, as it hears which places are free again.
    let (tell, told) = channel();
    thread::spawn(move || while orders.hear().is_ok_and(|order| tell.send(order).is_ok()) {});
    let mut turn = 0;
    for order in told {
        match order {
            Order::Turn(new) => turn = new,
            Order::Note { about, value } => with(reader, turn, about, value),
            _ => {}
        }
    }
}

/// The right page with more to come, and then another one.
fn wrong_letters(reader: &Reader, turn: u32, about: u8, value: u64) {
    if about == LETTERS {
        send_in(reader, turn, TEXT, &write_head(0, true));
        send_in(reader, turn, TEXT, &write_head(7, false));
    } else {
        whole(reader, turn, about, value);
    }
}

/// 64 MB of one page, and then the end.
fn long_paper(reader: &Reader, turn: u32) {
    let sheet = [&write_head(0, true)[..], &[b' '; 1 << 19]].concat();
    (0..128).for_each(|_| send_in(reader, turn, PAPER, &sheet));
    send_in(reader, turn, PAPER, &write_head(0, false));
}

/// The whole page is a link, and it is said twice.
fn letters_and_links(reader: &Reader, turn: u32, page: usize) {
    let area = Area {
        left: 0,
        top: 0,
        right: 60_000,
        bottom: 80_000,
    };
    for to in [1, 2] {
        let to = To::Page(to);
        send_in(reader, turn, LINKS, &link::write(page, &[Link { area, to }]));
    }
    send_in(reader, turn, TEXT, &write_head(page, false));
}

fn send(reader: &Reader, about: u8, bytes: &[u8]) {
    send_in(reader, 0, about, bytes);
}

fn send_in(reader: &Reader, turn: u32, about: u8, bytes: &[u8]) {
    // Nothing when the window has begun another turn, and an error when it has ended this process.
    let Ok(Some(mut room)) = reader.room(turn, 0) else {
        return;
    };
    room.write(0, bytes).unwrap();
    let length = bytes.len() as u32;
    let _ = room.send(Piece::Bytes(Bytes { about, length }), 0);
}

fn draw(reader: &Reader, turn: u32, [width, height]: [u32; 2]) {
    let picture = Picture {
        points: Points::Bgra,
        width,
        height,
        row: width * 4,
        colours: [1, 13, 2, 1],
    };
    if let Ok(Some(room)) = reader.room(turn, 0) {
        let _ = room.send(Piece::Picture(picture), 0);
    }
}

/// `run` gives the main loop back while the last reader still ends. What a reader said then was read by the
/// wrong thread, which stopped the program.
pub fn a_reader_is_heard_when_nobody_owns_the_loop(app: &gtk::Application) {
    let seen = Seen::open(app, "Late.pdf", &pdf(1));
    thread::sleep(Duration::from_secs(1));
    until("the page is shown", || seen.parts::<gtk::Button>().len() == 6);
    seen.close(app);
}
