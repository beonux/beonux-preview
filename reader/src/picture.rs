// SPDX-License-Identifier: GPL-3.0-or-later
//! Unpacks a picture and draws it as a page.

use std::fs::File;
use std::io::Read;

use beonux_preview_core::ask::Trouble;
use beonux_preview_core::photo::{self, About, Photo, Stands};
use beonux_preview_core::view::Size;
use cairo::{Context, Extend, Format, ImageSurface};
use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::facts::{self, Facts};
use crate::heif;
use crate::page::turn;

/// The largest file of a picture. The kinds that Preview reads are never larger than their points
/// by much, and those have a limit of their own.
const BYTES: u64 = 1 << 30;

/// A picture in the colours of a screen, with the points as they are stored.
pub struct Unpacked {
    points: ImageSurface,
    photo: Photo,
    /// What it says about itself.
    pub facts: Facts,
}

impl Unpacked {
    /// Unpack the picture in this file. GTK reads PNG, JPEG and TIFF by itself, inside of this
    /// process. For any other kind it would start a program, so none gets that far.
    pub fn open(file: File) -> Result<Self, Trouble> {
        let mut bytes = Vec::new();
        file.take(BYTES).read_to_end(&mut bytes).map_err(|_| Trouble::Broken)?;
        let kind = photo::kind(&bytes);
        let (points, photo, about) = if photo::is_heif(&bytes) {
            heif::unpack(&bytes)?
        } else {
            by_gtk(bytes)?
        };
        let facts = facts::of_picture(kind, photo, about);
        Ok(Self { points, photo, facts })
    }

    /// The size of its page.
    pub fn size(&self) -> Size {
        self.photo.page()
    }

    /// Draw it, upright, on a paper whose unit is a point of 1/72 inch.
    pub fn render(&self, paper: &Context) -> Result<(), cairo::Error> {
        let Stands { mirrored, quarters } = self.photo.stands;
        let size = self.photo.paper();
        let (width, height) = (f64::from(size.width()) / 100.0, f64::from(size.height()) / 100.0);
        turn(paper, (width, height), quarters);
        if mirrored {
            paper.translate(width, 0.0);
            paper.scale(-1.0, 1.0);
        }
        paper.rectangle(0.0, 0.0, width, height);
        paper.scale(
            width / f64::from(self.points.width()),
            height / f64::from(self.points.height()),
        );
        paper.set_source_surface(&self.points, 0.0, 0.0)?;
        // The edge would mix with the white around it.
        paper.source().set_extend(Extend::Pad);
        paper.fill()
    }
}

/// The points of a PNG, a JPEG or a TIFF, its head, and what it says about itself.
fn by_gtk(bytes: Vec<u8>) -> Result<(ImageSurface, Photo, About), Trouble> {
    let photo = photo::read(&bytes).ok_or(Trouble::Broken)?;
    if photo.is_too_large() {
        return Err(Trouble::Large);
    }
    let about = photo::about(&bytes);
    let texture = gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes)).map_err(|_| Trouble::Broken)?;
    let points = unpack(&texture).map_err(|_| Trouble::Large)?;
    Ok((points, photo, about))
}

/// The points of a picture: blue, green, red and cover for each, in the colours of a screen.
fn unpack(texture: &gdk::Texture) -> Result<ImageSurface, cairo::Error> {
    let mut points = ImageSurface::create(Format::ARgb32, texture.width(), texture.height())?;
    let row = points.stride() as usize;
    texture.download(&mut points.data().map_err(|_| cairo::Error::NoMemory)?, row);
    Ok(points)
}
