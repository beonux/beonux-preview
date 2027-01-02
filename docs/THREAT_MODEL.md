<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Threat model (beonux-preview)

## What is protected

A person opens a PDF or a picture that somebody sent. It may be made to take over the program that reads it, to fill the memory, or to lead the person to a false address.

The border runs between the reader and the window. [Figure 1 of the architecture](ARCHITECTURE.md) shows it. **After it has read the first byte, the reader counts as hostile.**

## Threats

| # | Threat | What stops it | Shown by |
| :--- | :--- | :--- | :--- |
| T1 | The file takes over the reader, and reads the person's files or uses the network | The reader locks itself in before it reads | [serve.rs](../reader/src/serve.rs); the lock has [its own tests](https://github.com/beonux/beonux-common/blob/main/core/tests/lock.rs) |
| T2 | The file takes over the window | The window never reads the file ([book.rs](../app/src/book.rs)) and has no reader of PDF among its packages ([Cargo.toml](../app/Cargo.toml)) | the files named |
| T3 | A hostile reader sends wrong sizes, pages, letters or links | Whatever comes gives a value that can be, or nothing | [hostile.rs](../app/tests/linux/hostile.rs), the fuzz target [said.rs](../fuzz/fuzz_targets/said.rs) |
| T4 | A hostile reader says nothing, or ends | The window says that the file is damaged, or lets the person open another one | `hostile_reader` in [window.rs](../app/tests/window.rs) |
| T5 | A file with endless pages or a huge picture fills the memory | At most 100,000 pages ([ask.rs](../core/src/ask.rs)); a picture of more than 100 million points is refused ([photo.rs](../core/src/photo.rs)) | `large` in [reader.rs](../reader/tests/reader.rs) |
| T6 | A damaged file makes the reader hang | Each file that was cut or changed gets an answer or an end | `never_hangs` in [damaged.rs](../reader/tests/linux/damaged.rs) |
| T7 | A link shows one address and opens another | The person sees whose address it is and must say yes. Signs of other alphabets, `\` and a mail to more than one person make it no link | [link.rs](../core/src/link.rs), [card.rs](../app/src/card.rs) |
| T8 | A link starts a program or opens a file | Only `https`, `http` and `mailto` open | [link.rs](../core/src/link.rs) |
| T9 | Another program learns the password | It goes through a pipe, not as a word of the command | [book.rs](../app/src/book.rs) |
| T10 | A package from outside brings something bad | Versions and commits are pinned, and `cargo deny` checks them | [Cargo.lock](../Cargo.lock), [deny.toml](../deny.toml) |
| T11 | A hostile reader says things again and again, or writes paper without an end, and fills the memory or the disk | A page has one list of links, and the last one counts. The file for the printer gets at most half of the free room | `said_twice` and `long_paper` in [whole.rs](../app/tests/linux/whole.rs) |

## What is not stopped

- **The processor.** A reader that was taken over can use it until the window is closed.
- **Faults in poppler, cairo and libheif.** They are C and C++ code. The lock is there because they may have some.
- **Linux itself.** A fault in the kernel is a way out of the lock.
- **The file for the printer.** The locked reader writes it, and the printing system reads it, outside of the lock. A person who does not trust a document should not print it.
- **A crash while printing.** The file for the printer is then left in the folder for temporary files, readable by this person only ([paper.rs](../app/src/paper.rs)).
- **What a page says.** A document can lie, and so can the name of a real address.
- **An older Linux.** Without Landlock 3, which came with Linux 6.2, no file opens.
- **The window is tested, not proved.** The proofs cover where pages lie.

## Reports

A way past the lock, or a file that makes the window fail, is a vulnerability. [SECURITY.md](../SECURITY.md) says how to report it in private.
