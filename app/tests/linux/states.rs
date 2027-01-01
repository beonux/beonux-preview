// SPDX-License-Identifier: GPL-3.0-or-later
//! The program where a package puts it, and a file that its owner locked.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Child, Command};

use super::{Seen, pdf, until};

/// A file that is there, but that nobody may read, says what a person can look at.
pub fn forbidden(app: &gtk::Application) {
    let place = std::env::temp_dir().join(format!("beonux-preview-forbidden-{}.pdf", std::process::id()));
    fs::write(&place, pdf(1)).unwrap();
    fs::set_permissions(&place, Permissions::from_mode(0o000)).unwrap();
    let seen = Seen::open_at(app, &place);
    seen.wait_for("It could not be opened. Check that it is still there and that you may read it.");
    seen.close(app);
    fs::remove_file(place).unwrap();
}

/// The names of the processes that this one has started.
fn started_by(program: &Child) -> Vec<String> {
    let id = program.id();
    let children = fs::read_to_string(format!("/proc/{id}/task/{id}/children")).unwrap_or_default();
    let name = |child: &str| fs::read_link(format!("/proc/{child}/exe")).ok();
    let names = children.split_whitespace().filter_map(name);
    names.map(|name| name.display().to_string()).collect()
}

/// The first start as a package leaves it: the program in `bin`, and its reader in `libexec`.
pub fn installed(_: &gtk::Application) {
    let prefix = std::env::temp_dir().join(format!("beonux-preview-prefix-{}", std::process::id()));
    let built = PathBuf::from(env!("CARGO_BIN_EXE_beonux-preview"));
    let [program, reader] = ["bin/beonux-preview", "libexec/beonux-preview-reader"].map(|name| {
        let place = prefix.join(name);
        fs::create_dir_all(place.parent().unwrap()).unwrap();
        fs::copy(built.with_file_name(place.file_name().unwrap()), &place).unwrap();
        place
    });
    let page = prefix.join("One.pdf");
    fs::write(&page, pdf(1)).unwrap();
    let mut program = Command::new(program).arg(page).spawn().unwrap();
    let reader = reader.display().to_string();
    until("the reader of the package", || started_by(&program).contains(&reader));
    program.kill().unwrap();
    program.wait().unwrap();
    fs::remove_dir_all(prefix).unwrap();
}
