// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether a page index lies within both the file's page count and the hard page limit.
//!
//! Kept free of crates outside core Rust so Anneal can check the compiled MIR directly
//! against its specification in Lean.

/// True exactly when `page` is strictly below both `count` and `limit`.
///
/// Uses bitwise `&` rather than short-circuit `&&` so the compiled MIR is branchless and
/// Anneal's symbolic evaluator reduces it in one pass.
#[must_use]
pub const fn fits_page(page: usize, count: usize, limit: usize) -> bool {
    (page < count) & (page < limit)
}

#[cfg(test)]
mod tests {
    use super::fits_page;

    #[test]
    fn fits_page_requires_strict_bound_against_count_and_limit() {
        assert!(fits_page(0, 1, 100_000));
        assert!(fits_page(99_999, 100_000, 100_000));
        assert!(!fits_page(0, 0, 100_000));
        assert!(!fits_page(10, 10, 100_000));
        assert!(!fits_page(100_000, 200_000, 100_000));
        assert!(!fits_page(usize::MAX, usize::MAX, usize::MAX));
    }
}
