#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Which lines no test reaches. Linux only.
#
# A locked process cannot write its report when it ends. Its counters are therefore kept in
# a mapped file from the start (%c), which the lock leaves alone.
set -euo pipefail
cd "$(dirname "$0")/.."
tools=${LLVM_BIN:-$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin}
target=${CARGO_TARGET_DIR:-$PWD/target}/coverage
reports=$(mktemp -d)
trap 'rm -r "$reports"' EXIT
export CARGO_TARGET_DIR=$target LLVM_PROFILE_FILE="$reports/%p-%m%c.profraw"
export RUSTFLAGS="-Cinstrument-coverage -Cllvm-args=-runtime-counter-relocation"
[ $# -gt 0 ] || set -- --workspace --exclude beonux-preview
# The reader is a program of its own, which the tests start.
cargo build --locked -p beonux-preview-reader >"$reports/build.log" 2>&1 || { cat "$reports/build.log"; exit 1; }
cargo test --locked --lib --tests "$@" >"$reports/tests.log" 2>&1 || { cat "$reports/tests.log"; exit 1; }
programs=()
while read -r program; do programs+=(--object "$program"); done \
  < <(sed -n 's/^ *Running .*(\(.*\))$/\1/p' "$reports/tests.log")
# The try of the window answers for the lines of the window only.
if [[ "$*" == *--exclude* ]]; then
  programs+=(--object "$target/debug/beonux-preview-reader")
  others='/app/'
else
  programs+=(--object "$target/debug/beonux-preview")
  others='/core/|/reader/'
fi
"$tools/llvm-profdata" merge --sparse "$reports"/*.profraw -o "$reports/all.profdata"
common=("${programs[@]:1}" --instr-profile "$reports/all.profdata" --ignore-filename-regex "$others|/tests/|/rustc|/\.cargo/")
"$tools/llvm-cov" report "${common[@]}"
"$tools/llvm-cov" show "${common[@]}" --show-line-counts-or-regions=false |
  awk '/^\/.*:$/ { file = $0 } /^ *[0-9]+\| *0\|/ { print file, $0; missed = 1 } END { exit missed }'
