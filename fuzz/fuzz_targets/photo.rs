// SPDX-License-Identifier: GPL-3.0-or-later
//! Random bytes for the check of the same name in `checks`.
#![no_main]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "../checks/photo.rs"]
mod photo;

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| photo::check(bytes));
