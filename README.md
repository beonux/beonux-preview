<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-preview</h1>

<p align="center">
  Look at pictures and PDF files, in Beonux and on other Linux desktops. In preparation.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-preview/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-preview/ci.yml?style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-preview/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-preview"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-preview?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="https://www.bestpractices.dev/projects/19071"><img src="https://img.shields.io/cii/percentage/19071?style=for-the-badge&amp;label=OpenSSF%20Best%20Practices&amp;logo=openssf" alt="OpenSSF Best Practices" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg?style=for-the-badge" alt="License: GPL-3.0-or-later" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Rust-1.92-93450a.svg?style=for-the-badge&amp;logo=rust" alt="Rust 1.92 or later" height="28" /></a>
</p>

<p align="center">
  There is no demo yet: the app is in preparation, and its pictures come with the first release.
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-preview ecosystem**

- [The beonux-preview ecosystem](#the-beonux-preview-ecosystem)

**Reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-preview](#when-not-to-use-beonux-preview)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

**In preparation.** The app is part of the Beonux image, which has no release yet, and there is no package for other systems. You can build it on Linux:

```sh
git clone https://github.com/beonux/beonux-preview.git
cd beonux-preview
make app
sudo make install
```

`sudo make install` puts the app, its reader and its entry for the launcher under `/usr`. `sudo make uninstall` takes them away again. [Packaging](docs/packaging.md) is for those who bring it to another distribution.

---

## Requirements

- Linux 6.2 or later. On an older one no file opens, because the lock around the reader is missing.
- GTK 4.16 or later (`libgtk-4-dev`) and poppler (`libpoppler-glib-dev`).
- `libheif1` for HEIC photos, with its decoder for AVIF.
- Rust 1.92 or later to build it.

---

## Quick Start

```sh
beonux-preview holiday.jpg
beonux-preview ticket.pdf
```

Or start it from the launcher and press Ctrl and O to open a file. Ctrl and F searches the whole file.

---

## The beonux-preview ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-app-store](https://github.com/beonux/beonux-app-store) | A small set of apps, each tried on Beonux, installed with one press. In preparation. | Apps |
| [beonux-text-editor](https://github.com/beonux/beonux-text-editor) | Write and change texts and code. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Pictures | PNG, JPEG, TIFF, HEIC and AVIF, upright however the camera was held | Works in the tests |
| PDF | Pages of any size, also in a file with a password | Works in the tests |
| Reading | Turn pages, enlarge and rotate by mouse, touch and keyboard | Works in the tests |
| Text | Find words in the whole file, and copy letters from a page | Works in the tests |
| Information | What a file says about itself, such as its title or the camera | Works in the tests |
| Links | Asks before it opens one, with the whole address | Works in the tests |
| Printing | Through the window of the desktop | Works in the tests |
| Languages | English and French | Works in the tests |
| In Beonux | Opened from Files | Works in the test images |

---

## Ecosystem comparison

Preview only shows a file. For notes, forms and other documents take [Papers](https://apps.gnome.org/Papers/) or [Okular](https://apps.kde.org/okular/). [Coming from another viewer](docs/COMPARISON.md) says what is different. Nobody has measured it against another app.

---

## Benchmarks

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| Lay out 10,000 pages | 22 microseconds | Apple computer, 29 December 2026 |
| Find what is seen after a scroll | 56 ns | Apple computer, 29 December 2026 |
| Memory with a PDF of 40 pages | 118 MB for the window and 22 MB for the reader | Virtual machine without a graphics card, 29 December 2026 |

The memory is 20 MB above our [limit](docs/DESIGN.md#limits) of 120 MB. `make bench` fails when a limit of time is passed.

---

## Features

### Two programs, one of them locked in

The window never reads your file. It hands the open file to a second program, the reader, which locks itself in before it reads the first byte. A damaged file can then stop the reader, but it reaches no other file, no network and no other program.

### Pictures and PDF files

The window opens PNG, JPEG, TIFF, HEIC and AVIF pictures and PDF files, also those with a password. It turns pages, enlarges and rotates them, by mouse, touch and keyboard, in English and French. It finds words in the whole file and copies letters from a page.

### Before something leaves the window

It shows what a file says about itself, prints through the desktop, and asks before it opens a link, with the whole address. It sends nothing to the internet by itself. A place in a photo is shown as text, never on a map.

---

## Configuration

There are no settings. The app follows the desktop between light and dark, and between English and French.

| Keys | What they do |
| :--- | :--- |
| Ctrl and O | Open a file |
| Ctrl and F | Search |
| Ctrl with plus, minus or 0 | Larger, smaller, or 100% |
| Ctrl and R | Rotate |
| Ctrl and I | Show what the file says about itself |
| Ctrl and P | Print |
| F1 | Open the Preview User Guide |
| Ctrl and W | Close the window |
| Ctrl and Q | Quit Preview |

---

## Examples

Preview is an app, so there is no code to copy. Its tests make their own files and use it as a person would: [reader/tests/reader.rs](reader/tests/reader.rs) opens PDF files that are turned, cut and changed.

---

## When not to use beonux-preview

- **To change a file.** It will not change files, fill in forms or run what is inside a PDF. Your file stays as it is.
- **For a film or a page of the web.** It shows pictures and PDF files only.
- **To look through all your pictures.** It shows one file in one window, without a list.
- **For work that cannot wait.** It is in preparation.

---

## Development

[DEVELOPMENT.md](DEVELOPMENT.md) lists each command and what it needs. [The design](docs/DESIGN.md) lists the steps.

`make check` runs the lint and the tests. It needs Linux, `libpoppler-glib-dev`, `libgtk-4-dev` and `libheif1` with its decoder for AVIF. `reader/tests/reader.rs` opens PDF files made in the test, turned, cut and changed ones too.

`make window` uses the app as a person would, on a screen that nobody sees. It also runs against a reader that a hostile file has taken over. It needs GTK 4.16 or later and xvfb. Both this and `make coverage` name each line that no test reaches, and `make bench` fails when a limit is passed. `make fuzz` sends random bytes to the head of a picture, to its tags, and to what window and reader say to each other.

`make lean` checks [proofs](proofs/PreviewProofs/View.lean) about a model of the pages, written by hand from the code:

- The window shows exactly what a page and its frame have in common.
- A part is never larger than the window, however large the page is.
- Pages never touch each other.
- A place that is kept never lies outside its page.

`make anneal` checks the compiled Rust MIR of [`between`](core/src/inside.rs) and [`fits_page`](core/src/limit.rs) directly against their specifications in [`proofs/anneal/`](proofs/anneal/).

---

## Security

The reader is locked in with [beonux-common](https://github.com/beonux/beonux-common). The [threat model](docs/THREAT_MODEL.md) names each threat, what stops it, and what is not stopped: a fault in Linux itself, for one.

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- [The design](docs/DESIGN.md): what must hold, the limits and the steps
- [Architecture](docs/ARCHITECTURE.md): the two programs and how a file is opened
- [Threat model](docs/THREAT_MODEL.md): what it protects against, and what not
- [Dependencies](docs/DEPENDENCIES.md): what comes from elsewhere, and why
- [Check who signed it](docs/VERIFYING.md): commits, tags and files
- [User manual](docs/USER-MANUAL.md), also [in French](docs/USER-MANUAL.fr.md): everything that the app does, and its keys. Also [in the Beonux handbook](https://docs.beonux.com/manuals/preview/) from release 0.0.1 on
- [Coming from another app](docs/COMPARISON.md): how to change, and what is different
- [Decisions](docs/adr/README.md): what was decided, and why
- [Packaging](docs/packaging.md): for the maintainers of a distribution
- [Development](DEVELOPMENT.md): the commands
- [Contributing](CONTRIBUTING.md) and [support](SUPPORT.md)
- [Changelog](CHANGELOG.md)

---

## Stability guarantees

This is `0.0.1`, before its first release. What the app does may change before `1.0.0`, and the [changelog](CHANGELOG.md) says how.

---

## License

[GPL 3.0 or later](LICENSE), as the PDF library poppler asks for it.
