# Cellrix/live-agent 小单验收：续聊与会话恢复统一锚定 `period_id`（2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`
- **执行 owner**：db-agent；**独立验收 / 合并 / 归档**：lead
- **交付**：`567e416448fe005544ce3c83f181c4cc6462c500`（基线 `Cellrix rs@3148752`）；**fast-forward 合入 `Cellrix rs@567e416`**。分支 `db-agent/live-agent-period-anchor` 保留；临时 worktree 已移除。
- **依据**：[Cellrix 跨仓小单交接单](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-cellrix-live-agent-period-anchor-2026-12-30.md)、Foundation 2.5 验收记录与 GM 复核决定。
- **本轮结果**：关闭 Foundation 2.5 验收记录中 `/v1/sessions` / live-agent `resume_session` 的消费端恢复缺口。`weather` 等工具不在本单范围；Anaphase 默认 runtime、旧 `run_cycle`/`pipeline` 状态未改变。

## 结论

`Cellrix/live-agent` 现在对直接 chat 续聊与会话列表恢复**统一以 `/v1/chat` 响应/`/v1/sessions` 条目的 `period_id` 为唯一锚点**；`/v1/chat` 入参字段名仍是 `job_id`，值传 `period_id`。`job_id` 摘要与 `replay_job_id` 不再作为 anchor；缺失 `period_id` 时具名失败，不静默回退到可能歧义的摘要。

## 交付内容

- 文件：`live-agent/src/main.rs`、`live-agent/tests/period_anchor_recovery.rs`（新增 4 个真实二进制集成测试）以及两处既有 mock 契约字段补全。
- 直接 chat：删除 `job_of`，新增只读非空 `period_id` 的 `period_of`；成功响应把 `period_id` 写入下一轮锚点；缺失时清空锚点并返回具名错误，不读 `job_id`/`replay_job_id`。
- 会话恢复：`fetch_session_jobs` 返回 `period_id` 而非 `job_id`；`resume_session` 使用该 `period_id`，缺失时返回具名 `ActionResponse::Failure`，越界/列表失败沿用既有错误文案。
- 既有 SSE 字段解析（`reply`/`model`/`memory`/`tools`/`delta`/`think`）与展示不变；测试 mock 只补了响应必需的 `period_id` 字段。

## 独立验证读数

| 判据 | 结果 | 证据 |
|---|---|---|
| `cargo test -p live-agent`（最终，`567e416`） | **exit 0；10 suites；27 passed / 0 failed / 1 ignored**（忽略项为既有） | [lead 独立日志](assets/cellrix-live-agent-period-anchor-2026-12-30/lead-independent-cargo-test-p-live-agent.txt) |
| 新增集成套件 | **4 passed / 0 failed**（direct legacy/Foundation、重复摘要恢复、缺字段恢复、缺字段 direct chat） | [db-agent 最终日志](assets/cellrix-live-agent-period-anchor-2026-12-30/cellrix_live_agent_test_final.txt) |
| 范围与状态 | 仅 `live-agent` 4 个文件；worktree 干净、主区及其他仓未改 | [db-agent scope/status](assets/cellrix-live-agent-period-anchor-2026-12-30/cellrix_scope_status.txt) |

## 验收要点

- **直接 chat**：响应只给 `job_id`/`replay_job_id`、不给 `period_id` 时，live-agent 失败且下一轮不再带 `job_id`（不回退摘要）；legacy 与 Foundation 两种 SSE 形状下，下一轮请求的 `job_id` 入参都等于上轮 `period_id`。
- **会话恢复**：两条 `/v1/sessions` 条目共享同一 `job_id`、不同 `period_id` 时，选中 index 后请求实际使用目标条目的 `period_id`；报告的 mock 对摘要锚点返回 `409 parent_ambiguous` 且未被触发。
- 既有 `live-agent` 测试全部通过；无新依赖、无外网、无 live/真实凭据。

## 与 ADR-0057 的关系

- lead 已核对本单及现有消费面，并在 `anaphase-helix` 文档提交 `ececf52` 中更新 [ADR-0057](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0057-foundation-chat-contract.md) 与设计说明：
  - Anaphase **CI-144 stdio** 的 `resume_session` 使用 `conversation_id` + `period_id`（`src/main.rs:1350`），不读取 `/v1/chat` 的 `job_id`，不受字段映射影响；
  - `helix-window` 使用响应 `period_id`，不受影响；
  - `Cellrix/live-agent` 已由 `567e416` 统一用 `period_id`，原先的恢复缺口关闭；
  - 统一口径：`period_id` 是跨仓唯一身份/恢复句柄；Foundation `/v1/chat` 的 `job_id` 是直接 chat 兼容别名，`replay_job_id` 是派生摘要。
- **ADR-0057 已激活（2026-12-30）**：lead 验收通过、跨仓消费面对齐已完成；Accountable 已于 2026-12-30 确认转 `Active`（`anaphase-helix rs@56dad94`）。本单不代签；报告原文的 Proposed 为验收当时状态。

## 边界与残留

- 仅改 `Cellrix/live-agent`；未改 Anaphase/Tentacle/Tuck/Mind；未切默认、未归档旧内核。
- 未做 live-agent 与真实 Anaphase/Foundation 服务的进程级 E2E；本单测试为本地 mock `/v1/chat`/`/v1/sessions` + 真实 `live-agent` 二进制。真实服务联调归下一阶段（真实 E2E）。
- 旧 `run_cycle`/`pipeline` 仍未归档；默认仍 legacy。真实 E2E、默认切换和旧内核退役条件不变。

## 证据

归档目录：[assets/cellrix-live-agent-period-anchor-2026-12-30](assets/cellrix-live-agent-period-anchor-2026-12-30/)
- [小单计划](assets/cellrix-live-agent-period-anchor-2026-12-30/PLAN-cellrix-live-agent-period-anchor-2026-12-30.md)、[小单报告](assets/cellrix-live-agent-period-anchor-2026-12-30/REPORT-cellrix-live-agent-period-anchor-2026-12-30.md)
- [最终测试](assets/cellrix-live-agent-period-anchor-2026-12-30/cellrix_live_agent_test_final.txt)、[范围/状态](assets/cellrix-live-agent-period-anchor-2026-12-30/cellrix_scope_status.txt)、[lead 独立测试](assets/cellrix-live-agent-period-anchor-2026-12-30/lead-independent-cargo-test-p-live-agent.txt)

- **验收记录提交**：`helix-mind rs@ab6b55e`（本报告 + 归档证据）。
