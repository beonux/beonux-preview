# Instructions for beonux-preview

Pictures and PDF files in one window. Follow `sebastienrousseau/standards` and the rules of beonux-core.

- Work on `feat/v0.0.1`, never on `main`. Run `make check`, `make window` when `app/` or the words between window and reader change, and `make lean` when the arithmetic of `core/src/view.rs` changes.
- A release is called `beonux-preview 0.0.1 (Prodigy)`. The name of the series is the one in the `AGENTS.md` of beonux-core. Tags and branches have the number only.
- The window never reads a file of the person. Only the locked process does.
- `core` has no package and no window. `gtk4` and `poppler-rs` are approved by name (D139 in beonux-core), nothing else is.
- What pictures, pages and films have in common goes into beonux-common.
