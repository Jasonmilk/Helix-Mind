#!/usr/bin/env bash
set -uo pipefail
ROOT="/Users/jason/Developer/Jasonmilk/Cellrix"
OUT="/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r4b-full-gates-and-legacy-archive-2027-01-02/db-evidence"
export PATH="/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
export TMPDIR="/tmp/r4b-lead-cellrix-2027-01-02"
export CARGO_TERM_COLOR=never
unset RUST_TEST_THREADS 2>/dev/null || true
mkdir -p "$TMPDIR" "$OUT/logs"
: > "$OUT/results-cellrix.txt"
printf 'command=cargo test --workspace --all-features --no-fail-fast\n' >> "$OUT/results-cellrix.txt"
printf 'env=TMPDIR=%s RUST_TEST_THREADS=unset (default parallelism) quiet=yes (no concurrent full gate)\n' "$TMPDIR" >> "$OUT/results-cellrix.txt"
s=$(date '+%Y-%m-%d %H:%M:%S %z')
(cd "$ROOT" && cargo test --workspace --all-features --no-fail-fast) > "$OUT/logs/cellrix_full.log" 2>&1
rc=$?
e=$(date '+%Y-%m-%d %H:%M:%S %z')
printf 'cellrix_full rc=%s started=%s finished=%s\n' "$rc" "$s" "$e" | tee -a "$OUT/results-cellrix.txt"
exit "$rc"
