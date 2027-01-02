#!/usr/bin/env bash
set -uo pipefail
ROOT="/Users/jason/Developer/Jasonmilk/anaphase-helix"
OUT="/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r4b-full-gates-and-legacy-archive-2027-01-02/db-evidence"
export PATH="/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
export TMPDIR="/tmp/r4b-lead-anaphase-tentacle-live-2027-01-02"
export CARGO_TERM_COLOR=never
mkdir -p "$TMPDIR" "$OUT/logs"
s=$(date '+%Y-%m-%d %H:%M:%S %z')
(cd "$ROOT" && cargo test --test tentacle_live -- --ignored --test-threads=1) > "$OUT/logs/anaphase_tentacle_live_local_ignored.log" 2>&1
rc=$?
e=$(date '+%Y-%m-%d %H:%M:%S %z')
{
  echo 'command=cargo test --test tentacle_live -- --ignored --test-threads=1'
  echo "env=TMPDIR=$TMPDIR; local hermetic fixtures; mock LLM; real tentacle binary + node"
  echo "anaphase_tentacle_live_local_ignored rc=$rc started=$s finished=$e"
} | tee -a "$OUT/results-anaphase-tentacle-live.txt"
exit "$rc"
