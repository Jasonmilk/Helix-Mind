# Helix Kernel + Runtime 地基交付报告（2026-12-30）

## 结论

Anaphase 的 Kernel + Runtime 地基已落在独立 worktree 分支 `db-agent/foundation-kernel-runtime`，提交 `ffe546ba5487ac82ca4eaa598f2add8c9f05a93f`（基线 `anaphase-helix rs@325246f`）。Kernel 只做确定性状态/事件/checkpoint/重放/时钟唤醒，Runtime 用真实适配器把一条任务纵向跑通；运行事实继续只写已有 `SessionEventStream`，没有第二套 store、第二套证据或账本。

最终全量测试 `cargo test --all-targets`：**623 passed / 0 failed / 11 ignored（既有手动 live 测试）**，exit 0。线预算检查 `PASS ratchet held`，exit 0。未 push、未合并回 `rs`，其他三仓未改动且保持干净。

## 工作位置与四仓自证

- 工作树：`/Users/jason/Developer/Jasonmilk/.foundation-kernel-runtime/anaphase-helix`
- 分支：`db-agent/foundation-kernel-runtime`
- 提交：`ffe546b`（完整 `ffe546ba5487ac82ca4eaa598f2add8c9f05a93f`，父提交 `325246f`）
- 证据目录：`/Users/jason/Developer/Jasonmilk/.foundation-kernel-runtime/evidence/`
- 原始四仓状态：`evidence/final_repo_status.txt`

| 仓库 | 基线 commit | 当前分支 | 最终 `git status --short` |
|---|---|---|---|
| helix-mind | `a570fba` | `rs` | 空（干净） |
| anaphase-helix（主仓） | `325246f` | `rs` | 空（干净） |
| helix-tentacle | `afc3ebd` | `rs` | 空（干净） |
| Tuck | `b2389ce` | `rs` | 空（干净） |
| anaphase-helix（worktree） | 基于 `325246f`，提交 `ffe546b` | `db-agent/foundation-kernel-runtime` | 空（干净） |

说明：worktree 位于 `.foundation-kernel-runtime/` 隐藏目录下，既有 `tests/security_gate.rs` 会按 `CARGO_MANIFEST_DIR/..` 找同级生态仓。为不改测试断言，只在 worktree 父目录创建了指向真实同级仓的只读符号链接（`helix-mind`、`Cellrix`、`Tuck`、`FlowModus`、`helix-tentacle` 等）；未修改其他仓任何文件，随后全量测试通过。相关日志：`evidence/cargo_test_security_gate_worktree_fix.txt`。

## 计划与一页说明

- 实施计划（先计划后推进）：`docs/PLAN-kernel-runtime-foundation-2026-12-30.md`（已在同一提交）
- 一页地基/归属/依赖说明：`docs/design/FOUNDATION-kernel-runtime-2026-12-30.md`（已在同一提交）
- 本报告在项目目录另存一份，关键原始日志副本在项目目录 `evidence/`。

## 架构、归属与依赖

```
src/runtime/ (FoundationRuntime + ActionPort)
  ├─ MemoryAdapter     ──▶ 仅 GrpcMindAdapter（Helix-Mind）
  ├─ ReasoningAdapter  ──▶ 仅 HttpReasoningAdapter（测试用本地 HTTP 替身）
  ├─ ActionPort        ──▶ TentacleAction ──▶ GrpcTentacleAdapter::execute_tool_with_labels
  └─ SessionJournal    ──▶ 已有 SessionEventStream / read_period（唯一事实源）

src/kernel/ (Kernel / JobState / SessionJournal)
  └─ 只依赖 serde、sha2、现有 Clock / Call / EvidenceRecord / LedgerRecord
     不依赖 adapters、run_cycle、pipeline、tonic、reqwest、axum、tokio、LLM、UI
```

- **单一事实源**：继续使用 `<session_events_dir>/<period_id>.events.jsonl`；每行保留既有 `EventType` 与摘要，并在 `data.kernel = {schema: 1, event: {...}}` 承载强类型内核负载。`Kernel::replay` 只认这份负载；缺负载、schema 不支持、seq 断裂、时间非单调、行时间与事件时间不一致、checkpoint 哈希不符均返回具名 `KernelError`。
- **归属**：Kernel 拥有 Job/Step 状态、状态迁移校验、状态 SHA-256 checkpoint、唤醒到期判定、证据/账本记录持有与重放；Runtime 拥有任务编排、Prompt、调用契约、生成 `TaskReport`；Anaphase 拥有工作态与运行事实；Helix-Mind 拥有记忆，只经 `MemoryAdapter::query` 读；Tentacle 拥有实际执行，所有“做”经 `ActionPort`；Tuck/FlowModus/Cellrix 边界不在本切片中越权实现，也未宣称为已接入或已强制。
- **复用而非重造**：证据复用现有 `EvidenceRecord`，判定复用 `LedgerRecord`/`CheckReport`/`exec_ok`；未新建并行事件、证据或账本存储。Runtime 不直接写事件文件，不缓存第二份工作状态。

## Runtime 纵向链路

`FoundationRuntime::run_task` 路径：确定性 `derive_job_id(input)` → `try_allocate_period_id` → `SessionJournal::create` → `Kernel::start` 与 `job_started` checkpoint → `MemoryAdapter::query`（失败记 `MemoryObservation.degraded`，不伪造记忆）→ `ReasoningAdapter::reason` → 计划解析 → 逐 step：先 `HITLApprover::is_high_risk_call`（命中即 `Blocked`/`LedgerRecord::blocked`，不调用 Tentacle），否则 `start_step` → `ActionPort::execute`（携带 `trace_id`、身份标签、`seen_entropy_bloom`）→ `EvidenceRecord` + `finish_step` + checkpoint → 最终答复 → 每证据 `exec_ok` 与答复检查汇总为 `LedgerRecord::met/unmet` → `complete/fail`。

失败均具名落盘：坏计划/空答复/结构化 tool request 拒绝；工具 `ok=false` 落 `Unmet`；传输错误落 `ExecutionFailed`；高危拦截落 `Blocked`；Kernel 非法迁移先在状态克隆上校验，拒绝时不追加任何行。

## 架构到代码提交的对应关系

| 架构责任 | 文件 | 提交 |
|---|---|---|
| 内核状态机、事件、checkpoint 摘要、错误 | `src/kernel/state.rs`、`src/kernel/mod.rs` | `ffe546b` |
| 复用 `SessionEventStream` 的日志适配与重放 | `src/kernel/journal.rs` | `ffe546b` |
| `Kernel` 命令、重放、时钟唤醒 | `src/kernel/engine.rs` | `ffe546b` |
| 真实回路编排、证据/账本/任务报告 | `src/runtime/mod.rs` | `ffe546b` |
| Tentacle 行动端口边界 | `src/runtime/action.rs` | `ffe546b` |
| Prompt 与计划/最终答复校验 | `src/runtime/prompt.rs` | `ffe546b` |
| 真实 CLI 入口，装配既有 gRPC/HTTP 适配器 | `src/bin/foundation_run.rs` | `ffe546b` |
| 导出 kernel/runtime 模块 | `src/lib.rs` | `ffe546b` |
| Kernel 测试（重放/篡改/非法迁移/坏 payload） | `tests/kernel_foundation.rs` | `ffe546b` |
| 纵向切片测试（含真实 CLI 二进制与本地 mock） | `tests/foundation_vertical_slice.rs` | `ffe546b` |
| 归属与依赖方向守卫 | `tests/foundation_ownership_guard.rs` | `ffe546b` |
| 行预算登记（pit/seeds/split_window） | `ci/baseline.toml`、`ci/pits.toml` | `ffe546b` |
| 计划与一页说明 | `docs/PLAN-...md`、`docs/design/FOUNDATION-...md` | `ffe546b` |

提交统计：16 files changed, 2438 insertions(+), 3 deletions(-)。

## 测试、命令与原始日志

| 项 | 命令（在 worktree 内） | 结果 | 原始日志 |
|---|---|---|---|
| 全量测试 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH CARGO_NET_OFFLINE=true cargo test --all-targets` | exit 0；623 passed / 0 failed / 11 ignored | `.foundation-kernel-runtime/evidence/cargo_test_all_targets_03.txt` |
| Kernel 测试 | `... cargo test --test kernel_foundation` | exit 0；5/5 passed | `evidence/cargo_test_kernel_02.txt` |
| 纵向切片 | `... cargo test --test foundation_vertical_slice` | exit 0；4/4 passed | `evidence/cargo_test_vertical_02.txt` |
| 归属守卫 | `... cargo test --test foundation_ownership_guard` | exit 0；3/3 passed | `evidence/cargo_test_ownership_02.txt` |
| 线预算 | `python3 ci/check_line_budget.py --root .` | exit 0；PASS ratchet held | `evidence/line_budget_04.txt` |
| 四仓状态 | 见 `final_repo_status.txt` | 全部干净 | `evidence/final_repo_status.txt` |

- 全量 11 个 ignored 是仓库既有手动 live 测试（如 `ci144_live`、`tentacle_live`、`knowledge_seed`、`plugin_live` 等），本单未运行 live 服务。
- 首次全量运行的唯一失败是 worktree 隐藏目录缺少同级生态仓导致的既有 `security_gate` 路径假设；通过上述只读符号链接修复后复跑全量通过，未削弱任何旧断言。历史失败日志保留在 `evidence/cargo_test_all_targets_01.txt`，不覆盖。

### 真实运行 vs 测试替身（诚实声明）

- **真实代码路径**：`foundation_run` 二进制、`GrpcMindAdapter`（gRPC）、`HttpReasoningAdapter`（HTTP）、`GrpcTentacleAdapter` 与 `TentacleAction`（gRPC）、`SessionEventStream` 落盘、`Kernel::replay`。
- **受控替身（非 live）**：集成测试在 `127.0.0.1` 启动的 Mock Mind gRPC、Mock Tentacle gRPC、Mock HTTP 推理服务；没有连接真实 Helix-Mind/Tentacle/LLM/Tuck/Cellrix/FlowModus，没有使用真实凭据。没有把测试替身写成 live 运行。

## 解耦/归属的具体动作

- 固定 Kernel → 无网络/无 LLM/无 UI/无 adapters 依赖；固定 Runtime → 只通过 `MemoryAdapter`/`ReasoningAdapter`/`ActionPort`/`SessionJournal` 契约访问外部能力；固定所有“做”从 `ActionPort` 进入 Tentacle 适配器，不绕过到别处执行；固定运行事实只写已有 `SessionEventStream`。
- 保留旧路径：`run_cycle` / `pipeline` 原样保留，仍是现有 HTTP/stdio 主路径旧实现；本切片是新地基路径，未把旧路径迁到 Kernel。旧 period 没有 `data.kernel` 负载时，`Kernel::replay` 会返回 `MissingKernelPayload`；这是未解决的分叉，交回 lead 决策，不假装已统一。
- 未改 `ToolAdapter` 现有契约，未改其他仓、未改旧测试断言。

## 未验证 / 风险 / 待办

1. **没有 live 端到端验证**：未连接真实 Helix-Mind、Tentacle、推理服务、Tuck 或 FlowModus；实际服务兼容性、延迟和凭据路径留待 lead 验收环境验证。
2. **安全仍 OPEN**：不实现 SD-03（权限强制/CallerVerify/OS 沙箱）、不做 SD-05；`HITLApprover` 只是高危调用前置拦截，不宣称为完整权限系统或安全沙箱。SD-03/SD-05 保持 OPEN。
3. **旧路径未迁移**：`run_cycle`/`pipeline` 仍存在且不写 `data.kernel`；两套路径的收敛是下一阶段工作，不将旧 period 宣称为可被新 Kernel 重放。
4. **行预算**：新增 8 个 `src/` 文件共 1452 NOCL，`src/lib.rs` 41→43（+2），已登记 `FOUNDATION-KR-01` pit、8 个 `[[seed]]`、`src/` `split_window` allowance 1454（due 2027-06-30）；未手改 `ci/ratchet.gen.toml`、未 broad re-base，预算最终归 lead 处理。检查器报告的 8 个过期 waiver 与 308 个长行 advisory 均为既有仓库状态。
5. **范围限制**：不实现自动续跑、多 worker 抢占、OS 沙箱、新 UI/甘特图、SD-03/SD-05；未 push、未合并回 `rs`，等待 lead 验收。

## 下一步建议（交 lead 决策）

- 先验收本分支的归属边界与受控纵向切片；若认可，下一步再把旧 `run_cycle`/`pipeline` 逐步接到 Kernel/Runtime 或明确其退役计划，避免长期双轨。
- 在 live 环境验证真实 Mind/Tentacle 推理契约与失败降级字段，再讨论 SD-03 权限强制与 SD-05 的独立实施单元。