# 返修交付报告：Foundation 内核重放与 SessionEventStream 脱敏不一致（2026-12-30）

## 结论

已在同一分支 `db-agent/foundation-kernel-runtime` 修复并提交：`3c06c758ba68b61a70e6f95eaf4a35cef35cc83f`（父提交 `ffe546b`）。Kernel 现在在进入状态机前，用与 `SessionEventStream::emit` **完全相同的** `Redaction::apply_value` 做 canonical 化；live 状态、digest、checkpoint、`TaskReport` 与 `Kernel::replay` 都基于同一份脱敏后的表示。日志仍走既有 `SessionEventStream` 写入并应用基础脱敏，没有绕过 redaction，也没有把原文写盘。

最终验证（均在工作树提交后运行）：

- `cargo test --all-targets`：**exit 0，626 passed / 0 failed / 11 ignored**（11 个为既有手动 live 测试）。
- `python3 ci/check_line_budget.py --root .`：**exit 0，`PASS ratchet held`**。
- 新增回归专项：`kernel_foundation` **7/7 passed**；`foundation_vertical_slice` **5/5 passed**。
- worktree 干净；其他三仓未改动且保持干净；未 push、未合并回 `rs`。

## 根因与修复

**根因**：此前 `SessionEventStream::emit` 在落盘前递归执行 `Redaction`，但 Kernel 在内存折叠、digest/checkpoint、`TaskReport` 和写入日志前都使用未脱敏的原始 `KernelEvent`。因此 live state 是原文，日志中的 `data.kernel.event` 是脱敏文本，`Kernel::replay` 读到脱敏版本后状态不同，到 `job_started` checkpoint 即可能返回 `KernelError::CheckpointMismatch`。

**修复内容**：

1. `src/trace.rs`：新增 `Redaction::apply_value(&self, Value) -> Value`，作为递归脱敏的唯一实现；`SessionEventStream::emit` 改为调用它，原私有 `redact_value` 删除，基础模式与既有 redaction 行为保持不变。
2. `src/kernel/journal.rs`：新增 `SessionJournal::canonicalize_event(&self, &KernelEvent)`，用该 journal 持有的同一 `Redaction` 对事件 JSON 递归脱敏后再反序列化回 `KernelEvent`；序列化/反序列化失败返回具名 `KernelError::CanonicalizationFailed`。
3. `src/kernel/engine.rs`：`Kernel::commit` 顺序改为 `canonicalize_event → 状态克隆校验 apply_event → journal.append → 采纳新状态`；非法迁移仍不追加任何行。
4. 日志仍由 `SessionEventStream::emit` 应用同一 `apply_value` 后写入；canonical 化覆盖 input、reply、plan args/tool、EvidenceRecord、LedgerRecord、memory/degraded、failure_reason 等所有 `KernelEvent` 字符串字段。
5. `TaskReport` 继续从 `kernel.state()` 读取，因此 `reply`、`failure_reason`、`memory_degraded` 等与日志一致，均为脱敏后的 canonical 内容；`TaskReport.reply` 中凭据形态显示为 `[REDACTED]`，不提供未脱敏回显旁路。

## 新增/保留的回归测试

新增在 `tests/kernel_foundation.rs`：

- `redacted_input_replays_with_matching_state_and_checkpoints`：使用真实 `Redaction::new(vec![])`，输入 `"please explain Bearer supersecret123"`，执行 `create → start → checkpoint("job_started") → open_replay → Kernel::replay`；断言 replay 成功、replay 与 live state/digest/checkpoints 一致、日志不含 `supersecret123` 且含 `[REDACTED]`。
- `redacted_reply_and_evidence_replay_with_matching_state_and_checkpoints`：使用基础模式加额外 literal `corp-secret-`，在 plan args、工具 EvidenceRecord.data、reply 中放入脱敏形态；执行完整完成链路并 replay，断言 checkpoint/replay 通过、日志不含任何原始 secret、live 与 replay 状态/digest/checkpoints 一致且内容为 canonical 脱敏文本。

新增在 `tests/foundation_vertical_slice.rs`：

- `vertical_slice_revalidates_redacted_task_with_replayable_report`：Runtime 真实适配器 + 本地受控 mock，输入含 `Bearer supersecret123`、答复含 `Bearer replysecret`；断言 `TaskReport.reply` 为 `The answer is 14 with [REDACTED].`、日志无明文、replay 与报告 checkpoints 一致。

既有 `tests/kernel_foundation.rs` 中的 replay/tamper/invalid/malformed/unsupported-schema 用例与断言保持原样，未删弱。

**红→绿读数**：

- 修复前运行新增测试（仅 `kernel_foundation`，旧代码）：`rework_red_kernel_tests_01.txt` 记录 **5 passed / 2 failed / exit 101**；两个新用例分别因 live state 保留原文、plan args 未 canonical 化而失败。
- 修复后（最终提交）：`kernel_foundation` **7 passed / 0 failed / exit 0**；`foundation_vertical_slice` **5 passed / 0 failed / exit 0**。

## 文档口径更新

`docs/design/FOUNDATION-kernel-runtime-2026-12-30.md` 已更新：

- **Canonical/脱敏语义**：Kernel/Journal 边界用与 `SessionEventStream::emit` 相同的 `Redaction::apply_value` 脱敏事件；live state/digest/checkpoint/`TaskReport`/replay 只使用 canonical 表示；`Redaction::new(vec![])` 仍启用基础模式，日志与状态中的凭据形态为 `[REDACTED]`，原文不落盘；用户可见 `TaskReport.reply` 也取 canonical 脱敏内容，优先不泄露秘密，不提供未脱敏回显旁路。
- **checkpoint 口径**：checkpoint 是 `sha256(canonical business state)` 的**一致性校验**，不是防恶意重写的 tamper-evidence；当前没有外部锚/签名，能同时改写同一日志内状态与 checkpoint 的人可以构造内部一致的新历史。本单没有为此新造安全层，只改说明。

## 预算与自证

- 预算登记（已 commit）：
  - `src/kernel/state.rs` seed 481→482；`src/kernel/journal.rs` seed 261→270；`src/kernel/engine.rs` seed 166→167；
  - 新增 `src/trace.rs` `[[fix_window]]` cap 18（实测 261→279）；
  - `src/` `[[split_window]]` allowance 1454→1465（返修 net +11：trace +18、types_and_stream -18、kernel 3 文件 +11）；
  - `ci/ratchet.gen.toml` 未手改、未 broad re-base；8 个过期 waiver 与 308 个长行 advisory 为既有状态。
- 四仓/工作树最终状态（`rework_final_repo_status.txt`）：
  - `helix-mind rs@a570fba` 干净；
  - `anaphase-helix` 主仓 `rs@325246f` 干净；
  - `helix-tentacle rs@afc3ebd` 干净；
  - `Tuck rs@b2389ce` 干净；
  - worktree `db-agent/foundation-kernel-runtime @ 3c06c758ba68b61a70e6f95eaf4a35cef35cc83f`，`git status --short` 为空。

### 原始日志（`.foundation-kernel-runtime/evidence/`，项目目录有副本）

| 日志 | 内容 |
|---|---|
| `rework_red_kernel_tests_01.txt` | 修复前新回归测试：5 passed / 2 failed，exit 101 |
| `rework_kernel_tests_final.txt` | 修复后 `kernel_foundation`：7 passed，exit 0 |
| `rework_vertical_tests_final.txt` | 修复后 `foundation_vertical_slice`：5 passed，exit 0 |
| `rework_cargo_test_all_targets_final.txt` | 全量 `cargo test --all-targets`：626 passed / 0 failed / 11 ignored，exit 0 |
| `rework_line_budget_final.txt` | `python3 ci/check_line_budget.py --root .`：exit 0 / PASS ratchet held |
| `rework_final_repo_status.txt` | 四仓与 worktree 最终 HEAD/分支/status |

## 边界确认

本次只修改 Anaphase 的 kernel/journal/redaction 边界与回归测试、设计文档和预算登记；未改旧 `run_cycle`/`pipeline`，未接 Tuck/FlowModus/live，未实现 SD-03/SD-05，未扩自动续跑/UI，未改其他仓，未 push/合并。交付后停在当前分支，等 lead 复核。