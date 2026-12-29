# Anaphase 待裁两项 · 过期 CI-6 waiver 与 K-033 安全终判（2026-12-29 · 只读）

- **状态**：成稿时为 `DECISION_REQUEST`（只列事实、选项与建议，不是施工令或默认同意）；
  **2026-12-29 晚 Accountable 已批准 D1=A、D2=A 并实施，记录见下**；原选项保留为历史依据。
- **授权**：Accountable 2026-12-29「同意! 执行!」中的第四项：过期 waiver 如何收口、K-033 两路径如何选。
- **边界**：成稿阶段（只读）**没有**修改 `ci/baseline.toml`、`ci/check_line_budget.py`、
  `src/run_cycle/safety_gate.rs`、`src/run_cycle/mod.rs` 或任何测试；后经 Accountable 批准才实施 D1/D2
  （见下）。**始终没有**拆 `main`、解 `ci144 ↔ run_cycle`、进 P3、动右脑原型。
- **事实底座**：Anaphase `rs`，HEAD `d25f713`；2026-12-29 只读测量。测试基线另见
  [只读基线报告](anaphase-baseline-readonly-2026-12-29.md)（若 cargo test 未完成，该报告会明说，不代填绿）。

> **裁决与实施记录（2026-12-29 晚）**
>
> - Accountable「**批准实施!**」：**D1 = A**（仅让过期 waiver 在 PASS 时显著警告 + 补测试；不恢复阈值、不改 waiver 表、不改退出码语义）；**D2 = A**（两路径统一 fail-closed，同步更新固定旧分歧的测试断言）。要求 D1/D2 独立提交，先查清测试真相，再实施；本阶段不拆 main、不解环、不进 P3。
> - **测试真相**：先补齐剩余 11 个集成目标。全部 56 个测试目标分段覆盖合计 **591 passed / 9 failed / 11 ignored**；完整 9 个失败与只读诊断见 [Anaphase 既有测试失败 · 只读诊断](anaphase-run-cycle-pipeline-failures-diagnosis-2026-12-29.md)。**当时这 9 个既有失败未修，待 Accountable 拍板；后续已于 2026-12-29 深夜全部修复**；原 5 个 `run_cycle_pipeline` 失败与 D2 无关（其 safety stub 走 `Ok(true)`，不经过 audit-Err 分支）。
> - **D1 已实施并独立提交**：`anaphase-helix` `76677d8`（`fix(ci): show expired CI-6 waivers on PASS (D1=A)`）。验证：`python3 ci/check_line_budget.py --root .` → 输出 `WARN  8 waiver(s) are past due...` 后再 `PASS`，exit **0**；NOCL 708 未增；`cargo test --test ci_line_budget` → **19 passed / 0 failed**（含新增 expired-on-PASS 与 active-quiet 两条）。未恢复阈值，未改 `ci/baseline.toml`。
> - **D2 已实施并独立提交**：`anaphase-helix` `16266ef`（`fix(safety): fail closed on audit errors in both paths (D2=A)`）。删除 `OnAuditError` 参数与 `ReportSuccess` 分支；两条 Execution 路径在 audit Err 时都返回 `Refused(Failure)`。验证：`cargo test --lib` → **356 passed / 0 failed**；`ci/check_line_budget.py --root .` exit **0**；guard/tag 静态对账 11 guards / 11 tags、无悬空；`ci/pits.toml` 的 K-033 → `status = "fixed"`，原 `gate-directions-differ` guard 退役（`hitl-error-blocks` 保留）。测试通过后只做了一处同文件注释收尾，未改代码语义。
> - **独立安全债务**：SD-01..SD-03 另立 [独立安全债务 · CallerVerify / 外部边界硬前置](../helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md)，不并入 D1/D2/K-033 清理。
> - **后续（2026-12-29 深夜）**：9 个既有失败按 Accountable/GM 裁决全部处置：内层 A→B→A 守卫 `5ef901f`；6 个 ReAct stub `84d0786`；snapshot golden `a0a8953`；lumtract-v14 hooks 声明 `14cef22`（helix-mind）；只读不变量复核 `6697d75`。最终全量 `CARGO_INCREMENTAL=0 cargo test --all-targets --no-fail-fast -j 4` → **exit 0，56 targets，599 passed / 0 failed / 11 ignored**（22:53:48–23:44:24，构建 4m24s）。见 [最终 0-failure 基线](anaphase-final-0failure-baseline-2026-12-29.md)。
> - 未拆 main、未解 `ci144 ↔ run_cycle`、未进 P3、未动右脑/Anaphase 其它范围。

## 0. 需要 Accountable 拍板的两件事

> 本节是成稿时的待裁表；两项已于 2026-12-29 晚由 Accountable 批准（D1=A、D2=A），实施与验证见顶部记录。

| 编号 | 问题 | 建议（仅供裁决，不是已定） |
|---|---|---|
| **D1** | 8 条已过期 CI-6 waiver 如何收口？ | **先做方案 A（只让过期可见）**；是否恢复行数阈值（B）、是否重签/删除 waiver（C）另行决定 |
| **D2** | K-033：safety audit 不可用时，legacy 与 structured 两条路径如何统一？ | **选 A：两路径都 fail-closed（`Block`）**；若你选择保留双路径（C），必须记录这就是被接受的风险 |

成稿时两项需要**你本人签字**；我（执行者）不替你选。2026-12-29 晚 Accountable 已批准并完成 D1/D2 实施，
见顶部记录。

## 1. D1 · 过期 CI-6 waiver

### 1.1 事实

- `ci/baseline.toml:16-70` 共 **8 条** `[[waiver]] check="CI-6"`，全部已过期：

| # | target | owner | due |
|---|---|---|---|
| 1 | `src/bind.rs` | jason | 2026-10-18 |
| 2 | `src/rails.rs` | TBD | 2026-10-16 |
| 3 | `src/adapters/mind.rs` | TBD | 2026-10-16 |
| 4 | `src/adapters/http_reasoning.rs` | TBD | 2026-10-30 |
| 5 | `src/contract/mod.rs` | TBD | 2026-11-13 |
| 6 | `src/bin/up.rs` | TBD | 2026-11-13 |
| 7 | `src/main.rs` | TBD | 2026-11-27 |
| 8 | `src/run_cycle/mod.rs` | TBD | 2026-12-11 |

- 用仓库自己的加载器 `ci.allowances.load_waivers('ci/baseline.toml', 'CI-6', date(2026,12,29))` 实测：
  **active = 0，expired = 8**（8 个 target 全部在 expired 列表）。
- `waived` 之后只用于“豁免无效（idle waiver）”检查（`ci/check_line_budget.py:714-739`），
  而该检查在 `budget is None` 时被显式跳过（`:727-731`）；`expired` 只进入 `expired_note`（`:634-639`），
  后者又只在失败路径 `:964` 打印。**即当前这两类 waiver 信息都不影响 PASS 输出，也不产生有效豁免。**
- 2026-12-29 运行 `python3 ci/check_line_budget.py --root .`：
  - **exit 0**；
  - stdout 末行：`PASS  ratchet held (no policy threshold)  DATA-ONLY branches <= 10  lines <= 120  (300 long line(s), advisory)`；
  - **没有任何 expired / waiver 警告**；
  - 另提示 ratchet 在检查中被改写后已还原（`NOTE ... RESTORED`，测量保持只读）；
  - `--json` 为 `{"exit": 0}`。
- 当前 NOCL（检查器报告，top 5）：`src/main.rs` **1196**、`src/run_cycle/mod.rs` **943**、
  `ci/check_line_budget.py` 708（tooling class 900）、`src/model_routing.rs` 677、
  `src/session_events/convergence.rs` 636。另有 **300 条**超 120 字符行，`line-mode=warn` 仅提示。
- **根因不在“过期”三个字本身，而在两层叠加**：
  1. `ci/check_line_budget.py:1017` 的 `main()` 固定向 `run(...)` 传 **`budget=None`**；
     `:617-623` 的 S.7（2026-11-16）注释说明本仓**已无行数政策阈值**，budget 恒 None ⇒ 不再产生“超标”判定，
     只记录 NOCL 供报告；增长由 ratchet（相对恶化）判。
  2. waivers 在 `:524` 载入，`expired_note` 在 `:634-639` 生成；但 **只在失败路径 `:964` 打印**
     （`:964-965`），`PASS` 路径在 `:935-937` 已 `return 0`。所以有 expired 也静默 PASS。
- 文件自身约定（`ci/baseline.toml:3-5`）：waiver 是“有日期的债”，**due 后停止生效、检查应重新变红**。
  当前实现与该约定不一致；`check_line_budget.py` 头部描述也仍说“waivers/预算”，但 S.7 后语义已变。
- **准确说法**：当前“PASS”只表示 *ratchet held / 无政策阈值*，**不表示**这 8 条 waiver 有效或超线已获批准。
  waivers 在 `budget=None` 下本来就“豁免”不了任何行数判断；过期只是让其中文声明与现实更不一致。
  这是**门禁判词失真**，不是正在放行 8 个超线文件（因为当前没有“超线”这一判据）。

### 1.2 选项与代价

| 方案 | 做什么 | 不做什么 | 代价 / 风险 | 建议 |
|---|---|---|---|---|
| **A · 可见化** | 让 PASS 也打印 expired 警告（并考虑 `--json` 增加 expired 字段），退出码语义保持（无阈值仍 0）；在现有 `tests/ci_line_budget.rs` 补 expired 在 PASS 输出可见的测试，确保不再静默 | 不恢复行数阈值；不改 waiver 的 owner/due；不改变 ratchet | 最小；但会改 checker 输出，需确认无消费者逐字解析 stdout/JSON；`TBD` owner 仍不解决“谁负责” | **先做** |
| **B · 恢复/定义行数政策阈值** | 由 Accountable 重裁：设置阈值/超额政策、是否设 grandfathering、waiver 如何重签、是否分阶段 | 不是机械改一个数；可能需改 CI-6 规则/文档/waiver 表 | 大：S.7 已于 2026-11-16 取消阈值；按现 NOCL，`main.rs` 1196、`run_cycle/mod.rs` 943 等会大量超线；会触发拆分/豁免/关账政策讨论，**不是零风险小修** | 不在 A 中夹带；需单独裁决 |
| **C · 逐条重裁 waiver** | owner 逐条决定：续期、改 owner、删除、或改为拆分计划；`TBD` 必须先有 owner | 没有阈值时，单纯改 due 仍不会让任何检查变红（waiver 继续 inert） | 若 B 未定，C 只是文档整理；若一边拆 `main`/`run_cycle`，需新的 ADR 与回归，属于大手术 | 可以清理，但**不能替代 B 的定义**；先 A 再谈 |

**建议**：先批准 **A（只可见化）**，把“过期却静默 PASS”的失真消掉；然后单独决定 B（是否恢复阈值）
或 C（逐条清理/重签）。不建议在 A 里顺手改阈值或删除 waiver 表项——那会伪装成“小清理”。

**给 D1 的签字问题**（任选其一，可分批）：

1. 「批准 D1 方案 A：仅让过期 waiver 在 PASS 时可见（仍需另签实施改动，不恢复阈值，不改 waiver 表）」；
2. 「批准 A + B：…（另附阈值/超额政策）」；
3. 「先不改代码；只清点/清理 waiver 表（C）」。

## 2. D2 · K-033：安全审计不可用时，success 报告还是 block？

### 2.1 事实

- 枚举 [`safety_gate.rs:37-45`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate.rs#L37-L45)：
  `OnAuditError::ReportSuccess` 与 `OnAuditError::Block` 并存。
- 审计结果处理 [`safety_gate.rs:97-118`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate.rs#L97-L118)：
  - `Ok(true)` → `Cleared`；
  - `Ok(false)` → `Refused(Failure)`；
  - `Err(e)`：
    - `ReportSuccess` → `Refused(TransitionCondition::Success)`，日志原文：
      `"Safety audit unavailable ...: ALLOWING and reporting success without running it (K-033, legacy path)"`
      （[`safety_gate.rs:107-112`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate.rs#L107-L112)）；
    - `Block` → `Refused(Failure)`（[`safety_gate.rs:114-117`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate.rs#L114-L117)）。
- HITL（人确认）的 `Rejected/Cancelled/Unavailable` 在**两条**路径都返回 `Failure`
  （[`safety_gate.rs:83-95`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate.rs#L83-L95)）；
  K-033 只关乎 **safety audit 不可用**时的分歧。
- 调用点：
  - legacy：`run_cycle/mod.rs:1351-1358`，传 `ReportSuccess`（`:1357`）；
  - structured：`run_cycle/mod.rs:1456-1464`，传 `Block`（`:1463`）。
- 当前路由判据（[`run_cycle/mod.rs:1301`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/mod.rs#L1301)）：
  **`if !self.context.calls.is_empty()` 才走 structured**；`calls` 为空则走 legacy（`:1340-1361`）。
  旧代码注释 `safety_gate.rs:1-24`（尤其 `:12-21`）仍写
  `if self.pipeline.is_some() && !self.context.calls.is_empty()`，与当前 `mod.rs:1298-1301`
  的 binding/dark 判据**不一致**（过期注释；事实见 `mod.rs:1298-1301`）。
- `with_tool_command` 在生产代码中未发现调用：定义在 `run_cycle/mod.rs:668`，全仓只在
  `tests/integration_test.rs:207` 使用（另有历史文档）。`mod.rs:1340-1341` 的注释说明
  legacy 只在 `calls` 为空时运行，它回的是占位串、不构成一次“做”；但这只说明 legacy 生产上通常碰不到
  自定义命令——是否有真实副作用取决于装配的 `tool`/command，**不能**据此断定 `ReportSuccess` 不会导致
  “成功但未审计”的状态，尤其工具/装配可变。本轮未运行验证。
- 测试目前**把分歧固定为现状**：
  - [`safety_gate_tests.rs:61-132`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate_tests.rs#L61-L132)
    表中有 K-033 两行（`:109-123`）：同一 audit `Err`，`ReportSuccess` 期望 `Refused(Success)`，
    `Block` 期望 `Refused(Failure)`；
  - [`safety_gate_tests.rs:250-276`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate_tests.rs#L250-L276)
    `the_two_policies_disagree_and_that_is_the_recorded_defect` 显式 `assert_ne!`；
  - [`run_cycle/tests.rs:1288-1323`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/tests.rs#L1288-L1323)
    固定两个调用点分别为 `ReportSuccess` / `Block`。
  ⇒ 选择任何统一方向都要**同步改这些测试与 K-033 记录**；不能只改一处代码。

### 2.2 选项

| 方案 | 行为 | 优点 | 代价 / 风险 | 建议 |
|---|---|---|---|---|
| **A · 两路径统一 fail-closed（都 `Block`）** | safety audit 不可用时，legacy 与 structured 都返回 `Refused(Failure)`，不再报成功 | 安全方向一致；消除“未审计却报成功”的路径；K-033 结案 | legacy 行为改变；审计后端不可用时更多周期失败（这是有意 fail-closed）；需改 `safety_gate_tests.rs`、`run_cycle/tests.rs`、K-033 坑记录/注释；需确认无调用方依赖 legacy 的 Success | **推荐（安全方向）**，但必须 Accountable 签 |
| **B · 两路径统一 `ReportSuccess`** | audit 不可用时两路径都报 Success | 表面统一 | 让 structured 的 fail-closed 退化为“未审计也成功”；与安全审计的用途相悖 | **不推荐**；除非明确接受风险并有补偿控制 |
| **C · 保留双路径（按上下文），确认并记录** | 继续 legacy `Success`、structured `Failure`；把当前判据和风险写清，更新过期注释 | 不改运行时行为，零行为回归 | 同一审计缺失仍有两个相反安全终判；需要 Accountable 明示“接受这一风险”并写清哪条路径可成功；K-033 不结案，测试继续锁分歧 | 仅在 owner 明确接受时；**不默认推荐** |

**建议**：D2 选 **A（两路径都 Block）**。理由（链-6）：安全审计不可用时应失败关闭；
“未审计却报成功”比多一次显式失败更危险。但这是**安全语义裁决**，由 Accountable 签，不代签。

**实施提醒（若选 A）**：

1. `safety_gate.rs:37-45`：是否删除 `ReportSuccess` 或保留但不再有调用点；若删除，更新
   `safety_gate_tests.rs:237-245` 的穷尽 match、`run_cycle/tests.rs` 的调用点断言；
2. 两处调用点都改为 `Block`（或移除参数、单一行为）；
3. 更新 K-033 记录（`ci/pits.toml` / 相关注释）与 `safety_gate.rs:1-24` 的过期判据；
4. 加/改回归：audit `Err` 在 legacy 与 structured 都返回 `Failure`；HITL 现有分支不变；
5. 重新跑 `cargo test --all-targets` 与 `python3 ci/check_line_budget.py --root .`；
6. 另开提交；不在本轮做。

## 3. 两项与“拆 main / 解环”的关系

- D1 的 B 与 C 会触及行数政策/waiver；**不等于**批准拆 `main.rs` 或拆 `run_cycle/mod.rs`。
- D2 的实施是安全行为修正，**不等于**批准解 `ci144 ↔ run_cycle` 或用一句话重构。
- 按 2026-12-29 已同意的顺序：先收口这两项失真，再谈“边界手术”的 ADR（拆 `main`、解唯一环）；
  本文件不授权任何一项施工。

## 4. 复现命令

```bash
cd /Users/jason/Developer/Jasonmilk/anaphase-helix
python3 ci/check_line_budget.py --root .
python3 ci/check_line_budget.py --root . --json
python3 - <<'PY'
import sys, datetime
sys.path.insert(0,'ci')
from allowances import load_waivers
active, expired = load_waivers('ci/baseline.toml','CI-6', datetime.date(2026,12,29))
print('active', len(active), 'expired', len(expired), 'expired targets', expired)
PY
rg -n 'ReportSuccess|OnAuditError|K-033' src/run_cycle/safety_gate.rs src/run_cycle/safety_gate_tests.rs src/run_cycle/tests.rs src/run_cycle/mod.rs
rg -n 'with_tool_command' .
```

**给 Accountable 的最小回复格式**（示例，不是代签）：

- D1：`选 A` / `选 A+B` / `暂不选，只清理`；
- D2：`选 A（两路径都 Block）` / `选 B` / `选 C（接受风险）`；
- 是否批准按选择另开实施提交：`批准实施` / `不批准，仅记录`。

在你回复前，两项保持现状；不开始拆 `main`、不解环、不改 Anaphase 代码、不进 P3。
