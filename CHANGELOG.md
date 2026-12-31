# Changelog

## [0.0.1] - Unreleased

- `make window` uses none of the apps of the computer. An address in a test could open in a real browser.
- A [user manual](docs/USER-MANUAL.md), a manual page, the [decisions](docs/adr/README.md), and recipes for Arch, Debian and Ubuntu.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- `make uninstall`, and a [page](docs/packaging.md) for those who package the app for a distribution.
- Buttons, fields, choices and switches are the ones that all apps of Beonux share, as `docs/CONTROLS.md` of beonux-common says.
- ClusterFuzzLite sends random bytes to the head of a picture, its tags, and what window and reader say, for every pull request and each night. `make check` replays the inputs that were kept.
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
