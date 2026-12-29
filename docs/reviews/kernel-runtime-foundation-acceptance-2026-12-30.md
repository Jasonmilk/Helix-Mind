# Kernel + Runtime 地基验收（Foundation 第 1 单，2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（验收通过、已合入；**新地基路径尚未接入生产主路径**）
- **执行 owner**：db-agent；**独立验收 / 返修判定 / 归档**：lead
- **交付**：`ffe546b`（Kernel+Runtime 第一切片）+ `3c06c75`（脱敏/重放返修），基线 `anaphase-helix rs@325246f`；**fast-forward 合入 `anaphase-helix rs@3c06c75`**。分支 `db-agent/foundation-kernel-runtime` 保留；worktree 已移除。
- **依据**：Accountable 2026-12-30 的方向——先地基后安全；内核、runtime、解耦与归属清晰优先。SD-03/SD-05 本单不实现，仍 OPEN。
- **未 push**；`helix-mind`、`helix-tentacle`、`Tuck` 源码未改动。
- **验收记录提交**：`helix-mind rs@562ec5a`（本报告 + 归档的交付报告、返修报告与证据）；其后仅一个回填本行的元数据提交。

## 交付内容（实际合入）

- **文件**：19 个改动（`ffe546b` + `3c06c75`，含返修）；新增 `src/kernel/{mod,state,journal,engine}.rs`、`src/runtime/{mod,action,prompt}.rs`、`src/bin/foundation_run.rs`、3 个验证测试文件、实施计划、设计说明与返修计划；修改 `src/lib.rs`、`src/trace.rs`、`src/session_events/types_and_stream.rs` 与行预算登记。
- **Kernel**：Job/Step 状态流转、状态迁移校验、SHA-256 checkpoint、时钟与唤醒、证据/账本持有、事件折叠与重放；不依赖 adapters、网络、LLM、UI。
- **Runtime**：真实适配器纵向链路——`MemoryAdapter`（Helix-Mind）、`ReasoningAdapter`（HTTP）、`ActionPort → GrpcTentacleAdapter`（所有“做”）；运行事实只通过 `SessionJournal` 写入既有 `SessionEventStream`，没有第二套 store/证据/账本。
- **归属**：Anaphase 拥有工作态与运行事实；Helix-Mind 拥有记忆；Tentacle 拥有执行；Tuck/FlowModus/Cellrix 本切片未接入（报告已明确不宣称）。设计说明与实施计划见 [`docs/design/FOUNDATION-kernel-runtime-2026-12-30.md`](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/design/FOUNDATION-kernel-runtime-2026-12-30.md) 与 [`docs/PLAN-kernel-runtime-foundation-2026-12-30.md`](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/PLAN-kernel-runtime-foundation-2026-12-30.md)。

## 独立验证（lead）

| 项 | 结果 |
|---|---|
| `cargo test --all-targets`（最终树） | **exit 0；626 passed / 0 failed / 11 ignored**（60 个 test suite）；与 db-agent 报告一致 |
| `kernel_foundation` / `foundation_vertical_slice` / `foundation_ownership_guard` | **7 / 5 / 3 passed**，0 failed |
| `python3 ci/check_line_budget.py --root .` | **exit 0 / PASS ratchet held**（8 个既有过期 waiver、308 条长行 advisory 为既有状态） |
| 基线/收尾 | 四仓与 worktree 干净；`anaphase-helix rs@3c06c75`，其他三仓未动；未 push |
| 产物归档 | 报告、返修报告与全部原始 `.txt` 日志在 [assets/kernel-runtime-foundation-2026-12-30](assets/kernel-runtime-foundation-2026-12-30/)；lead 独立日志亦已保存 |

## 验收中发现并修复的阻塞问题

Lead 在初版 `ffe546b` 上发现：`Kernel` 用原文计算状态/摘要，而 `SessionEventStream::emit` 会把 `data.kernel` 递归脱敏后写盘；任何含 `Bearer …`、`sk-…`、`api_key=` 等模式的 input/reply/args/evidence 都会使重放状态与 live 状态不一致，首个 checkpoint 即报 `CheckpointMismatch`。

- Lead 用临时探针复现：input `please explain Bearer supersecret123` → `job_started` checkpoint → 重放失败；探针未纳入提交。
- db-agent 返修 `3c06c75`：将递归脱敏收口为 `Redaction::apply_value`；`Kernel::commit` 在状态校验/摘要/写盘之前把事件 canonical 化；日志仍经既有 `SessionEventStream` 脱敏。新增 input/reply/证据/额外 literal 回归。
- Lead 复验：原探针现通过且日志无明文 secret；全量 626 passed、行预算 PASS。**验收通过**。

## 记录口径与剩余事项

- **预算**：`FOUNDATION-KR-01` pit、8 个 `[[seed]]`、`src/lib.rs` fix window、`src/trace.rs` fix window（+18）与 `src/` split_window（1465，due **2027-06-30**）已登记并 PASS；`ci/ratchet.gen.toml` 未手改。预算归属仍由 lead 管理。
- **旧路径尚未迁移**：`run_cycle` / `pipeline` 仍是现有 HTTP/stdio 主路径；新 Runtime 是独立切片，旧 period 无 `data.kernel` 时 `Kernel::replay` 返回 `MissingKernelPayload`。这是已知的过渡分叉，未假装已统一。
- **未接线**：新 Runtime 未接 Tuck 安全门、FlowModus 路由、Cellrix；`HITLApprover` 只是既有高危调用前置拦截，不宣称为完整安全边界；SD-03（权限强制）与 SD-05（Critical 共识）保持 **OPEN**。
- **checkpoint 口径**：同一份日志内的状态一致性校验，不是防恶意重写的 tamper-evidence（无外部锚/签名）；设计文档已改正。
- **未验证**：live/真实服务、真实凭据、端到端生产路径；旧路径迁移与 Tuck/FlowModus 接线为下一步工作。
- **下一步建议**：把旧 `run_cycle`/`pipeline` 主路径迁到这套 Kernel/Runtime（或明确退役计划），并把既有 Tuck 安全门/FlowModus 边界作为适配器端口接回；在此之前它只是已验证的地基切片，不是生产运行时替换。

## 证据

- 交付报告（归档）：[REPORT-kernel-runtime-foundation-2026-12-30.md](assets/kernel-runtime-foundation-2026-12-30/REPORT-kernel-runtime-foundation-2026-12-30.md)
- 返修报告（归档）：[REPORT-foundation-replay-redaction-rework-2026-12-30.md](assets/kernel-runtime-foundation-2026-12-30/REPORT-foundation-replay-redaction-rework-2026-12-30.md)
- Lead 独立全量测试：[lead-independent-cargo-test-all-targets-final.txt](assets/kernel-runtime-foundation-2026-12-30/lead-independent-cargo-test-all-targets-final.txt)
- Lead 独立行预算：[lead-independent-line-budget.txt](assets/kernel-runtime-foundation-2026-12-30/lead-independent-line-budget.txt)
- db-agent 原始红→绿日志与其余证据：同目录（39 份 `.txt`）。
