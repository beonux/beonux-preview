// SPDX-License-Identifier: GPL-3.0-or-later
//! The locked process that reads one file. It ends when its [`Book`] is dropped.

use std::fs::File;
use std::io::{Result, Seek, Write, pipe};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use beonux_common::handover::{Handover, Remote, Window, hand};
use beonux_preview_core::ask::{DRAW, LETTERS, LOOK, Look, PASSWORD, PRINT, WHERE, write_part};
use beonux_preview_core::view::Part;

/// Places in the shared memory: one is drawn while another is copied out.
const PLACES: u8 = 3;
/// Bytes of a place: a screen of 7,680 by 4,320 points. Linux gives memory only to what is
/// written, so a small window takes no more than it needs.
pub const PLACE: usize = 7_680 * 4_320 * 4;

/// A file that a process of its own reads.
#[derive(Debug)]
pub struct Book {
    remote: Remote,
    child: Child,
}

impl Book {
    /// Start the reader for this file. What it says comes from the [`Window`].
    ///
    /// # Errors
    ///
    /// When the program is not there, or Linux has no memory or open file left.
    pub fn open(file: &File, password: &str) -> Result<(Self, Window)> {
        let mut file = file.try_clone()?;
        file.rewind()?;
        let Handover { window, files } = Handover::new(PLACES, PLACE)?;
        let (read, mut write) = pipe()?;
        // The reader takes no more, and a pipe holds as much, so this never waits.
        let password = password.as_bytes();
        write.write_all(&password[..password.len().min(PASSWORD)])?;
        drop(write);
        let mut command = Command::new(reader_of(&std::env::current_exe()?));
        command.args([PLACES.to_string(), PLACE.to_string()]);
        let all: Vec<OwnedFd> = [file.into(), read.into()].into_iter().chain(files).collect();
        hand(&mut command, all);
        let remote = window.remote();
        let child = command.spawn()?;
        Ok((Self { remote, child }, window))
    }

    /// Ask for these parts. Parts of an earlier turn do not come any more.
    ///
    /// # Errors
    ///
    /// When the reader has stopped.
    pub fn ask(&self, look: Look, parts: &[Part]) -> Result<()> {
        self.remote.new_turn(LOOK, look.number())?;
        for [at, sides] in parts.iter().copied().filter_map(write_part) {
            self.remote.note(WHERE, at)?;
            self.remote.note(DRAW, sides)?;
        }
        Ok(())
    }
}

impl Book {
    /// Ask for the letters of a page.
    ///
    /// # Errors
    ///
    /// When the reader has stopped.
    pub fn ask_letters(&self, page: usize) -> Result<()> {
        self.remote.note(LETTERS, page as u64)
    }

    /// Ask for a PDF of everything, for a printer.
    ///
    /// # Errors
    ///
    /// When the reader has stopped.
    pub fn print(&self) -> Result<()> {
        self.remote.note(PRINT, 0)
    }
}

impl Drop for Book {
    fn drop(&mut self) {
        // It fails only when the process has ended already.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The reader beside this program, as cargo builds it, or the one that was installed with it.
fn reader_of(program: &Path) -> PathBuf {
    const NAME: &str = "beonux-preview-reader";
    let beside = program.with_file_name(NAME);
    if beside.is_file() {
        return beside;
    }
    let prefix = program.parent().and_then(Path::parent);
    prefix.unwrap_or(program).join("libexec").join(NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reader_is_found_where_make_put_it() {
        for prefix in ["/usr", "/usr/local", "/home/ana/.local"] {
            let program = Path::new(prefix).join("bin/beonux-preview");
            let reader = Path::new(prefix).join("libexec/beonux-preview-reader");
            assert_eq!(reader_of(&program), reader);
        }
    }
}
