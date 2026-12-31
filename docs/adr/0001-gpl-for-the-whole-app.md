<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0001: GPL for the whole app

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** Sebastien Rousseau

## Context

Preview reads PDF files with Poppler, which is under the GPL. A program that uses it can be given on only under the GPL.

Most libraries of Beonux are under MIT or Apache 2.0. What Preview shares with other apps comes from [beonux-common](https://github.com/beonux/beonux-common).

## Decision

Preview is under `GPL-3.0-or-later` as a whole, also the parts that do not touch Poppler. The shared parts stay in beonux-common under their own licence.

## What follows

- Nobody has to find out which file has which licence.
- Code goes from beonux-common to Preview, and not back.
- Another reader for PDF could change the licence later, if every contributor agrees.
