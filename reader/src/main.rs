// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads a PDF file or a picture, locked in, and draws the parts that the window asks for.
//!
//! The window starts one for each file: `beonux-preview-reader COUNT SIZE`, with the open
//! file and the three ends of a hand-over. It ends when the window does.

#![deny(unsafe_code)] // Three files call Poppler and libheif, which are written in C. Each says so at its top.
#![warn(missing_docs)]

#[cfg(target_os = "linux")]
mod facts;
#[cfg(target_os = "linux")]
mod heif;
#[cfg(target_os = "linux")]
mod links;
#[cfg(target_os = "linux")]
mod page;
#[cfg(target_os = "linux")]
mod picture;
#[cfg(target_os = "linux")]
mod places;
#[cfg(target_os = "linux")]
mod print;
#[cfg(target_os = "linux")]
mod serve;

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    match serve::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("beonux-preview-reader: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("beonux-preview-reader needs Linux.");
}
