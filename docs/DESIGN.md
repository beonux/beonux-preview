<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Design of beonux-preview

Beonux Preview shows one file in one window: a picture or a PDF. It opens a file from Files, from another app or from its own button.

This page says what will be built. The steps at the end say what exists.

## What must hold

1. The window never reads the file. A separate process does, and it can reach nothing but that file.
2. A damaged file can stop that process, never the window.
3. Memory follows the window and not the file: a page of five metres at 800 % needs no more than a letter does.
4. Everything works by mouse, by touch and by keyboard. Each control is at least 44 by 44 pixels.
5. The app sends nothing to the internet. A place in a photo is shown as text, never on a map.
6. The file is never changed.

## How it is built

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    FILE["<b>The file</b><br/>opened once, only to read"]:::storage
    WINDOW["<b>Window</b><br/>GTK 4, pages, controls"]:::ingress
    READER["<b>Reader</b><br/>poppler, GTK or libheif, locked in"]:::security
    FILE --> WINDOW
    WINDOW -->|"open file, which parts at which size"| READER
    READER -->|"how many pages, their sizes, finished parts"| WINDOW
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. How a page reaches the screen - the window opens the file and hands it
over already open, the reader draws the parts that are asked for, and the window
shows them.

**Legend:** blue runs as the person, green is locked in, grey is what is on the
disk. A solid line shows who hands what to whom.

**Terms & units:** GTK 4: the parts that draw a window. poppler: the library that
draws PDF pages. PDF: a file of finished pages.

### The data

A file is its open file, its name, its kind (picture or PDF) and a list of page sizes in hundredths of a point. A picture is a PDF of one page to everything but the reader. What a person looks at is a place (the page, and how far down in it), the dots for an inch, and the quarter turns. All that the window asks for follows from these three. `core/src/view.rs` holds this arithmetic in whole numbers, and `core/src/sight.rs` holds what a person looks at: the window tells it of each scroll, press and pinch, and asks which parts to draw. The place under a finger stays there when the size changes.

### The reader

The window starts one reader for each file. It uses the [lock and the hand-over](https://github.com/beonux/beonux-common) that Video and Music use too:

| It may | It may not |
| :--- | :--- |
| Read the open file | Open any file of the person, or write one |
| Read the fonts and the libraries of the system | Start a program |
| Talk to its window through its own sockets | Use the network, the graphics chip or the desktop |

A part of a page is a picture in the shared memory, with the number of its page in the place of the time. A scroll or another size begins a new turn, so parts that are not wanted any more are neither drawn nor shown. A page that cannot be read is white paper, so every wish gets an answer.

The reader hands over the letters of a page with the place of each. Search, marking and copying are arithmetic on them (`core/src/text.rs`), outside of the locked process, so the reader never learns what a person looks for. A page brings at most 500,000 letters.

A picture is unpacked once, as a whole, with four bytes for each point. `core/src/photo.rs` reads its head first: more than 100 million points are refused before anything makes room for them, and the number of the camera says which way is up.

A password goes to the reader through a pipe, never as a word on the command line, where other programs could read it. A file that is locked ends its reader, and the window starts a new one with the password.

A PDF can hold programs, links, forms and other files. The reader draws the page and nothing else. It hands over the links of a page together with its letters. The window shows a link to a website or a mail address with its whole address and with the name of the computer that it leads to, and opens it only after a yes. Links to files and programs are left out by the reader and refused by the window again.

For a printer the reader writes a new PDF, page by page. Whatever is hidden in the file stays behind. The window keeps it in a file that only the person can read, gives it to the print window of the desktop and deletes it.

### The window

The page fills the window. One bar has back and forward, the page, smaller and larger, turn, search and information. A choice of letters stays on one page, and a finger chooses only after a rest, as one that moves at once scrolls. Two steps of the size are the golden ratio, and no step jumps over 100 %.

Information shows what the file says about itself: name, kind, size, day, camera and place of a photo, title and author of a PDF. The panel also has the buttons to print and to open the file with another app. The desktop has no window for sharing that apps can ask for, so that one is the way to pass a file on.

A window that closes while the desktop still opens a print or file window for it only hides, and ends when the desktop has answered. GTK 4.24 crashed when it went at once.

## What it does not do in 0.0.1

- Change, sign or mark a file, or fill in a form.
- Show a film or a page of the web.
- Show a list of all pictures.

## Limits

Each limit becomes a check. Memory is still an aim. Measured on 29 December 2026 in a virtual machine without a graphics card, with a PDF of 40 pages: 118 MB for the window and 22 MB for the reader, 20 MB too much. An empty window of GTK takes nearly as much, so the image on a real computer decides what the limit can be.

| What | Limit |
| :--- | :--- |
| Window and reader with one PDF of 100 pages | 120 MB |
| From the press to the first page | 500 ms |
| From a scroll to the finished page | 100 ms |
| Laying out 10,000 pages | 2 ms |

## Dependencies

Approved by name on 29 December 2026 (D139 in beonux-core): the crates `gtk4` and `poppler-rs`, and in the image `poppler-glib`. Shared parts come from [beonux-common](https://github.com/beonux/beonux-common).

GTK reads PNG, JPEG and TIFF by itself, inside of the locked process. For any other kind it starts a program, which the lock forbids, so the first bytes of a file decide before GTK sees it. HEIC and AVIF go to libheif instead, which the image has already for other programs; the owner approved it for Preview on 29 December 2026. The locked process loads it when such a file is opened, so that no other file pays for it. The colours of a photo are taken as those of a normal screen (sRGB): the wider colours of newer phones look a little paler. The tests read AVIF, whose decoder the test computers have. HEIC itself is tried on the image, which has the decoder for it. A kind of picture that needs a new package waits for the owner.

## Test files

All files for the tests are made for this repository and are under `CC0-1.0`: a PDF with pages of three sizes, one with a turned page, one with a password, one with 1,000 pages, one for each kind of picture, and a photo with a camera and a place. Damaged files are made by the tests, by cutting a good one and by changing bytes.

## Steps

Each step ends with tests of every line, benchmarks and the proofs that belong to it. The next one starts when it is green.

1. Where pages lie and what is seen. Done.
2. The words between window and reader, over the hand-over of beonux-common. Done.
3. The reader for PDF, with passwords and letters, and for pictures. Done.
4. The window with its bar, in light and dark, in English and French. Done.
5. Search, copying text, information, links, printing and opening with another app. Done.
6. The image: open each test file from Files. Papers leaves when every PDF of the test set is shown.
