#!/usr/bin/env bash
set -uo pipefail

ROOT="/Users/jason/Developer/Jasonmilk"
OUT="$ROOT/临时资料存放/r4a-lead-verify-2027-01-02"
LOG="$OUT/logs"
mkdir -p "$LOG"
export PATH="/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
: > "$OUT/results.txt"

run() {
  local name="$1" dir="$2"
  shift 2
  ( cd "$ROOT/$dir" && "$@" ) > "$LOG/$name.log" 2>&1
  local rc=$?
  printf '%-36s rc=%s\n' "$name" "$rc" | tee -a "$OUT/results.txt"
}

printf 'started=%s\n' "$(date '+%Y-%m-%d %H:%M:%S %z')" | tee -a "$OUT/results.txt"
TMPDIR_TEST="/tmp/r4a-lead-verify-2027-01-02"; mkdir -p "$TMPDIR_TEST"; export TMPDIR="$TMPDIR_TEST"

run anaphase_lib anaphase-helix cargo test --lib
run anaphase_cap_http_auth anaphase-helix cargo test --test cap_http_auth
run anaphase_foundation_main_path anaphase-helix cargo test --test foundation_main_path
run anaphase_r3_route_binding anaphase-helix cargo test --test r3_route_binding
run anaphase_up_fail_closed anaphase-helix cargo test --test up_fail_closed
run anaphase_r4a_preflight_real_process anaphase-helix env R4A_EVIDENCE_DIR="$OUT/r4a-evidence" cargo test --test r4a_preflight_real_process -- --nocapture
run anaphase_up_tool_catalog_nonignored anaphase-helix cargo test --test up_tool_catalog_e2e
run anaphase_r3_flowmodus_tuck_e2e anaphase-helix env R3_EVIDENCE_DIR="$OUT/r3-e2e-evidence" cargo test --test r3_flowmodus_tuck_e2e
run tuck_strict_route_tier Tuck cargo test -p tuck-gateway --features policy,redact,access,audit --test strict_route_tier
run tuck_core_config Tuck cargo test -p tuck-core config::

for i in 1 2 3 4 5; do
  run "cellrix_p3_pty_pass${i}" Cellrix cargo test -p cellrix-transport --test p3_pty_contracts
  run "cellrix_pty_child_pass${i}" Cellrix cargo test -p cellrix-transport --test pty_child_resets_ignored_signals
  run "cellrix_cfg_marker_pass${i}" Cellrix cargo test -p cellrix-cli --test cfg_marker_reaches_the_real_screen
done

run static_line_budget anaphase-helix python3 ci/check_line_budget.py
run static_adr_refs anaphase-helix python3 ci/check_adr_refs.py
run static_rustfmt_new_file anaphase-helix rustfmt --edition 2021 --check tests/r4a_preflight_real_process.rs

printf 'finished=%s\n' "$(date '+%Y-%m-%d %H:%M:%S %z')" | tee -a "$OUT/results.txt"
