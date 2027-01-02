<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Development (beonux-preview)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make check` | Format, lint and tests of everything but the window | Linux, `libpoppler-glib-dev`, `libgtk-4-dev`, `libheif1` with its AVIF decoder |
| `make window` | Uses the app as a person would, on a screen that nobody sees | the same, GTK 4.16 or later, xvfb |
| `make bench` | Fails when a limit of time is passed | Rust |
| `make coverage` | Names each line that no test reaches, and in `core` each region | the llvm-tools of Rust |
| `make fuzz` | Sends random bytes to the head of a picture, its tags, and what window and reader say | cargo-fuzz, nightly Rust |
| `make lean` | Checks the proofs about where pages lie | the Lean toolchain in `proofs/lean-toolchain` |
| `make anneal` | Checks that the compiled Rust for coordinate and page-limit bounds matches its Lean specs | `cargo-anneal` |
| `make install DESTDIR=...` | Builds the app and puts it into a system tree | as `make window` |

`core` needs Rust 1.85 or later, the window and the reader 1.92. On a Mac, `cargo test -p beonux-preview-core` runs the tests that need no Linux.

## Why 100 percent

The reader opens files that strangers made. So `make coverage` wants every line, and in `core` every region too, and not a number below that. With 95 percent, each change would need somebody to decide which lines may stay out. Those are often the lines for a broken file or a full disk.

A line that no test can reach is written in another way or taken out. The number says only that each line ran. Whether the answer was right is for the tests themselves, the fuzzer and the proofs.

[Architecture](docs/ARCHITECTURE.md) says how the parts fit together, the [threat model](docs/THREAT_MODEL.md) what they protect against, [the design](docs/DESIGN.md) why the app is as it is, and [AGENTS.md](AGENTS.md) has the rules of the repository.
