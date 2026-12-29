# `19db334` 后安全/账本不变量 · 只读复核（2026-12-29 晚）

- **状态**：`READ_ONLY_AUDIT`；在更新那 6 个失配测试**之前**完成。没有改 Anaphase 代码/测试。
- **对象**：`anaphase-helix` `rs`，当时 HEAD `16266ef`（D2 后）；对照 2026-12-20 `19db334`。
- **目的**：确认 `19db334`（`Execution Success → Reasoning`）是否仍保住原安全/账本不变量，再决定能否只更新失配测试的 stub/夹具与流程期望。**未发现代码本身丢失这些保证。**

## 1. `19db334` 改了/没改什么

- `git show --stat 19db334`：4 个文件、15 insertions / 10 deletions；只涉及
  `src/run_cycle/{mod,reasoning,reflection,tests}.rs`。
- 核心改动：transition `(Execution, Success)` 从 `Reflection` 改为 `Reasoning`；
  内层 `max_visits` 扩为 `HelixState::ALL.len() + 3 * cycle_cap`；记录 `turn_tool_history`；
  每 Turn 只记一次起点；并同步一条状态表测试期望。
- **未改**：计划的 is_plan / contains_tool_request 拒绝、证据回显降级、verdict 追加与 stage6 事件、
  safety gate 的方向。

## 2. 三项重点核实

### 2.1 tool plan 不泄漏为回复 —— 仍成立（静态）

- [`src/run_cycle/reflection.rs:211-215`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/reflection.rs#L211-L215)
  仍在 finalize 回答上用 `contains_tool_request` + `parse_reasoning_output` 判 `is_plan`；
  [`reflection.rs:232-278`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/reflection.rs#L232-L278)
  仍执行“有界复问；仍为计划则拒绝泄漏、降级证据回显并记 Unmet”的路径。
- [`src/run_cycle/reasoning.rs:486-498`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/reasoning.rs#L486-L498)
  对 schema 不匹配的计划仍 fail-closed；无计划/非计划路径才落入正常回答。
- 旁证（在 `19db334` 之后运行的最终测试中已绿）：
  `a_reply_that_asks_for_a_tool_is_refused_even_in_prose_plus_tool_shape`、
  `contradictory_reply_degrades_to_the_evidence_echo_when_no_retry_is_allowed`、
  `finalize_reasks_when_the_reply_contradicts_its_evidence`。
- 需要动态确认的：`finalize_never_leaks_a_tool_plan_as_the_reply` 与
  `finalize_reasks_once_then_accepts_the_answer` 在改为新 ReAct 顺序后仍守住这些断言。

### 2.2 full_chain verdict 非空 —— 路径仍在；失败来自 stub 不进入 Reflection

- 状态表仍有 `Reasoning NoToolNeeded → Reflection`、`Reasoning Impass → Reflection`、
  `Reflection Success → Perception`（[`mod.rs:588-589`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/mod.rs#L588-L589)、
  [`mod.rs:611`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/mod.rs#L611)）。
- Reflection 的 `verdict` 仍由 `build_verdict` 构建并 `pipeline.ledger.append(verdict)`（[`reflection.rs:47-59`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/reflection.rs#L47-L59)）。
- 旧 stub 每次非 finalize 提示都返回“工具计划”，而新 ReAct 在工具成功后回到 Reasoning，
  于是循环一直重新规划（日志中 8 次 `Execution --Success--> Reasoning`），从未走到 Reflection；
  不是 verdict 路径被删。
- 需要动态确认的：`run_cycle_full_chain_met` / `run_cycle_full_chain_unmet` 的
  `out.ledger.len() == 1` 及 Met/Unmet 断言，在更新 stub 后必须恢复通过。

### 2.3 verdict 与 ledger 一致 —— 仍成立（静态），待测试确认

- 同一个 `verdict` 变量同时用于 `pipeline.ledger.append(verdict)` 和 stage6 `end` 的 detail
  （[`reflection.rs:47-60`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/reflection.rs#L47-L60)）；
  session 事件也由同一组 `reports` 派生。没有发现一条路径只写事件不写 ledger，或反过来。
- 需要动态确认的：`stage_events` 的 `verdict_status_matches_ledger` 与
  `run_cycle_emits_full_six_stage_trail` 在更新 stub 后应恢复；不得删除或放宽它们的断言。

## 3. 结论与边界

- **未发现 `19db334` 丢失上述安全/账本保证**；6 个失败符合“stub 只按旧单轮流程设计、不会发出
  no-tool 回答，因此新 ReAct 永不进入 Reflection”的解释。可以进入“仅更新 stub/流程期望、
  保留所有安全/账本断言”的步骤；更新后若这些断言仍失败，立即停下汇报，不放宽断言。
- 本轮还发现 `run_cycle_full_chain_met` 的两条 `context.calls` 断言（长度/工具名）受新语义影响：
  最终 no-tool Reasoning 会把 `context.calls` 置空（`reasoning.rs` 的 `calls = sig.calls` 路径），
  计划本身仍在已组装的 `job.calls` 与证据中。更新时应保留/等价迁移这些“计划被解析并进入 job”的
  结构断言（改为断言 `job.calls`，并明确断言最终 `context.calls` 为空），不删弱安全不变量。
- A→B→A 早停守卫是另立的第 1 项行为修复，不在本复核的 stub 更新范围内。本轮没有改代码或测试。

## 4. 后续动态确认（2026-12-29 深夜）

- 更新后的测试已通过，证明上列三项保证在当前代码仍被实际执行：
  - `tests/run_cycle_pipeline.rs`：**24 passed / 0 failed**（包括 `finalize_never_leaks...`、
    `finalize_reasks_once...`、`run_cycle_full_chain_met`、`run_cycle_full_chain_unmet`）；
  - `tests/stage_events.rs`：**4 passed / 0 failed**（含 verdict 与 ledger 一致）；
  - 最终全量 `--all-targets --no-fail-fast`：**56 targets，599 passed / 0 failed / 11 ignored，exit 0**。
- 结论：**未发现代码丢失该三项保证**；6 个测试是 stub/流程期望失配；A→B→A 由内层守卫修复并保留原
  `n == 3` 断言。唯一的断言等价迁移是 `full_chain_met` 的 `context.calls → job.calls + final calls empty`。
- 记录：[最终 0-failure 基线](anaphase-final-0failure-baseline-2026-12-29.md)。
