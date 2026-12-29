# 既有测试失败 · 只读诊断（2026-12-29 晚）

> **后续状态（2026-12-29 深夜）**：本文列出的 9 个既有失败已全部处置：
> 内层 A→B→A 守卫 `5ef901f`、6 个 ReAct stub 更新 `84d0786`、snapshot golden `a0a8953`、
> lumtract-v14 hooks 声明 `14cef22`（helix-mind）。最终全量 `--all-targets --no-fail-fast` 为
> **599 passed / 0 failed / 11 ignored，exit 0**，见
> [最终 0-failure 基线](anaphase-final-0failure-baseline-2026-12-29.md)。本文保留为诊断历史；
> §5 的待拍板项已按 Accountable/GM 裁决落实。

- **状态**：`READ_ONLY_DIAGNOSIS`；**不是修复、不是测试放行、不是新行为定案**。本轮**未改** Anaphase 代码或测试。
- **基线**：`anaphase-helix`，`rs`，HEAD `d25f713`。
- **输入**：
  - 前一运行 `cargo test --all-targets`（`CARGO_INCREMENTAL=0 -j4`，复用产物）：exit 101；45 个测试目标，
    550 passed / 5 failed / 6 ignored；停在 `tests/run_cycle_pipeline.rs`。
  - 本轮补跑（`--no-fail-fast`，只选剩余 11 个集成测试目标，复用已有构建产物）：
    `CARGO_INCREMENTAL=0 cargo test --no-fail-fast -j 4 --test run_cycle_snapshot --test security_gate --test session_convergence --test session_events_snapshot --test sse_frames_have_no_duplicate_keys --test stage_events --test tentacle_live --test tentacle_live_web_search_p0g --test tuck_gate --test upstream_live --test wakeup_trigger`
    （2026-12-29 22:12:46–22:21:37；`Finished ... in 0.51s` → **未重新编译**；exit **101**）。
    日志：[cargo-test-remaining11-nofailfast.txt](assets/anaphase-baseline-readonly-2026-12-29/cargo-test-remaining11-nofailfast.txt)。
- **合并覆盖**：45 + 11 = **56 个测试目标**（52 个集成测试文件 + 4 个 lib/bin 单元目标）；两段合计
  **591 passed / 9 failed / 11 ignored**。测试目标已全部覆盖，但**不是一个单次绿色运行**。

## 1. 完整失败清单（9 个）

| 测试文件 | 失败测试（位置） | 类别 |
|---|---|---|
| `tests/run_cycle_pipeline.rs` | `finalize_reasks_once_then_accepts_the_answer`（:502）；`finalize_never_leaks_a_tool_plan_as_the_reply`（:468）；`run_cycle_full_chain_met`（:128）；`run_cycle_full_chain_unmet`（:148）；`continued_loop_stops_on_a_b_a_cycle_too`（:789） | 与 **2026-12-20 loop 改动**同族的测试失配（A-B-A 见 §2.3） |
| `tests/stage_events.rs` | `verdict_status_matches_ledger`（:136）；`run_cycle_emits_full_six_stage_trail`（:52） | 与上一行**同族**（见 §3） |
| `tests/run_cycle_snapshot.rs` | `a_whole_cycle_matches_the_snapshot`（:235） | golden 快照漂移（ §4） |
| `tests/security_gate.rs` | `the_declared_hook_repo_list_covers_every_repo_in_the_workspace`（:739） | workspace 声明漂移（ §4） |

## 2. 原 5 个失败的根因（只读结论）

### 2.1 共同触发点：2026-12-20 的 ReAct loop 改动

- 关键提交 **`19db334`（2026-12-20，`fix(loop): tool success re-enters Reasoning as next Step with tool history; one turn/start per Turn`）**
  把状态转移
  `(Execution, Success) → Reflection`
  改成
  `(Execution, Success) → Reasoning`
  （`src/run_cycle/mod.rs` 的 transition 表；`git show 19db334` 可核）。
- 这条改动使**一次 `run_cycle` 内可以连续多轮**：Reasoning → ReflexCheck → Execution → Reasoning → …，
  直到某个 Reasoning 不再发出工具调用（或撞到内层 `max_visits`）；不再是旧测试假定的
  “**一次工具调用 → 立刻 Reflection → finalize → 一个 verdict**”。
- 原 5 个测试的最后修改都早于这条提交：
  - `ac9e708`（2026-12-19）更新 finalize / full-chain 测试；
  - `bef9fba`（2026-12-17）加入 A→B→A no-progress 测试。
- 实测日志与上述判断一致：
  - `run_cycle_full_chain_met` / `unmet`：日志各出现 **8 次** `Execution --Success--> Reasoning`，
    没有进入 Reflection/finalize；`out.ledger` 为空（测试期望 1 条）。
  - `finalize_never_leaks...`：同样多次执行，最后没有 Reflection verdict；断言 `ledger.last()` 为 Unmet 失败。
  - `finalize_reasks...`：两次工具执行（PLAN_A、PLAN_B），第三个 Reasoning 才给出自然语言；
    之后还有一次 finalize 调用，so `prompts.len()` = **4**（旧测试期望 3：plan + finalize + re-ask）。
  - `continued_loop_stops_on_a_b_a_cycle_too`：测试计数器 `n` = **27**；日志中
    `Execution --Success--> Reasoning` = **27 次**；结果仍以 impasse 收尾（该测试第 788 行通过），
    但不是在第二次 A（`n=3`）处停止。

### 2.2 归类

- **4 个（`finalize_reasks...`、`finalize_never_leaks...`、`full_chain_met`、`full_chain_unmet`）**：
  **测试失配**。生产代码是按 `19db334` 的设计执行多轮 ReAct；测试的 stub 每轮都返回“工具计划”
  （或脚本隐含旧顺序），在新语义下不会像旧假设那样在第一次工具调用后进入 finalize；
  修复方向应是更新测试夹具/期望（或若产品想要旧行为，则回滚/改状态机，那是另一项行为决策）。
- **A-B-A（`continued_loop_stops_on_a_b_a_cycle_too`，27 vs 3）**：**同一 loop 改动的测试/架构粒度冲突，
  但含真实保护口径问题**。`run_cycle_continued` 的 `seen` 集合只在**每次 `run_cycle` 返回后**检查
  `calls/evidence`；现在一次 `run_cycle` 内部已经能连续发生 A→B→A→B……，所以它不再在第 3 次
  Reasoning 调用处被识别。**旧的“第二次 A 立即停”保证在现实现中以旧粒度不成立**。
  当前实际是到 27 次才结束并 impasse。是否接受“在更晚的粒度/到达上限才停”，还是要在内层循环加
  A→B→A no-progress 守卫，**是产品行为决策**；本轮不改。
- **与 D2/K-033 无关**：这些测试使用 `NoopSafetyAdapter`（audit 返回 `Ok(true)`），不经过
  “safety audit 不可用”的分支；5 个失败发生在 tool/loop/finalize 语义，不在 `OnAuditError`。
  因此 D2 的修改不会把它们“修好”，实施 D2 后仍应把 5 个列为既有失败，而不是 D2 引入/解决的失败。

## 3. 另外 2 个同族失败（`stage_events.rs`）

- `run_cycle_emits_full_six_stage_trail`：断言 `outcome.done && outcome.success` 失败；其 stub
  `StructuredReasoning` 每轮返回同一个计划，在新 loop 下不会走到 Reflection/verdict。
- `verdict_status_matches_ledger`：找不到 `stage6 end`（同样未进入 Reflection）。
- **与 §2 的 5 个同根因**：均为 `19db334` 后测试夹具/期望仍按旧单轮流转。不是独立的新回归。

## 4. 另外 2 个不同原因

- **`a_whole_cycle_matches_the_snapshot`**：golden 期望的 `assistant/attempt` 数据是
  `{"empty":false,"text":"planned calls: numbers"}`；实测多了 `"say":""`。`git log -S '"say"'`
  显示 `cb1eabe`（`preserve visible assistant prose emitted before a tool plan; ... attempt event`）
  在 `src/run_cycle/reasoning.rs:428` 加入了 `say`。这是 **golden 快照未随字段新增更新**的测试失配，
  与 ReAct loop 的 5 个失败不是同一根因。
- **`the_declared_hook_repo_list_covers_every_repo_in_the_workspace`**：
  `helix-mind/tools/install-hooks.sh` 的 `REPOS`/`EXCLUDE` 未包含当前 workspace 里的
  **`lumtract-v14`**。是当前 workspace 的 hooks 声明与实际目录不一致（环境/声明面），不是
  5 个失败的一部分，也不是 D2 的一部分。

## 5. 给 Accountable 的拍板项

1. **4 个 finalize/full-chain 测试 + 2 个 stage_events**：接受新 ReAct 语义并更新测试夹具/期望（测试改动），
   还是认为旧的“一次工具轮后进入 finalize”语义应保留（生产行为改动，另立 ADR/提交）？
2. **A-B-A 早停**：接受“下到更晚/上限才停”（更新测试为 27 或新口径），还是要求保留“第二次 A 早停”
   （需在内层 loop 加 no-progress 守卫，属行为变更）？
3. **snapshot**：确认 `say` 字段是有意的新快照，再更新 golden；或回退字段。
4. **security_gate hook 名单**：把 `lumtract-v14` 纳入 `REPOS`/`EXCLUDE`，或从 workspace 移除该仓；
   这属于 workspace/hook 声明，与 Anaphase 运行语义分开处理。

**本轮未对以上 9 个失败做任何代码或测试改动；未更新 golden；未动 `install-hooks.sh`。**
D1/D2 按已批准方向另行独立实施；实施的 D2 不应把这 9 个失败算到 D2 头上。
