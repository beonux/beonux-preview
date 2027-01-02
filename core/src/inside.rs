// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether a coordinate lies within a closed span `[low, high]`.
//!
//! Kept free of crates outside core Rust so Anneal can check the compiled MIR directly
//! against its specification in Lean.

/// True exactly when `at` lies within `[low, high]`, both ends included.
///
/// Uses bitwise `&` rather than short-circuit `&&` so the compiled MIR is branchless and
/// Anneal's symbolic evaluator reduces it in one pass.
#[must_use]
pub const fn between(at: u64, low: u64, high: u64) -> bool {
    (low <= at) & (at <= high)
}

#[cfg(test)]
mod tests {
    use super::between;

    #[test]
    fn between_accepts_inside_and_both_edges() {
        assert!(between(0, 0, 0));
        assert!(between(10, 10, 20));
        assert!(between(15, 10, 20));
        assert!(between(20, 10, 20));
        assert!(between(u64::MAX, u64::MAX, u64::MAX));
    }

    #[test]
    fn between_rejects_outside_and_inverted_bounds() {
        assert!(!between(9, 10, 20));
        assert!(!between(21, 10, 20));
        assert!(!between(15, 20, 10));
        assert!(!between(0, 1, u64::MAX));
    }
}
