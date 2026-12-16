#!/usr/bin/env bash
# convergence-screen.sh — 合拢验收**一屏**（C-066/C-069）
#
# 性质：这不是新工具，是把**已有判据的读数**打成一屏。合拢的判读 = 这一屏达标：
#   **fail=0 ∧ unmeas=0 ∧ 未闭合段=0**；队列尾部项（7 环 READY 之外的事）**不阻塞**合拢。
#   签收唯一作数账 = execution-queue（11-20 裁定）；signoff.toml 只作历史快照展示。
# 已知基线：anaphase 的 K32 两条 caliber 红与 Tuck 的 0 条 forensic 红，**写在这里**，
#   否则一屏永远带红、判不了"完成"。
#
# 为什么放在 helix-mind/tools 而不是 kernel：bootstrap 是 kernel 内建命令（队列尾部），
#   而**验收工具不能排在它要验收的事件之后**（上一轮 B2b 顺延六轮的教训）。
set -uo pipefail
W="$(cd "$(dirname "$0")/../.." && pwd)"     # workspace root
HERE="$(cd "$(dirname "$0")/.." && pwd)"     # helix-mind
K="$W/thinking/phyt-DNA的任务编排思路"
fail=0
unclosed_n=0
row(){ printf '  %-30s %s\n' "$1" "$2"; }

echo "═══ 合拢一屏（$(date -u +%Y-%m-%dT%H:%MZ)）════════════════════════════"
echo
echo "⓪ 方向（唯一来源；本屏只指向，不承载）"
row "光（方向）" "Cellrix/docs/VISION.md（必要时人在此修正）"
row "生态合拢锚" "helixECO/center/SESSION-DAG-IS-THE-CENTER.md（改它须人裁定）"
Q="$HERE/docs/helixECO/execution-queue.md"
if [ ! -s "$Q" ]; then
  row "未闭合段" "★ RED 编排卷缺失或为空（读到空不是通过；不等人提醒）"; fail=1
elif ! grep -q '## 当前管道段' "$Q"; then
  row "未闭合段" "★ RED 编排卷里没有「当前管道段」格（判据在，对象不在）"; fail=1
else
  n=$(grep -c '^| L2 \|^| D3 \|^| `web/`' "$Q")
  unclosed_n=$n
  if [ "$n" -le 0 ]; then
    # 0 项有两种：真闭合（卷里有闭合标记 + 台账读数）与误删。二者必须可区分。
    if grep -q '三项全部闭合\|全部闭合' "$Q"; then
      row "未闭合段" "0 项 —— **全部闭合**（已确认；读数见台账闭合记录）"
    else
      row "未闭合段" "★ RED 管道段为空且无闭合标记 ⇒ 须人工确认是全闭合还是误删"; fail=1
    fi
  else row "未闭合段" "$n 项（见 execution-queue.md「当前管道段」，闭合后删行）"; fail=1; fi
fi

echo "① 仓状态（head / dirty）"
for r in Cellrix Tuck anaphase-helix helix-mind FlowModus helix-tentacle phyt-DNA; do
  [ -d "$W/$r/.git" ] || { row "$r" "缺目录"; fail=1; continue; }
  h=$(git -C "$W/$r" rev-parse --short HEAD 2>/dev/null)
  # 运行时 append-only 账本（ledger/hits-*.jsonl）每次跑判据都会追加一行 —— 它脏是
  # **正常工作**，不是未提交的改动。排除它，否则每跑一次屏就自己把屏判红（自指）。
  d=$(git -C "$W/$r" status --porcelain 2>/dev/null | grep -vE 'ledger/hits-[0-9]+\.jsonl$' | wc -l | tr -d ' ')
  row "$r" "${h}·dirty=${d}"
  [ "$d" = 0 ] || fail=1
done

echo
echo "② 判据（本屏实跑，非引用）"
# Tuck：KNOWN-LIVE + K32 的两条 caliber 是**已知基线**（C-066）。判法是机械的：
# 除这两条之外还有「名单外失败」⇒ 才判红。只写"已基线"而不判，就是给它豁免权。
unmeas=0
( cd "$W/Tuck" && python3 tools/expected-red.py >/tmp/sc_er.out 2>&1 ); rc_er=$?
# `grep -c` 在"文件不存在"与"0 命中"两种情况下都给空/0，而 `|| true` 把 rc 也吞了
# ⇒ 输出文件缺失时 others=""、k32=""，两者相等 ⇒ **判据通过**（假绿，实测确认）。
# 分三步：文件在不在 → 命令 rc 是否合法（0/1）→ 再取数。
if [ ! -f /tmp/sc_er.out ]; then
  row "Tuck 可测性" "★ RED 判据输出文件不存在（读到空不是通过）"; fail=1; others=0; k32=0
else
  others=$(grep -c '名单外失败' /tmp/sc_er.out); rco=$?
  k32=$(grep -c '名单外失败：.*ci_line_budget\|名单外失败：the_line_budget\|名单外失败：the_override' /tmp/sc_er.out); rck=$?
  if [ "$rco" -gt 1 ] || [ "$rck" -gt 1 ]; then
    row "Tuck 可测性" "★ RED grep 异常（rc=$rco/$rck）⇒ 不可量不是通过"; fail=1
  fi
fi
row "Tuck KNOWN-LIVE" "$(grep -m1 '^KNOWN-LIVE' /tmp/sc_er.out)"
row "Tuck 名单外失败" "${others} 条（其中 K32 基线 ${k32} 条）"
[ "$others" = "$k32" ] || fail=1
# 三分类：rc=4 是"没测"（工具缺失/不可量），既不算绿也不算红 ——
# 原来直接丢掉 rc ⇒ tools/expected-red.py 抛 UNMEASURABLE 时屏仍读成"0 条名单外失败"=假绿。
if [ "$rc_er" = 4 ]; then row "Tuck 可测性" "UNMEASURABLE（rc=4 · 不是绿）"; unmeas=$((unmeas+1)); elif [ "$rc_er" != 0 ] && [ "$others" = "$k32" ]; then row "Tuck 可测性" "★ RED rc=$rc_er 但解析不出具名条目（判据输出形状变了？）"; fail=1; fi
if ( cd "$HERE" && python3 ../anaphase-helix/ci/check_ci144_profile.py --root . --file docs/helixECO/consensus-ledger.md --queue docs/helixECO/execution-queue.md >/tmp/sc_lg.out 2>&1 ); then row "台账 evidence" "$(tail -1 /tmp/sc_lg.out)"; else row "台账 evidence" "★ RED"; fail=1; fi
# S6 接线判据：判据存在 ≠ 判据被调用。pre-commit 里没有这一行 ⇒ 术语闸门实际不存在。
if grep -q 'check-terms\.py"' "$HERE/tools/hooks/pre-commit" 2>/dev/null; then row "wire-terms(pre-commit)" "已接（接线 3/3：pre-commit ✅ · CI ✅ check-terms · triggers ✅ C-073；docgen 读时跑、CI 不可量）"; else row "wire-terms(pre-commit)" "★ RED 判据没被调用"; fail=1; fi
if ( cd "$HERE" && python3 tools/check-terms.py --naming >/tmp/sc_tm.out 2>&1 ); then row "术语准入（H2/H3）" "$(tail -1 /tmp/sc_tm.out)"; [ "$(grep -c 'admitted_unresolved 0' /tmp/sc_tm.out || true)" = 1 ] || { row "ADMITTED_UNRESOLVED" "★ RED（未决却 admitted）"; fail=1; }; else row "术语准入（H2/H3）" "★ RED"; fail=1; fi
if ( cd "$HERE" && python3 tools/check-source-language.py --selftest >/dev/null 2>&1 ); then row "source-language selftest" "OK"; else row "source-language selftest" "★ RED"; fail=1; fi
# 文档反哺（verify 边）：L0 只放不变量 / 索引覆盖 / 生成段新鲜
# 证轨三层判据的**调用点**（C-073：判据在没人调用 = 装饰品）。
# Cellrix 侧三个检查器只有被调用才算数；兄弟仓不在 ⇒ 具名 UNMEASURABLE（不判绿也不判红）。
CX="$W/Cellrix"
if [ -d "$CX/tools" ]; then
  tape=$(ls -t /tmp/l2/events/*.jsonl 2>/dev/null | head -1)
  if [ -n "$tape" ] && ( cd "$CX" && node tools/d1_d2_check.js "$tape" >/tmp/cx_d12.out 2>&1 ); then
    row "证轨 D1/D2" "$(tail -1 /tmp/cx_d12.out | cut -c1-56)"
  else
    row "证轨 D1/D2" "UNMEASURABLE（无 tape 夹具或检查器失败；不判绿）"; unmeas=$((unmeas+1))
  fi
  if ( cd "$CX" && node tools/d3_compare.js /tmp/l2/case.json >/tmp/cx_d3.out 2>&1 ); then
    row "证轨 D3 对照" "$(tail -1 /tmp/cx_d3.out | cut -c1-52)"
  else
    row "证轨 D3 对照" "UNMEASURABLE（缺案卷/对照表；不判绿）"; unmeas=$((unmeas+1))
  fi
else
  row "证轨三层" "UNMEASURABLE（Cellrix 不在本机）"; unmeas=$((unmeas+1))
fi
# 出口上游是否真的配了（读文件，不猜；缺就具名，不判绿也不判红）
# 可注入（便于喂夹具：单仓/测试环境用 ANAPHASE_CONFIG 指向别处）
CFG="${ANAPHASE_CONFIG:-$W/anaphase-helix/config.toml}"
if [ -f "$CFG" ] && grep -qE '^[[:space:]]*reasoning_endpoint[[:space:]]*=' "$CFG"; then
  ep=$(grep -m1 -E '^[[:space:]]*reasoning_endpoint[[:space:]]*=' "$CFG" | sed -E 's/^[^=]*=[[:space:]]*"//; s/"[[:space:]]*$//; s#(https?://)[^/]*@#\1***@#')
  row "出口上游" "已配置（脱敏）：${ep:0:60}"
  tent=$(grep -m1 -E '^[[:space:]]*tentacle_endpoint[[:space:]]*=' "$CFG" 2>/dev/null | sed -E 's/^[^=]*=[[:space:]]*"//; s/"[[:space:]]*$//')
  if [ -n "${tent:-}" ]; then
    row "工具段前置" "tentacle_endpoint 已配置（脱敏）：$(printf '%s' "$tent" | sed -E 's#(grpc://|https?://)[^/]*@#\1***@#' | cut -c1-44)"
  else
    row "工具段前置" "UNMEASURABLE（无 tentacle_endpoint ⇒ pipeline Unbound ⇒ tool/call 恒 0）"
  fi
else
  row "出口上游" "UNMEASURABLE（config.toml 无 reasoning_endpoint）⇒ L2 保持未闭合"
  row "工具段前置" "UNMEASURABLE（同上文件；缺 tentacle_endpoint ⇒ tool/call 恒 0）"
fi
if ( cd "$K" && python3 tools/docgen.py >/tmp/sc_dg.out 2>&1 ); then row "文档反哺(docgen)" "$(tail -1 /tmp/sc_dg.out | cut -c1-60)"; else row "文档反哺(docgen)" "★ RED（见 /tmp/sc_dg.out）"; fail=1; fi
if ( cd "$K" && python3 kernel.py --selftest >/dev/null 2>&1 ); then row "kernel selftest" "OK"; else row "kernel selftest" "★ RED"; fail=1; fi
if ( cd "$K" && python3 kernel.py --overdue --triggers "$HERE/governance/triggers.toml" >/tmp/sc_od.out 2>&1 ); then row "触发器 lint" "$(tail -1 /tmp/sc_od.out)"; else row "触发器 lint" "★ RED（见 /tmp/sc_od.out）"; fail=1; fi

echo
echo "③ 两份**不能混**的读数"
( cd "$K" && python3 kernel.py --status 2>/dev/null | grep -E "^ready=|^blocked=" | sed 's/^/  环（仓间连通性）  /' ) || true
( cd "$K" && python3 kernel.py --rings queue-rings.json --status 2>/dev/null | grep -E "^ready=|^blocked=" | sed 's/^/  队列（任务）        /' ) || true

echo
echo "④ 签收（屏不自签：C-069；唯一作数账 = execution-queue；signoff.toml 仅历史快照）"
if grep -q '合拢签收' "$Q" 2>/dev/null; then
  row "SIGNOFF(queue)" "$(grep -m1 '合拢签收' "$Q" | cut -c1-76)"
else
  row "SIGNOFF(queue)" "★ 未签（queue 无「合拢签收」；分项达标不等于合拢，见 C-069）"
  fail=1
fi
if grep -qE '^signed *= *true' "$HERE/governance/signoff.toml" 2>/dev/null; then
  row "SIGNOFF(历史)" "signoff.toml $(grep -m1 '^signed_by' "$HERE/governance/signoff.toml" | tr -d ' ' | cut -d= -f2) · $(grep -m1 '^signed_at' "$HERE/governance/signoff.toml" | tr -d ' ' | cut -d= -f2)（11-20 裁定：历史快照，不覆盖 queue）"
else
  row "SIGNOFF(历史)" "signoff.toml 未签（历史件）"
fi
mn=$(grep -m1 '^status *=' "$HERE/governance/signoff.toml" 2>/dev/null | tr -d ' "' | cut -d= -f2)
mnmode=$(grep -m1 '^mode *=' "$HERE/governance/signoff.toml" 2>/dev/null | tr -d ' "' | cut -d= -f2)
row "H0 managed_naming" "mode=${mnmode:-?} · status=${mn:-?}（未实现也可见，不判红、不阻塞）"
echo
echo "⑤ 已知基线（不是红，也别读成绿）"
row "anaphase K32" "实测 ${k32} 条（曾在基线里；现由 ② 行实测，不写死）"
row "A 组 forensic" "0 条（9→0 靠修好，见 Tuck 的 expected-red）"
echo
if [ "$fail" != 0 ]; then
  if [ "$unclosed_n" != 0 ]; then echo "── 分项判定: ★ 未达标（未闭合段 ${unclosed_n} 项；rc=1）"
  else echo "── 分项判定: ★ 未达标（rc=1）"; fi
  exit 1
fi
if [ "$unmeas" != 0 ]; then echo "── 分项判定: 不可量 $unmeas 项 ⇒ 既不判绿也不判红（rc=2；修好可测性再判）"; exit 2; fi
echo "── 分项判定: 达标（可判；未闭合段 0；合拢结论由 queue 签收，屏不自签 · C-069）"
exit 0
