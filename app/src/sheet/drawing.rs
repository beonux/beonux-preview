// SPDX-License-Identifier: GPL-3.0-or-later
//! From finished parts to the screen.

use beonux_common::handover::Held;
use beonux_common::handover::words::{Picture, Points};
use beonux_preview_core::sight::Sight;
use beonux_preview_core::text::Area;
use beonux_preview_core::view::{Column, Part};
use gtk::prelude::*;
use gtk::{gdk, glib, graphene, gsk};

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
pub fn draw(
    snapshot: &gtk::Snapshot,
    sight: &Sight,
    shown: &[Shown],
    scale: f64,
    marks: impl Fn(usize) -> Vec<(Area, gdk::RGBA)>,
) {
    let (column, frame) = (sight.column(), sight.frame());
    let room = graphene::Rect::new(
        0.0,
        0.0,
        (f64::from(frame.width) / scale) as f32,
        (f64::from(frame.height) / scale) as f32,
    );
    snapshot.push_clip(&room);
    let place = Place {
        corner: sight.corner().map(|side| side as f64),
        scale,
    };
    for page in column.seen(frame) {
        let Some(paper) = sheet(column, page) else { continue };
        let marks = marks(page);
        if marks.is_empty() {
            draw_page(snapshot, sight, shown, (page, paper), &place);
            continue;
        }
        // The marks colour the paper like a pen does, and black letters stay black.
        snapshot.push_blend(gsk::BlendMode::Multiply);
        draw_page(snapshot, sight, shown, (page, paper), &place);
        snapshot.pop();
        for (area, colour) in marks {
            let [x, y, right, below] = sight.lies(page, area).unwrap_or_default().map(|side| side as f64);
            snapshot.append_color(&colour, &place.on_screen([x, y, right - x, below - y]));
        }
        snapshot.pop();
    }
    snapshot.pop();
}

/// Where the column stands in the window, in points of the screen, and how many of them GTK counts as one.
struct Place {
    corner: [f64; 2],
    scale: f64,
}

impl Place {
    fn on_screen(&self, [x, y, width, height]: [f64; 4]) -> graphene::Rect {
        let [left, top] = self.corner;
        let [x, y, width, height] = [x + left, y + top, width, height].map(|side| (side / self.scale) as f32);
        graphene::Rect::new(x, y, width, height)
    }
}

/// White paper, and the finished parts of its page.
fn draw_page(
    snapshot: &gtk::Snapshot,
    sight: &Sight,
    shown: &[Shown],
    (page, paper): (usize, [f64; 4]),
    place: &Place,
) {
    snapshot.append_color(&gdk::RGBA::WHITE, &place.on_screen(paper));
    let same = |shown: &&Shown| shown.part.page == page && shown.look.quarters == sight.look().quarters;
    for Shown { look, part, texture } in shown.iter().filter(same) {
        let grown = f64::from(sight.look().dots) / f64::from(look.dots);
        let [x, y, width, height] = [part.left, part.top, part.width, part.height].map(|side| f64::from(side) * grown);
        snapshot.append_texture(texture, &place.on_screen([paper[0] + x, paper[1] + y, width, height]));
    }
}

fn sheet(column: &Column, page: usize) -> Option<[f64; 4]> {
    let (left, top, width, height) = column.sheet(page)?;
    Some([left.into(), top as f64, width.into(), height.into()])
}
