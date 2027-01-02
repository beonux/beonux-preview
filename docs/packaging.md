<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# For those who package Preview

This page is for the maintainers of a distribution. Preview has no release yet, and nobody packages it but Beonux itself. [`pkg/`](../pkg/) has recipes for Arch Linux, Fedora, and Debian and Ubuntu. Before each release, CI builds the package on Debian, Ubuntu, Fedora and Arch Linux, installs it, uses it and takes it away.

## Licence

The app is under `GPL-3.0-or-later`, the scripts under the licence that each of them names. `reuse lint` passes. The programs contain Rust crates of others: the list of parts beside each release (`beonux-preview-VERSION.spdx.json`, and the same as CycloneDX in `beonux-preview-VERSION.cdx.json`) names each one with its licence and checksum. `deny.toml` says which licences may come in.

## What It Needs

- To build: Rust 1.92 or later, `make`, GTK 4.16 or later (`libgtk-4-dev`, `gtk4`) and poppler with its GLib part (`libpoppler-glib-dev`, `poppler-glib`).
- To run: GTK 4, cairo, poppler with its GLib part, and libheif with a decoder for AVIF (`libheif1`, `libheif`).

The window needs Rust 1.92 because of its GTK crates. A newer Rust is asked for only with a new version, and the changelog says so.

## Build without a Network

A release has two archives: the source, and `-crates` with every crate it needs. Unpack both in the same folder: the second one puts `vendor/` and `.cargo/config.toml` into the source.

```sh
tar xf beonux-preview-VERSION.tar.gz
tar xf beonux-preview-VERSION-crates.tar.gz
cd beonux-preview-VERSION
make install DESTDIR="$PWD/package" PREFIX=/usr
```

`Cargo.lock` is in the source, and every build uses `--locked`. One crate, [beonux-common](https://github.com/beonux/beonux-common), comes from Git at a fixed commit until the family is on crates.io; the archive holds it as well. To make the same archives from Git: `scripts/release.sh beonux-preview source`.

## What It Installs

| File | What It Is |
| :--- | :--- |
| `PREFIX/bin/beonux-preview` | the window |
| `PREFIX/libexec/beonux-preview-reader` | the program that opens a file, locked in |
| `PREFIX/share/applications/org.beonux.Preview.desktop` | the entry for the launcher |
| `PREFIX/share/man/man1/beonux-preview.1` | the manual page |
| `PREFIX/share/man/fr/man1/beonux-preview.1` | the manual page in French |
| `PREFIX/share/doc/beonux-preview/USER-MANUAL.md` | the offline user guide opened by F1 |
| `PREFIX/share/doc/beonux-preview/USER-MANUAL.fr.md` | the user manual in French |
| `PREFIX/share/bash-completion/completions/`, `PREFIX/share/fish/vendor_completions.d/`, `PREFIX/share/zsh/site-functions/` | what each shell offers on Tab |
| `PREFIX/share/licenses/beonux-preview/` | the licences. The recipes add `crates.txt`, with the licence text of every crate inside the program, as most of them ask |

`make uninstall` takes the same `DESTDIR` and `PREFIX`, and removes exactly these. `make verify-install` tries both and compares the files with this list. The app needs no network, no service and no right of its own.

The window starts the reader from `libexec` beside its own `bin`. A distribution that has no `libexec` must not move it without a change in `app/src/book.rs`. Linux 6.2 or later is needed: on an older one no file opens, because the lock around the reader is missing. Please do not take that lock away; the [threat model](THREAT_MODEL.md) says why.

## Tests

`make check` runs the lint and the tests, `make window` uses the app on a screen that nobody sees (it needs `xvfb`). [DEVELOPMENT.md](../DEVELOPMENT.md) lists the rest.

## Check What You Got

`SHA256SUMS` lies beside each release. The files are attested by GitHub, so this says which commit and which workflow made them:

```sh
gh attestation verify beonux-preview-VERSION.tar.gz --repo beonux/beonux-preview
```

## Problems

Please report a fault of the package itself to your distribution, and one of the app to [the issues](https://github.com/beonux/beonux-preview/issues). [SECURITY.md](../SECURITY.md) says how to report a vulnerability, and how soon you get an answer.
