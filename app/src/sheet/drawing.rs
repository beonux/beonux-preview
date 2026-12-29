// SPDX-License-Identifier: GPL-3.0-or-later
//! From finished parts to the screen.

use beonux_common::handover::Held;
use beonux_common::handover::words::{Picture, Points};
use beonux_preview_core::sight::Sight;
use beonux_preview_core::view::{Column, Part};
use gtk::prelude::*;
use gtk::{gdk, glib, graphene};

use super::Shown;
use crate::book::PLACE;

/// A window that is larger than a place shows less at its lower edge, instead of nothing.
pub fn within_a_place(width: u32, height: u32) -> [u32; 2] {
    let width = width.clamp(1, 16_384);
    [width, height.clamp(1, (PLACE / 4) as u32 / width)]
}

/// The picture in this piece, if it is the part that was asked for.
pub fn texture(held: &Held, picture: Picture, part: Part) -> Option<gdk::Texture> {
    let right = picture.points == Points::Bgra && (picture.width, picture.height) == (part.width, part.height);
    if !right {
        return None;
    }
    let mut bytes = vec![0; held.bytes()];
    held.copy(&mut bytes);
    let sides = [part.width, part.height].map(u32::cast_signed);
    let texture = gdk::MemoryTexture::new(
        sides[0],
        sides[1],
        gdk::MemoryFormat::B8g8r8a8Premultiplied,
        &glib::Bytes::from_owned(bytes),
        picture.row as usize,
    );
    Some(texture.upcast())
}

/// Draw white paper for each page that is seen, and on it what is finished.
pub fn draw(snapshot: &gtk::Snapshot, sight: &Sight, shown: &[Shown], scale: f64) {
    let (column, frame) = (sight.column(), sight.frame());
    let room = graphene::Rect::new(
        0.0,
        0.0,
        (f64::from(frame.width) / scale) as f32,
        (f64::from(frame.height) / scale) as f32,
    );
    snapshot.push_clip(&room);
    let (left, top) = corner(sight);
    for page in column.seen(frame) {
        let Some(paper) = sheet(column, page) else { continue };
        let on_screen = |[x, y, width, height]: [f64; 4]| {
            let [x, y, width, height] = [(x + left) / scale, (y + top) / scale, width / scale, height / scale];
            graphene::Rect::new(x as f32, y as f32, width as f32, height as f32)
        };
        snapshot.append_color(&gdk::RGBA::WHITE, &on_screen(paper));
        let same = |shown: &&Shown| shown.part.page == page && shown.look.quarters == sight.look().quarters;
        for shown in shown.iter().filter(same) {
            let grown = f64::from(sight.look().dots) / f64::from(shown.look.dots);
            let part = [shown.part.left, shown.part.top, shown.part.width, shown.part.height];
            let [x, y, width, height] = part.map(|side| f64::from(side) * grown);
            snapshot.append_texture(&shown.texture, &on_screen([paper[0] + x, paper[1] + y, width, height]));
        }
    }
    snapshot.pop();
}

/// Where the column begins in the window. What is smaller than the window stands in the middle.
fn corner(sight: &Sight) -> (f64, f64) {
    let (column, frame) = (sight.column(), sight.frame());
    let spare = |room: u32, side: f64| ((f64::from(room) - side) / 2.0).max(0.0).floor();
    (
        spare(frame.width, column.width().into()) - f64::from(frame.left),
        spare(frame.height, column.height() as f64) - frame.top as f64,
    )
}

fn sheet(column: &Column, page: usize) -> Option<[f64; 4]> {
    let (left, top, width, height) = column.sheet(page)?;
    Some([left.into(), top as f64, width.into(), height.into()])
}
