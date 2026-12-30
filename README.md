<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# beonux-preview

Look at pictures and PDF files, in Beonux and on other Linux desktops.

**In preparation.** The window opens PNG, JPEG, TIFF, HEIC and AVIF pictures and PDF files, also those with a password. It turns pages, enlarges and rotates them, by mouse, touch and keyboard, in English and French. It finds words in the whole file and copies letters from a page. It shows what a file says about itself, prints through the desktop, and asks before it opens a link, with the whole address. No Beonux image has the app yet. [The design](docs/DESIGN.md) lists the steps.

It will not change files, fill in forms or run what is inside a PDF.

## Checks

`make check` runs the lint and the tests. It needs Linux, `libpoppler-glib-dev`, `libgtk-4-dev` and `libheif1` with its decoder for AVIF. `reader/tests/reader.rs` opens PDF files made in the test, turned, cut and changed ones too. `make window` uses the app as a person would, on a screen that nobody sees, also with a reader that a hostile file has taken over. It needs GTK 4.16 or later and xvfb. Both this and `make coverage` name each line that no test reaches, and `make bench` fails when a limit is passed. `make fuzz` sends random bytes to the head of a picture, to its tags, and to what window and reader say to each other. On an Apple computer, 29 December 2026, laying out 10,000 pages took 22 microseconds, and finding what is seen after a scroll took 56 ns.

`make lean` checks [proofs](proofs/PreviewProofs/View.lean) about a model of the pages, written by hand from the code:

- The window shows exactly what a page and its frame have in common.
- A part is never larger than the window, however large the page is.
- Pages never touch each other.
- A place that is kept never lies outside its page.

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
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

## License

[GPL 3.0 or later](LICENSE), as the PDF library poppler asks for it.
