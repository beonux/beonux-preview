.PHONY: check test bench coverage lean

# The reader needs Linux and libpoppler-glib-dev. Elsewhere `cargo test` checks the rest.
check:
	@python3 scripts/check_names.py
	@cargo fmt --all --check
	@cargo clippy --locked --workspace --all-targets -- -D warnings
	@cargo test --locked --workspace

test: check

# Each benchmark has a limit and fails above it.
bench:
	@cargo bench --locked --workspace

# Needs the llvm-tools of Rust (rustup component add llvm-tools), or LLVM_BIN.
coverage:
	@bash scripts/coverage.sh

# What is proved about the rules, checked by Lean. No gap and no assumption of our own.
lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'
