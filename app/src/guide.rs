// SPDX-License-Identifier: GPL-3.0-or-later
//! Universal Beonux `b` app menu footer (User Guide, About, Quit) and offline User Guide launcher.

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use beonux_look::menu::{self, Line};
use beonux_look::symbol::known;
use gtk::accessible::Property;
use gtk::prelude::*;

/// Translated footer labels for the shared `b` menu structure.
pub struct MenuFooter<'a> {
    /// Label for the User Guide menu item.
    pub guide_label: &'a str,
    /// Label for the About menu item.
    pub about_label: &'a str,
    /// Detailed GTK action for the About menu item.
    pub about_action: &'a str,
    /// Label for the Quit menu item.
    pub quit_label: &'a str,
}

/// Build the `b` menu button: app-specific lines, then hairline + User Guide / About, then hairline + Quit.
#[must_use]
pub fn build_menu(menu_name: &str, actions: &[Line<'_>], footer: &MenuFooter<'_>) -> gtk::MenuButton {
    let button = menu::of(menu_name, actions);
    let popover = button.popover().expect("menu button has a popover");
    let list = popover
        .child()
        .and_downcast::<gtk::Box>()
        .expect("menu popover has a list");
    list.append(&divider());
    list.append(&menu_row(
        "help-browser-symbolic",
        footer.guide_label,
        "F1",
        "win.guide",
        &popover,
    ));
    list.append(&menu_row(
        "help-about-symbolic",
        footer.about_label,
        "",
        footer.about_action,
        &popover,
    ));
    list.append(&divider());
    list.append(&menu_row(
        "application-exit-symbolic",
        footer.quit_label,
        "Ctrl Q",
        "app.quit",
        &popover,
    ));
    button
}

fn divider() -> gtk::Separator {
    let separator = gtk::Separator::new(gtk::Orientation::Horizontal);
    separator.add_css_class("menu-sep");
    separator
}

fn menu_row(symbol: &str, name: &str, keys: &str, action: &str, popover: &gtk::Popover) -> gtk::Button {
    let parts = gtk::Box::new(gtk::Orientation::Horizontal, 13);
    parts.append(&gtk::Image::from_icon_name(known(symbol)));
    let label = gtk::Label::builder().label(name).xalign(0.0).hexpand(true).build();
    let shortcut = gtk::Label::builder().label(keys).css_classes(["quiet"]).build();
    parts.append(&label);
    parts.append(&shortcut);
    let item = gtk::Button::builder().child(&parts).build();
    item.set_detailed_action_name(action);
    item.update_property(&[Property::Label(name), Property::KeyShortcuts(keys)]);
    let menu = popover.downgrade();
    item.connect_clicked(move |_| {
        menu.upgrade().inspect(gtk::Popover::popdown);
    });
    item
}

/// Open the offline User Guide in `beonux-text-editor` (falling back to rendered man page and `xdg-open`).
pub fn open(package: &str) {
    open_path(find(package), "beonux-text-editor", "xdg-open");
}

fn open_path(path: Option<PathBuf>, primary: &str, fallback: &str) {
    if let Some(path) = path {
        let _ = launch_with(&path, primary, fallback);
    }
}

/// Find the installed `USER-MANUAL.md`, or render the installed man page into a clean read-only text file.
#[must_use]
pub fn find(package: &str) -> Option<PathBuf> {
    let executable = std::env::current_exe().ok();
    let prefixes = [Path::new("/usr/share/doc"), Path::new("/usr/local/share/doc")];
    find_in(executable.as_deref(), &prefixes, package, |name| {
        render_manpage_with("man", name, &std::env::temp_dir())
    })
}

fn find_in(
    executable: Option<&Path>,
    prefixes: &[&Path],
    package: &str,
    render: impl FnOnce(&str) -> Option<PathBuf>,
) -> Option<PathBuf> {
    if let Some(found) = executable.and_then(|path| beside_executable(path, package)) {
        return Some(found);
    }
    for prefix in prefixes {
        let candidate = prefix.join(package).join("USER-MANUAL.md");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    render(package)
}

fn beside_executable(executable: &Path, package: &str) -> Option<PathBuf> {
    let installed = executable
        .parent()?
        .parent()?
        .join("share/doc")
        .join(package)
        .join("USER-MANUAL.md");
    if installed.is_file() {
        return Some(installed);
    }
    let development = executable.parent()?.parent()?.parent()?.join("docs/USER-MANUAL.md");
    development.is_file().then_some(development)
}

fn render_manpage_with(man: &str, package: &str, folder: &Path) -> Option<PathBuf> {
    let output = Command::new(man)
        .env("MANWIDTH", "80")
        .args(["-P", "cat", package])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() || output.stdout.is_empty() {
        return None;
    }
    let clean = strip_overstrike(&String::from_utf8_lossy(&output.stdout));
    let out = folder.join(format!("{package}-manual.txt"));
    let _ = fs::set_permissions(&out, fs::Permissions::from_mode(0o600));
    fs::write(&out, clean).ok()?;
    let _ = fs::set_permissions(&out, fs::Permissions::from_mode(0o444));
    Some(out)
}

fn strip_overstrike(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if character == '\u{8}' {
            out.pop();
        } else {
            out.push(character);
        }
    }
    out
}

fn launch_with(path: &Path, primary: &str, fallback: &str) -> bool {
    let spawn = |program: &str| {
        Command::new(program)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    };
    match spawn(primary) {
        Ok(_) => true,
        Err(error) if error.kind() == ErrorKind::NotFound => spawn(fallback).is_ok(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_overstrike_removes_man_bold_and_underline() {
        assert_eq!(
            strip_overstrike("N\x08NA\x08AM\x08ME\x08E _\x08t_\x08e_\x08x_\x08t"),
            "NAME text"
        );
    }

    #[test]
    fn guide_lookup_checks_installed_dev_prefix_and_man_fallback() {
        let root = std::env::temp_dir().join(format!("beonux-preview-guide-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let executable = root.join("usr/bin/beonux-preview");
        let guide = root.join("usr/share/doc/beonux-preview/USER-MANUAL.md");
        fs::create_dir_all(executable.parent().unwrap()).unwrap();
        fs::create_dir_all(guide.parent().unwrap()).unwrap();
        fs::write(&executable, b"").unwrap();
        fs::write(&guide, "# Guide\n").unwrap();
        assert_eq!(
            find_in(Some(&executable), &[], "beonux-preview", |_| None),
            Some(guide.clone())
        );
        open_path(Some(guide.clone()), "/bin/true", "/bin/true");
        open_path(None, "/bin/true", "/bin/true");
        fs::remove_file(&guide).unwrap();
        let development = root.join("docs/USER-MANUAL.md");
        fs::create_dir_all(development.parent().unwrap()).unwrap();
        fs::write(&development, "# Dev\n").unwrap();
        assert_eq!(
            beside_executable(&executable, "beonux-preview"),
            Some(development.clone())
        );
        fs::remove_file(&development).unwrap();
        assert_eq!(beside_executable(&executable, "beonux-preview"), None);
        let prefix = root.join("prefix");
        let prefixed = prefix.join("beonux-preview/USER-MANUAL.md");
        fs::create_dir_all(prefixed.parent().unwrap()).unwrap();
        fs::write(&prefixed, "# Prefix\n").unwrap();
        assert_eq!(
            find_in(None, &[prefix.as_path()], "beonux-preview", |_| None),
            Some(prefixed)
        );
        let fallback = root.join("man.txt");
        assert_eq!(
            find_in(None, &[root.as_path()], "missing", |_| Some(fallback.clone())),
            Some(fallback)
        );
        assert_eq!(beside_executable(Path::new("/"), "preview"), None);
        assert_eq!(beside_executable(Path::new("/a"), "preview"), None);
        assert_eq!(beside_executable(Path::new("/a/b"), "preview"), None);
        assert!(find("beonux-preview-missing-package").is_none());
        open("beonux-preview-missing-package");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn manpage_render_and_launcher_cover_success_fallback_and_errors() {
        let root = std::env::temp_dir().join(format!("beonux-preview-launch-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let fake_man = root.join("fake-man");
        fs::write(&fake_man, "#!/bin/sh\nprintf 'H\\010Hi\\n'\n").unwrap();
        fs::set_permissions(&fake_man, fs::Permissions::from_mode(0o755)).unwrap();
        let rendered = render_manpage_with(fake_man.to_str().unwrap(), "preview", &root).unwrap();
        assert_eq!(fs::read_to_string(&rendered).unwrap(), "Hi\n");
        assert!(render_manpage_with("/bin/true", "preview", &root).is_none());
        assert!(render_manpage_with("/bin/false", "preview", &root).is_none());
        assert!(render_manpage_with("/nonexistent/man", "preview", &root).is_none());
        assert!(render_manpage_with(fake_man.to_str().unwrap(), "preview", &root.join("missing")).is_none());
        let non_exec = root.join("not-exec");
        fs::write(&non_exec, b"").unwrap();
        fs::set_permissions(&non_exec, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(launch_with(&rendered, "/bin/true", "/nonexistent"));
        assert!(launch_with(&rendered, "/nonexistent-beonux-editor", "/bin/true"));
        assert!(!launch_with(&rendered, non_exec.to_str().unwrap(), "/bin/true"));
        let _ = fs::remove_dir_all(&root);
    }
}
