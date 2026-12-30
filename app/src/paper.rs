// SPDX-License-Identifier: GPL-3.0-or-later
//! The file with the pages for a printer. It is private and goes when nobody needs it any more.

use std::fs::File;
use std::io::{Error, Result};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use gtk::gio;
use gtk::prelude::FileExt;

/// A file that only this person can read, and that is deleted when this is dropped.
#[derive(Debug)]
pub struct Paper(PathBuf);

impl Paper {
    /// Make an empty one, and open it for writing. The number says how many bytes it may get: half of what is
    /// free, so that no document fills the disk, or the memory where such files lie in it.
    ///
    /// # Errors
    ///
    /// When there is no room, or no right to write.
    pub fn new() -> Result<(Self, File, u64)> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "beonux-preview-{}-{}.pdf",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let folder = std::env::temp_dir();
        let place = folder.join(name);
        let about = gio::File::for_path(folder)
            .query_filesystem_info(gio::FILE_ATTRIBUTE_FILESYSTEM_FREE, None::<&gio::Cancellable>);
        let free = about
            .map_err(Error::other)?
            .attribute_uint64(gio::FILE_ATTRIBUTE_FILESYSTEM_FREE);
        // One that is there already is not ours, so it is never written to.
        let file = File::options().write(true).create_new(true).mode(0o600).open(&place)?;
        Ok((Self(place), file, free / 2))
    }

    /// Let the desktop print it, after it has asked the person how.
    pub fn print(
        self,
        window: &gtk::ApplicationWindow,
        title: &str,
        ends: &gio::Cancellable,
        done: impl FnOnce() + 'static,
    ) {
        let dialog = gtk::PrintDialog::builder().title(title).build();
        let file = gio::File::for_path(&self.0);
        dialog.print_file(Some(window), None, &file, Some(ends), move |_| {
            // The desktop has read it, or the person changed their mind. It tells about a printer itself.
            drop(self);
            done();
        });
    }
}

impl Drop for Paper {
    fn drop(&mut self) {
        // It fails only when somebody else has deleted it.
        let _ = std::fs::remove_file(&self.0);
    }
}
