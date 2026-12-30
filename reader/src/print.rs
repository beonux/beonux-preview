// SPDX-License-Identifier: GPL-3.0-or-later
//! A new PDF of the whole file, for a printer.
//!
//! The printer never gets the file itself: what is hidden in it, such as programs and other
//! files, stays behind, and a file with a password prints like any other.

use std::cell::RefCell;
use std::io::{Result, Write};
use std::rc::Rc;

use cairo::{Context, Error, PdfSurface};

use crate::page::Leaf;

/// What cairo has written and nobody has taken yet.
#[derive(Clone, Default)]
struct Written(Rc<RefCell<Vec<u8>>>);

impl Write for Written {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        self.0.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

/// Write each page, and hand over the bytes as they come, with the number of the page. It stops
/// when `take` says false.
pub fn print<'a>(
    pages: impl Iterator<Item = Option<Leaf<'a>>>,
    mut take: impl FnMut(usize, Vec<u8>) -> Result<bool>,
) -> Result<()> {
    let written = Written::default();
    let broken = std::io::Error::other;
    let surface = PdfSurface::for_stream(1.0, 1.0, written.clone()).map_err(broken)?;
    let mut last = 0;
    for (number, page) in pages.enumerate() {
        // As on the screen, a page that cannot be read is white paper.
        page.iter().try_for_each(|page| put(&surface, page)).map_err(broken)?;
        last = number;
        if !take(number, written.0.take())? {
            return Ok(());
        }
    }
    surface.finish_output_stream().map_err(|error| error.error)?;
    take(last, written.0.take()).map(drop)
}

fn put(surface: &PdfSurface, page: &Leaf) -> std::result::Result<(), Error> {
    let size = page.size();
    surface.set_size(f64::from(size.width()) / 100.0, f64::from(size.height()) / 100.0)?;
    let paper = Context::new(surface)?;
    match page {
        Leaf::Pdf(page) => page.render_for_printing(&paper),
        Leaf::Picture(picture) => picture.render(&paper)?,
    }
    paper.show_page()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_there_at_once() {
        let mut written = Written::default();
        written.write_all(b"one").unwrap();
        written.flush().unwrap();
        assert_eq!(written.0.take(), b"one");
    }
}
