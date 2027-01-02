# Changelog

## [0.0.1] - Unreleased

### Highlights

* **Pictures and PDF in one window**: with the photos of a phone too, where the system can read them.
* **A locked reader**: a process of its own reads the file, and gives up your files and the network first.
* **Never changes a file**: it looks, and an information button says what is in it.

### Changes

- The user guide and the manual pages are there in French too. F1 opens the guide in the language of the person.
- The menu behind the b ends like that of every Beonux app: the built-in user guide (F1), "About Preview", and "Quit Preview" (Ctrl Q), all shared from `beonux-common`.
- `make anneal` verifies the compiled Rust MIR of link coordinate bounds (`between`) and page-index bounds (`fits_page`) against their Lean 4 specifications.
- The menu behind the b has a last line, "About Preview", with the version, the licence and the website.
- In English a size is written as 80%, without a space. In French the space stays.
- The Beonux symbol with its menu is there before a file is open too, and when one cannot be shown.
- The window comes also when you open the app at the moment in which it ends. Nothing came then.
- A release needs the day of its version in this file, and its tag a commit of the main branch.
- Letters follow the text size that a person chose for the desktop. Nothing is cut with the largest ones in a window of 302 points, in
  English and French: long words on a button take two lines.
- The window comes after a second where the portal of the desktop does not answer. It did not come at all there.
- The bar fits at half and at a quarter of a small screen, in English and French. The buttons at its end were cut off there. The
  pages and the sizes stand in a second row, and in a narrow window below each other. What a search found does the same.
- Quiet text by night and the accent by day are a shade clearer, so words reach 7 to 1 under the pointer too.
- `make uninstall` takes away each file by its name, and a folder only when it is empty.
- The question about a link is a heading for a screen reader.
- A release has its list of parts as CycloneDX too, beside SPDX. Tests hold the text of a release, both lists and the form of the pages.
- A photo of a phone also opens where one of the decoders of libheif cannot be loaded, as on Arch Linux without the
  packages that libheif calls optional.
- On Fedora a password with an accent opens its PDF, and photos of phones open: the reader may read `/usr/lib64`, where
  Fedora keeps its libraries.
- [COMPARISON.md](docs/COMPARISON.md) has the steps for people who come from another viewer.
- Every function is within the limits of the standards: 23 known places over one are gone.
- CI checks the form of every page.
- A release is described in the layout of the organisation: highlights, changes, checksums. Each package is built, installed,
  used and taken away on Debian, Ubuntu, Fedora and Arch Linux before a release.
- `KEYS.asc` has the owner's keys, and `docs/VERIFYING.md` says how to check a commit, a tag and a file with them.
- bash, fish and zsh offer the options on Tab.
- `make window` uses none of the apps of the computer. An address in a test could open in a real browser.
- A [user manual](docs/USER-MANUAL.md), a manual page, the [decisions](docs/adr/README.md), and recipes for Arch, Debian and Ubuntu.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- `make uninstall`, and a [page](docs/packaging.md) for those who package the app for a distribution.
- Buttons, fields, choices and switches are the ones that all apps of Beonux share, as `docs/CONTROLS.md` of beonux-common says.
- ClusterFuzzLite sends random bytes to the head of a picture, its tags, and what window and reader say, for every pull request, and each night from the first release on. `make check` replays the inputs that were kept.
- Fail when a region of the code in `core` never runs in a test. Error cases that cannot happen are gone.
- Closing the window no longer stops the program in rare cases, when the reader spoke while the app ended.
- A mail link that names more than one person is no link, and a pipe with the name of a picture no longer makes the window wait.
- The reader's lock lets orders through only to the graphics chip, terminals and pipes.
- A page keeps one list of links, however often the reader says them, and the file for the printer gets at most half of the free room.
- The design.
- Where pages lie, how large they are and what the window shows of them, with tests, a benchmark and proofs.
- The locked process that draws the pages of a PDF, turned and at any size.
- PDF files with a password, also one with accents.
- Pictures: PNG, JPEG and TIFF, upright however the camera was held, up to 100 million points.
- The window: open, turn pages, enlarge, rotate and type a password, in light and dark, in English and French.
- Information: name, size, kind, title, author, day, camera and place.
- Links inside a PDF, and links to websites after a question that shows the whole address. Links to files and programs never open.
- Printing through the window of the desktop, and opening the file with another app.
- Photos of phones (HEIC) and AVIF, through libheif, which is loaded in the locked process and for these files only.
- An entry for the launcher, and `make install`.
- Search in the whole file, page by page, and choosing and copying letters by mouse, finger and keyboard.
