# 计划：Cellrix/live-agent 以 period_id 统一续聊/恢复锚点（2026-12-30）

- **依据**：`db-agent-handoff-cellrix-live-agent-period-anchor-2026-12-30.md`、Anaphase `ADR-0057-foundation-chat-contract.md`（Proposed）
- **基线**：`Cellrix rs@3148752`（开工核对 clean；只改 `live-agent/`）
- **交付目录**：`/Users/jason/Doubao/chats/2026-12-30/new-chat`
- **分支/worktree**：`db-agent/live-agent-period-anchor` @ `/Users/jason/Developer/Jasonmilk/.cellrix-live-agent-period-anchor`

## 1. 目标与判据

| # | 目标 | 判据 / 测量命令 | 通过阈值 | 不通过处置 |
|---|---|---|---|---|
| 1 | 直接 chat 下一轮锚点只取响应 `period_id` | 新增本地 mock live-agent 测试：分别回 legacy（`job_id`=摘要、`period_id`=唯一）与 Foundation（`job_id`=唯一、`replay_job_id`=摘要）SSE；断言第 2 轮 `/v1/chat` 请求体 `job_id == period_id` | 两种响应均等于 `period_id`，且不等于摘要 / `replay_job_id` | 修正解析或锚点存储；不得以 `job_id` 回退 |
| 2 | `/v1/sessions` 恢复只用 `period_id` | 本地 mock 两条 entry 共享同一 `job_id` 摘要、不同 `period_id`；`resume_session` 选中目标条目后发消息；断言请求 `job_id == 选中 period_id` | 精确等于所选条目 `period_id`，不因摘要重复误选 / `parent_ambiguous` | 修正 `fetch_session_jobs`/`resume_session`；不得回退摘要 |
| 3 | 缺 `period_id` 具名可读，不静默回退 | 新增负向测试：直接 chat 响应无 `period_id`（即使有 `job_id`）；`/v1/sessions` 条目无 `period_id` 后 `resume_session` | 均返回/产出含 `period_id` 且可读的失败文本；不设置摘要锚点；后续请求无旧的摘要锚点 | 补具名错误；禁止回退 `job_id`/`replay_job_id` |
| 4 | 不变坏现有行为与测试 | `cargo test -p live-agent`；检查既有 mock 响应补 `period_id` 后断言不弱化 | exit 0，0 failed；原有测试全保留；SSE/reply/model/memory/tools/恢复行为不变 | 修复或回退改动；不删断言 |
| 5 | 范围与停止线 | `git diff --name-only` vs baseline；`git status --short`；检查其他仓 clean | 只动 `Cellrix/live-agent/**`；其他仓无改动；不 push/不合并；交付后停下 | 越界立即停止并报告 |

## 2. 实施步骤

1. **建 worktree/分支**：从 `3148752` 建 `db-agent/live-agent-period-anchor`，核对 clean。
2. **改锚点解析**（`live-agent/src/main.rs`）：
   - `job_of` 改为解析顶层 `period_id`（`period_of`），仅用于续聊锚点；保留 `reply_of`/`model_of`/`memory_of`/`tools_of` 等无关解析原样。
   - `answer()`：最终 SSE 响应解析 `period_id`；存在则写入 `job_slot`（下一轮仍用 `/v1/chat` 的 `job_id` 入参传该值）；缺失则写具名错误 `响应缺少 period_id，无法设置唯一续聊锚点（不回退到 job_id 摘要）`，清空锚点并返回失败，不读 `job_id`/`replay_job_id` 作锚点。仅 SSE 路径（未引入 JSON 兼容分支）。
   - `fetch_session_jobs()`：从 `/v1/sessions` 取 `(Option<period_id>, preview)`，不再把 `job_id` 当恢复句柄；`job_id` 显示逻辑 `fetch_sessions` 保持。`resume_session()`：条目缺失 `period_id` 时返回具名可读 Failure（不回退摘要）；有则设置 `job_slot = Some(period_id)`，日志/成功文案使用 period 锚点。
3. **测试**：
   - 新增 `live-agent/tests/period_anchor_recovery.rs`（复用 stdlib TCP mock + `StdioTransport` 模式）：覆盖 legacy/Foundation 直接 chat 锚点一致、共享摘要的两条 sessions 恢复选择正确 `period_id`、重复输入不误选/不 `parent_ambiguous`、缺 `period_id` 直接 chat 与恢复的具名失败、失败后请求不携带摘要锚点。
   - 更新既有 mock `/v1/chat` SSE 响应补合同字段 `period_id`（`degraded_upstream_escalates.rs`、`a_plan_stream...`、`tools_payload_failures_are_named.rs` 等使用 `/v1/chat` 的本地替身），保留所有断言与既有 system 提示计数。
4. **验证与证据**：
   - `cargo test -p live-agent` 原始输出存 `evidence/cellrix_live_agent_test.txt`（含 exit code/通过数）。
   - 记录 `git diff --name-only`、`git status --short`、其他仓 `git status --short` 到 `evidence/cellrix_scope_status.txt`。
   - 写 `REPORT-cellrix-live-agent-period-anchor-2026-12-30.md` 并 `present_files` 交付；不 push/不合并，交付后停下等 lead。

## 3. 硬边界与停止线

- 只改 `Cellrix/live-agent`；不改 Anaphase/Tentacle/Tuck/Mind；不改服务端字段。
- 不引入跨进程状态/第二事实源；不碰 live/真实凭据/付费外网。
- 不 push、不合并；一个 worktree/分支；交付后停下。
- 若发现需要改服务端契约/需新增依赖不可离线完成/既有测试无法仅靠补合同字段保持通过，停下报告。