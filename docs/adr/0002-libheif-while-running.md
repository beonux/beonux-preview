<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0002: libheif is loaded only when it is needed

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** Sebastien Rousseau

## Context

Phones write photos as HEIC. GTK opens them by starting another program, which the lock around our reader forbids. libheif reads them inside of our process.

A program that is linked to libheif loads it for every file, and does not start where it is missing.

## Decision

The reader asks Linux for `libheif.so.1` when a file begins like a HEIC or AVIF picture, and only then. The calls stand in one file, `reader/src/heif.rs`, one of the three that may hold unsafe code.

## What follows

- A PDF or a JPEG does not pay for it, and a fault in libheif cannot be reached through them.
- Without the library only those photos stay closed.
- A package has to name libheif itself: no tool finds it in the program.
