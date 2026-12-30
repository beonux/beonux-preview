// SPDX-License-Identifier: GPL-3.0-or-later
//! Numbers and bytes from the other side are refused, or mean exactly one thing that can be.

use beonux_preview_core::ask::{Look, PAGES, read_head, read_part, read_sizes, write_head, write_part};
use beonux_preview_core::text::Text;

/// The check itself. It panics when something is wrong.
pub fn check(bytes: &[u8]) {
    if let Some((one, rest)) = bytes.split_first_chunk() {
        let one = u64::from_le_bytes(*one);
        if let Some(look) = Look::from_number(one) {
            assert_eq!(look.number(), one);
        }
        if let Some(two) = rest.first_chunk() {
            let numbers = [one, u64::from_le_bytes(*two)];
            if let Some(part) = read_part(numbers) {
                assert_eq!(write_part(part), Some(numbers));
            }
        }
    }
    if let Some((page, more, letters)) = read_head(bytes) {
        assert!(page < PAGES);
        assert_eq!([&write_head(page, more), letters].concat(), bytes);
    }
    let mut sizes = Vec::new();
    if read_sizes(bytes, 3, &mut sizes) {
        assert!(sizes.len() <= 3);
    }
    let mut text = Text::default();
    if text.read(bytes) {
        let all = text.count();
        assert!(text.copy(0..all + 1).chars().count() <= 2 * all + 1);
        text.find("a").into_iter().for_each(|found| assert!(found.end <= all));
    }
}
