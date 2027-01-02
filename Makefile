.PHONY: licences check window test bench fuzz coverage lean anneal app install uninstall complexity dependencies quick verify-install

DESTDIR ?=
PREFIX ?= /usr

app:
	@cargo build --release --locked -p beonux-preview -p beonux-preview-reader

# The window looks for the reader in libexec.
install: app
	@install -Dm0755 target/release/beonux-preview "$(DESTDIR)$(PREFIX)/bin/beonux-preview"
	@install -Dm0755 target/release/beonux-preview-reader "$(DESTDIR)$(PREFIX)/libexec/beonux-preview-reader"
	@install -Dm0644 share/org.beonux.Preview.desktop "$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Preview.desktop"
	@install -Dm0644 man/beonux-preview.1 "$(DESTDIR)$(PREFIX)/share/man/man1/beonux-preview.1"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/man/fr/man1" man/fr/beonux-preview.1
	@install -Dm0644 docs/USER-MANUAL.md "$(DESTDIR)$(PREFIX)/share/doc/beonux-preview/USER-MANUAL.md"
	@install -Dm0644 docs/USER-MANUAL.fr.md "$(DESTDIR)$(PREFIX)/share/doc/beonux-preview/USER-MANUAL.fr.md"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/licenses/beonux-preview" LICENSES/GPL-3.0-or-later.txt
	@install -Dm0644 completions/beonux-preview.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-preview"
	@install -Dm0644 completions/beonux-preview.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-preview.fish"
	@install -Dm0644 completions/_beonux-preview "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-preview"

uninstall:
	@rm -f "$(DESTDIR)$(PREFIX)/bin/beonux-preview" \
		"$(DESTDIR)$(PREFIX)/libexec/beonux-preview-reader" \
		"$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Preview.desktop" \
		"$(DESTDIR)$(PREFIX)/share/man/man1/beonux-preview.1" \
		"$(DESTDIR)$(PREFIX)/share/man/fr/man1/beonux-preview.1" \
		"$(DESTDIR)$(PREFIX)/share/doc/beonux-preview/USER-MANUAL.md" \
		"$(DESTDIR)$(PREFIX)/share/doc/beonux-preview/USER-MANUAL.fr.md" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-preview" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-preview.fish" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-preview"
	@rm -f "$(DESTDIR)$(PREFIX)/share/licenses/beonux-preview/GPL-3.0-or-later.txt"
	@# A folder goes only when it is empty: what somebody else put there stays.
	@rmdir "$(DESTDIR)$(PREFIX)/share/licenses/beonux-preview" 2>/dev/null || true
	@rmdir "$(DESTDIR)$(PREFIX)/share/doc/beonux-preview" 2>/dev/null || true

# What is installed, the manual page against the help of the program, and that nothing is left behind.
verify-install:
	@rm -rf target/stage
	@$(MAKE) --no-print-directory install DESTDIR="$(CURDIR)/target/stage" PREFIX=/usr
	@python3 -I scripts/check_install.py target/stage
	@python3 -I scripts/check_manual.py man/beonux-preview.1 target/stage/usr/bin/beonux-preview --help-all
	@python3 -I scripts/check_manual.py man/fr/beonux-preview.1 target/stage/usr/bin/beonux-preview --help-all
	@python3 -I scripts/check_completions.py target/stage/usr/bin/beonux-preview
	@touch target/stage/usr/share/licenses/beonux-preview/of-somebody-else
	@$(MAKE) --no-print-directory uninstall DESTDIR="$(CURDIR)/target/stage" PREFIX=/usr
	@rm target/stage/usr/share/licenses/beonux-preview/of-somebody-else # it stayed, or this fails
	@$(MAKE) --no-print-directory uninstall DESTDIR="$(CURDIR)/target/stage" PREFIX=/usr
	@python3 -I scripts/check_install.py target/stage --gone
	@test ! -e target/stage/usr/share/licenses/beonux-preview

# What takes a second, before each commit.
quick:
	@cargo fmt --all --check
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_form.py
	@python3 -B -m unittest discover -q -s tests
	@python3 -I scripts/check_versions.py
	@python3 -I scripts/dependency_check.py

# The only code that Rust does not watch over: calls to Poppler and libheif, which are written in C.
CALLS_INTO_C = reader/src/heif.rs reader/src/links.rs reader/src/places.rs

# The reader needs Linux, libpoppler-glib-dev and libgtk-4-dev. Elsewhere `cargo test` checks the rest.
check: dependencies
	@test "$$(echo $$(grep -rl 'allow(unsafe_code)' app core reader fuzz/checks fuzz/fuzz_targets | sort))" = "$(CALLS_INTO_C)" \
		|| { echo "Only these files may call into C: $(CALLS_INTO_C)"; exit 1; }
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_versions.py
	@cargo fmt --all --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check
	@cargo clippy --locked --workspace --all-targets -- -D warnings
	@cargo clippy --manifest-path fuzz/Cargo.toml --locked -- -D warnings
	@cargo test --locked --workspace --exclude beonux-preview

# The window. Needs GTK 4.16 or later and xvfb, for a screen that nobody sees.
window:
	@cargo build --locked -p beonux-preview-reader
	@GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none LC_ALL=C.UTF-8 \
		xvfb-run -a bash scripts/coverage.sh -p beonux-preview

test: check

# Each benchmark has a limit and fails above it.
bench:
	@cargo bench --locked --workspace

# Random bytes for the head of a picture and for what window and reader say. Needs cargo-fuzz and nightly Rust.
# `make check` replays what was found.
fuzz:
	@for target in numbers photo said; do \
		cargo +nightly fuzz run -a $$target -- -max_total_time=20 -max_len=4000 || exit 1; \
	done

# Needs the llvm-tools of Rust (rustup component add llvm-tools), or LLVM_BIN.
coverage:
	@bash scripts/coverage.sh
	@python3 scripts/coverage_rust.py beonux-preview-core

# What is proved about the rules, checked by Lean. No gap and no assumption of our own.
lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

# What is proved about the compiled Rust, checked by Anneal.
anneal:
	@cargo anneal verify --request proofs/anneal/inside.json
	@cargo anneal verify --request proofs/anneal/limit.json

# It needs rust-code-analysis-cli 0.0.25.
complexity:
	@python3 -I scripts/complexity_check.py

# Each package from elsewhere has a reason in docs/DEPENDENCIES.md, and the lock files name no more than before.
dependencies:
	@python3 -I scripts/dependency_check.py

# Every file names its licence. It needs reuse 6.3.0.
licences:
	@reuse lint --quiet
