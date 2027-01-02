<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Architecture (beonux-preview)

Preview is two programs. The window shows pages and never reads the file. The reader reads the file, and locks itself in before it does.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    FILE["<b>File</b><br/>A PDF or a picture"]:::ingress
    WIN["<b>Window</b><br/>app/, drawn with GTK"]:::control
    READER["<b>Reader</b><br/>reader/, locked in"]:::security
    CORE["<b>Rules</b><br/>core/, no unsafe code"]:::security
    ROOM["<b>Shared memory</b><br/>Three places"]:::storage
    FILE -->|"handed over open"| READER
    WIN -->|"asks for parts of pages"| READER
    READER -->|"pictures and letters"| ROOM
    ROOM -->|"checked first"| WIN
    CORE -->|"what can be asked and said"| WIN
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. What happens to a file. The window hands it to the reader without reading it, asks for the parts that a person sees, and checks everything that comes back.

**Legend:** blue is what comes from outside, amber is the app, green is a check or is locked in, grey is what is kept. An arrow shows what goes where.

**Terms & units:** GTK: the toolkit that draws the window. PDF: a file of pages. Part: the piece of a page that is on the screen. Turn: the time between two things that a person does, such as a scroll. Lean 4: a language in which a proof is checked by a program. MiB: 1,048,576 bytes.

## The crates

| Crate | What is in it | Uses |
| :--- | :--- | :--- |
| `core` | Where pages lie, what is seen of them, their letters, links and facts, and the numbers in which window and reader speak. No unsafe code ([lib.rs](../core/src/lib.rs)) | beonux-common |
| `reader` | Opens the file and draws ([serve.rs](../reader/src/serve.rs)) | poppler, cairo, GTK's pictures, libheif |
| `app` | The window ([window.rs](../app/src/window.rs)) and the process for each file ([book.rs](../app/src/book.rs)) | GTK, beonux-common |

The lock and the shared memory come from [beonux-common](https://github.com/beonux/beonux-common), at the commit that each `Cargo.toml` names.

## The data

- **Book** ([book.rs](../app/src/book.rs)): one open file: its reader process and the way to it. When the book is dropped, the process ends.
- **Shared memory**: three places, each large enough for a screen of 7,680 by 4,320 points. Linux gives memory only for what is written.
- **Order and answer** ([ask.rs](../core/src/ask.rs)): notes of one number, and pieces of bytes. A turn asks for at most 32 parts.
- **View** ([view.rs](../core/src/view.rs)): the sizes of all pages and where each one lies.
- **Link** ([link.rs](../core/src/link.rs)): a place on a page, and where it leads.

Nothing of a file is kept. To print, the window writes the pages into a file that only this person can read, and deletes it afterwards ([paper.rs](../app/src/paper.rs)).

## How a file is opened

1. The window opens the file and starts `beonux-preview-reader` with it. A password goes through a pipe, never into the list of running programs ([book.rs](../app/src/book.rs)).
2. The reader locks itself in. It may read the fonts and libraries of the system, and none of the person's folders ([serve.rs](../reader/src/serve.rs)).
3. It says how many pages there are and how large they are, and the window lays them out.
4. The window asks for the parts that are seen. An answer to an earlier turn is thrown away.
5. A PDF for a printer is written by the reader too, and comes back in pieces ([print.rs](../reader/src/print.rs)).

## What checks it

| Check | What it covers | Where |
| :--- | :--- | :--- |
| Tests of the reader | Real, turned, locked, cut, changed and large files, in the locked process | [reader/tests](../reader/tests) |
| Tests of the window | What a person does, also with a reader that turned hostile | [app/tests](../app/tests) |
| Lean | A part lies inside its page, and pages do not touch | [View.lean](../proofs/PreviewProofs/View.lean) |
| Anneal | Compiled MIR of coordinate bounds and page-index bounds matches its Lean specification | [proofs/anneal](../proofs/anneal) |
| Fuzzing | The head and tags of a picture, and what window and reader say; the kept inputs with every test, random ones for every pull request, and each night from the first release on | [fuzz](../fuzz) |
| cargo-deny | Licences and advisories of the packages | [deny.toml](../deny.toml) |

A Lean proof is about the rule as written in Lean. Tests show that the Rust code does the same.
