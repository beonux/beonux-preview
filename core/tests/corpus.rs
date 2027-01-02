// SPDX-License-Identifier: GPL-3.0-or-later
//! Every input that the fuzzer kept, and every one that once found a fault, without a fuzzer.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

#[path = "../../fuzz/checks/numbers.rs"]
mod numbers;
#[path = "../../fuzz/checks/photo.rs"]
mod photo;
#[path = "../../fuzz/checks/said.rs"]
mod said;

fn replay(name: &str, check: fn(&[u8])) {
    let folder = format!("{}/../fuzz/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for file in std::fs::read_dir(&folder).expect(&folder) {
        check(&std::fs::read(file.unwrap().path()).unwrap());
        count += 1;
    }
    assert!(count > 9, "{folder} holds only {count} inputs");
}

#[test]
fn numbers_from_the_other_side_are_refused_or_can_be() {
    replay("numbers", numbers::check);
}

#[test]
fn a_damaged_picture_gives_a_size_or_nothing() {
    replay("photo", photo::check);
}

#[test]
fn what_a_file_says_is_refused_or_safe_to_show() {
    replay("said", said::check);
}
