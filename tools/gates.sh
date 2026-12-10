#!/usr/bin/env bash
# gates.sh —— 一条命令跑完**生态各仓**的门与读数，输出一张表（2026-12-10）。
#
# 为什么放在 helix-mind 而不是 phyt：phyt 是**仪器仓**（扫描/门/护栏），它有"红不许溜出本机"
# 的提交钩子，而本脚本是**编排**（决定跑哪些仓、按什么顺序、用什么调法），不是新判据。
# 编排归生态层；判据仍在各仓，红就走红。
#
# 用法：  tools/gates.sh                      # 全量（含 cargo test，慢）
#         PHYT_GATES_FAST=1 tools/gates.sh   # 跳过 cargo test（其余照跑）
# 退出码：0 全绿 · 1 有红 · 3 只跑出门外数据 + 具名跳过
set -uo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
ECOS="$(cd "$HERE/.." && pwd)"
export PHYT_LEDGER="${PHYT_LEDGER:-$(mktemp -d)/ledger}"; mkdir -p "$PHYT_LEDGER"   # 必须是**目录**
FAIL=0; SKIP=0
row(){ printf '  %-10s %-30s %s\n' "$1" "$2" "$3"; }
run(){ local name="$1" dir="$2"; shift 2
  local out rc; out="$(cd "$dir" && "$@" 2>&1)"; rc=$?
  if [ $rc -eq 0 ]; then row PASS "$name" "rc=0"
  else row RED "$name" "rc=$rc"; printf '%s\n' "$out" | tail -3 | sed 's/^/      /'; FAIL=1; fi; }
skip(){ row SKIP "$1" "具名跳过：$2"; SKIP=1; }

echo "== 生态门（$(date '+%Y-%m-%d %H:%M:%S')）=="
for t in p0a_domain_check gate_inventory_check surface-count hardcode_census regex_census; do
  [ -f "$ECOS/Cellrix/tools/$t.js" ] && run "cellrix/$t" "$ECOS/Cellrix" node "tools/$t.js"
done
[ -f "$ECOS/anaphase-helix/ci/check_line_budget.py" ] && run "anaphase line-budget" "$ECOS/anaphase-helix" python3 ci/check_line_budget.py
run "mind doc-pointers" "$HERE" python3 tools/doc-pointers.py
[ -f "$HERE/tools/canon-drift.py" ] && run "mind canon-drift" "$HERE" python3 tools/canon-drift.py
# 能力索引：登记条目指向的路径必须存在（否则索引自己腐烂，而"刚好出现"就落空）。
run "mind capability-index" "$HERE" python3 tools/capability-index-check.py

if [ "${PHYT_GATES_FAST:-0}" = "1" ]; then skip "cargo test（两仓）" "PHYT_GATES_FAST=1"
else
  run "cellrix tests"  "$ECOS/Cellrix"         cargo test -q --all-features
  run "anaphase tests" "$ECOS/anaphase-helix"  cargo test -q --no-fail-fast
fi
run "phyt validate(probe)" "$ECOS/phyt-DNA" bash tools/validate.sh --probe-all
run "phyt spec-lint"       "$ECOS/phyt-DNA" bash tools/spec-lint.sh
run "phyt xray"            "$ECOS/phyt-DNA" bash tools/xray.sh

echo "-- ledger: $PHYT_LEDGER"
[ $FAIL -eq 1 ] && exit 1
[ $SKIP -eq 1 ] && exit 3
exit 0
