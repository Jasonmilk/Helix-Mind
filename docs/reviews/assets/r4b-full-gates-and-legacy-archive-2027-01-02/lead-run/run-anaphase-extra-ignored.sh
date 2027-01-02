#!/usr/bin/env bash
set -uo pipefail
ROOT="/Users/jason/Developer/Jasonmilk/anaphase-helix"
OUT="/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r4b-full-gates-and-legacy-archive-2027-01-02/db-evidence"
export PATH="/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
export TMPDIR="/tmp/r4b-lead-anaphase-extra-2027-01-02"
export CARGO_TERM_COLOR=never
mkdir -p "$TMPDIR" "$OUT/logs"
run(){
  n="$1"; shift
  s=$(date '+%Y-%m-%d %H:%M:%S %z')
  (cd "$ROOT" && "$@") > "$OUT/logs/$n.log" 2>&1
  rc=$?
  e=$(date '+%Y-%m-%d %H:%M:%S %z')
  printf '%s rc=%s started=%s finished=%s\n' "$n" "$rc" "$s" "$e" | tee -a "$OUT/results-anaphase-extra.txt"
  return $rc
}
: > "$OUT/results-anaphase-extra.txt"
printf 'command=cargo test --test foundation_main_path -- --ignored --test-threads=1\n' >> "$OUT/results-anaphase-extra.txt"
run anaphase_foundation_main_path_ignored cargo test --test foundation_main_path -- --ignored --test-threads=1 || exit $?
printf 'command=cargo test --test tentacle_caller_key_e2e -- --ignored --test-threads=1\n' >> "$OUT/results-anaphase-extra.txt"
run anaphase_tentacle_caller_key_ignored cargo test --test tentacle_caller_key_e2e -- --ignored --test-threads=1 || exit $?
exit 0
