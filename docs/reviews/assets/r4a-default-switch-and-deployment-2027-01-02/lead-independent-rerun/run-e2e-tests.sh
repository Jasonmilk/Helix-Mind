#!/usr/bin/env bash
set -uo pipefail

ROOT="/Users/jason/Developer/Jasonmilk"
OUT="$ROOT/临时资料存放/r4a-lead-verify-2027-01-02"
LOG="$OUT/logs-e2e"
mkdir -p "$LOG"
export PATH="/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
export TMPDIR="/tmp/r4a-lead-e2e-2027-01-02"
mkdir -p "$TMPDIR"
: > "$OUT/results-e2e.txt"

run() {
  local name="$1" dir="$2"
  shift 2
  ( cd "$ROOT/$dir" && "$@" ) > "$LOG/$name.log" 2>&1
  local rc=$?
  printf '%-48s rc=%s\n' "$name" "$rc" | tee -a "$OUT/results-e2e.txt"
}

printf 'started=%s\n' "$(date '+%Y-%m-%d %H:%M:%S %z')" | tee -a "$OUT/results-e2e.txt"

run tuck_build_for_e2e Tuck cargo build -p tuck --features gateway,access,audit_chain
run up_default_success_e2e anaphase-helix cargo test --test up_tool_catalog_e2e up_real_stack_operator_caller_key_tool_catalog_and_numbers_success -- --ignored --exact --nocapture
run up_default_tuck_strict_e2e anaphase-helix cargo test --test up_tool_catalog_e2e up_default_tuck_strict_production_real_stack_e2e -- --ignored --exact --nocapture
run up_default_chrome_e2e anaphase-helix cargo test --test up_tool_catalog_e2e up_default_webui_real_stack_and_chrome_approval_e2e -- --ignored --exact --nocapture
run up_explicit_legacy_e2e anaphase-helix env ANAPHASE_RUNTIME=legacy cargo test --test up_tool_catalog_e2e up_real_stack_isolated_caller_key_env_and_real_mind_nonempty_memory -- --ignored --exact --nocapture
run up_3c_fixture_check anaphase-helix cargo test --test up_tool_catalog_e2e up_3c_sigterm_noninteractive_hold_governed_clean_shutdown -- --ignored --exact --nocapture

printf 'finished=%s\n' "$(date '+%Y-%m-%d %H:%M:%S %z')" | tee -a "$OUT/results-e2e.txt"
