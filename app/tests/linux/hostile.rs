// SPDX-License-Identifier: GPL-3.0-or-later
//! A reader that a damaged file has taken over. The first word of the file says what it does.

use std::fs::File;
use std::io::Read;
use std::os::fd::OwnedFd;
use std::thread;
use std::time::Duration;

use beonux_common::handover::words::{Bytes, Order, Picture, Piece, Points};
use beonux_common::handover::{Reader, received};
use beonux_preview_core::ask::{COUNT, DRAW, SIZES, write_sizes};
use beonux_preview_core::view::Size;

/// It ends at once.
pub const GONE: &str = "gone";
/// It says things that nobody asked for, and more sizes than pages.
pub const TOO_MANY: &str = "many";
/// It draws a part with other sides than those that were asked for.
pub const WRONG_PART: &str = "part";
/// It says nothing and never ends.
pub const SILENT: &str = "none";

pub fn main() {
    let [file, _, memory, pieces, orders] = <[OwnedFd; 5]>::try_from(received().unwrap()).unwrap();
    let mut word = String::new();
    File::from(file).read_to_string(&mut word).unwrap();
    let size = std::env::args().nth(2).unwrap().parse().unwrap();
    let (reader, mut orders) = Reader::new([memory, pieces, orders], 3, size).unwrap();
    match word.as_str() {
        GONE => {}
        TOO_MANY => {
            thread::spawn(move || while orders.hear().is_ok() {});
            reader.note(0, 99, 1).unwrap();
            reader.note(0, COUNT, 2).unwrap();
            send(&reader, 99, &[7]);
            // One page of two, and then two more.
            let page = Size::new(60_000, 80_000);
            send(&reader, SIZES, &write_sizes(&[page]));
            send(&reader, SIZES, &write_sizes(&[page; 2]));
            thread::sleep(Duration::from_secs(60));
        }
        WRONG_PART => {
            reader.note(0, COUNT, 1).unwrap();
            send(&reader, SIZES, &write_sizes(&[Size::new(60_000, 80_000)]));
            let mut turn = 0;
            while let Ok(order) = orders.hear() {
                match order {
                    Order::Turn(new) => turn = new,
                    Order::Note { about: DRAW, .. } => draw(&reader, turn),
                    _ => {}
                }
            }
        }
        _ => thread::sleep(Duration::from_secs(60)),
    }
}

fn send(reader: &Reader, about: u8, bytes: &[u8]) {
    let mut room = reader.room(0, 0).unwrap().unwrap();
    room.write(0, bytes).unwrap();
    let length = bytes.len() as u32;
    room.send(Piece::Bytes(Bytes { about, length }), 0).unwrap();
}

fn draw(reader: &Reader, turn: u32) {
    let picture = Picture {
        points: Points::Bgra,
        width: 1,
        height: 1,
        row: 4,
        colours: [1, 13, 2, 1],
    };
    // Nothing when the window has begun another turn.
    if let Some(room) = reader.room(turn, 0).unwrap() {
        // It fails when the window has ended this process.
        let _ = room.send(Piece::Picture(picture), 0);
    }
}
