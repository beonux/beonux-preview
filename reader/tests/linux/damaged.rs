// SPDX-License-Identifier: GPL-3.0-or-later
//! Files that were cut or changed.

use super::*;

/// Cut a good file at many places, and change a byte at many. Whatever a library makes of it,
/// each page that is promised can be asked for, and an answer or an end comes.
pub fn never_hangs() {
    let good = pdf(&[(200, 300), (300, 200)]);
    let mut files: Vec<Vec<u8>> = (0..good.len()).step_by(29).map(|at| good[..at].to_vec()).collect();
    files.extend((0..good.len()).step_by(7).map(|at| {
        let mut changed = good.clone();
        changed[at] ^= 0x15;
        changed
    }));
    files.extend(pictures::changed());
    let (tell, told) = std::sync::mpsc::channel();
    for some in files.chunks(files.len().div_ceil(4)) {
        let (some, tell) = (some.to_vec(), tell.clone());
        std::thread::spawn(move || some.iter().for_each(|file| tell.send(shows(file)).unwrap()));
    }
    let mut shown = 0;
    for _ in 0..files.len() {
        let shows = told.recv_timeout(std::time::Duration::from_secs(20));
        shown += usize::from(shows.expect("a file got no answer"));
    }
    assert!(shown > 10, "some of them can still be read");
}

fn shows(file: &[u8]) -> bool {
    let mut opened = open(file);
    let Ok(sizes) = opened.sizes() else {
        return false;
    };
    opened.ask(PLAIN, &[part(sizes.len() - 1, 0, 0, 50, 50)]);
    opened.window.hear().is_ok()
}
