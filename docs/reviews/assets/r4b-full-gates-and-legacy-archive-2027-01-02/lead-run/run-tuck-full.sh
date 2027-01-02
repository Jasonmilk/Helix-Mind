#!/usr/bin/env bash
set -uo pipefail
ROOT="/Users/jason/Developer/Jasonmilk"
OUT="/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r4b-full-gates-and-legacy-archive-2027-01-02/db-evidence"
export PATH="/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
export TMPDIR="/tmp/r4b-lead-tuck-2027-01-02"
mkdir -p "$TMPDIR" "$OUT/logs"
: > "$OUT/results-tuck.txt"
run(){ n="$1"; shift; (cd "$ROOT/Tuck" && "$@") > "$OUT/logs/$n.log" 2>&1; rc=$?; printf '%s rc=%s\n' "$n" "$rc" | tee -a "$OUT/results-tuck.txt"; }
printf 'started=%s\n' "$(date '+%Y-%m-%d %H:%M:%S %z')" | tee -a "$OUT/results-tuck.txt"
run tuck_build cargo build -p tuck --bin tuck --features gateway,access,audit_chain
run tuck_full cargo test --workspace --all-features --no-fail-fast
printf 'finished=%s\n' "$(date '+%Y-%m-%d %H:%M:%S %z')" | tee -a "$OUT/results-tuck.txt"
