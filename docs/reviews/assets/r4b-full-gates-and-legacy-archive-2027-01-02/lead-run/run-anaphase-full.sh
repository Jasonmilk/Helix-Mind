#!/usr/bin/env bash
set -uo pipefail
ROOT="/Users/jason/Developer/Jasonmilk/anaphase-helix"
OUT="/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r4b-full-gates-and-legacy-archive-2027-01-02/db-evidence"
export PATH="/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
export TMPDIR="/tmp/r4b-lead-anaphase-2027-01-02"
export CARGO_TERM_COLOR=never
mkdir -p "$TMPDIR" "$OUT/logs"
run(){
  n="$1"; shift
  s=$(date '+%Y-%m-%d %H:%M:%S %z')
  (cd "$ROOT" && "$@") > "$OUT/logs/$n.log" 2>&1
  rc=$?
  e=$(date '+%Y-%m-%d %H:%M:%S %z')
  printf '%s rc=%s started=%s finished=%s\n' "$n" "$rc" "$s" "$e" | tee -a "$OUT/results-anaphase.txt"
  return $rc
}
: > "$OUT/results-anaphase.txt"
printf 'command=cargo test --all-targets --no-fail-fast\n' >> "$OUT/results-anaphase.txt"
run anaphase_all_targets cargo test --all-targets --no-fail-fast
rc=$?
if [ "$rc" -ne 0 ]; then
  echo "STOP: anaphase_all_targets failed rc=$rc; guards and ignored E2E not run" | tee -a "$OUT/results-anaphase.txt"
  exit "$rc"
fi
printf 'command=python3 ci/check_guards.py\n' >> "$OUT/results-anaphase.txt"
run anaphase_guards python3 ci/check_guards.py
rc=$?
if [ "$rc" -ne 0 ]; then
  echo "STOP: anaphase_guards failed rc=$rc; ignored E2E not run" | tee -a "$OUT/results-anaphase.txt"
  exit "$rc"
fi
printf 'command=cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1\n' >> "$OUT/results-anaphase.txt"
run anaphase_up_ignored cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1
rc=$?
printf 'finished_stage1 rc=%s at %s\n' "$rc" "$(date '+%Y-%m-%d %H:%M:%S %z')" | tee -a "$OUT/results-anaphase.txt"
exit "$rc"
