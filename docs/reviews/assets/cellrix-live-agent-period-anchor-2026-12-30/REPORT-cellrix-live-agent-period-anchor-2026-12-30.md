# Cellrix/live-agent 小单报告：续聊与会话恢复统一锚定 `period_id`（2026-12-30）

结论：**完成。** 仅修改 `Cellrix/live-agent`，本地分支 `db-agent/live-agent-period-anchor` 提交 `567e416448fe005544ce3c83f181c4cc6462c500`（基线 `3148752`，worktree `/Users/jason/Developer/Jasonmilk/.cellrix-live-agent-period-anchor`），worktree 干净，未 push、未合并；`cargo test -p live-agent` exit 0，**27 passed / 1 ignored / 0 failed**。`anaphase-helix`、`helix-tentacle`、`Tuck`、`helix-mind` 均未改。

计划文件：`/Users/jason/Doubao/chats/2026-12-30/new-chat/PLAN-cellrix-live-agent-period-anchor-2026-12-30.md`

## 1. 实现内容

### 1.1 直接 chat 续聊

- `live-agent/src/main.rs` 删除原 `job_of`；新增 `period_of(line)` 只解析 SSE `data:` 顶层非空 `period_id`，不读取 `job_id` / `replay_job_id` 作为续聊锚点；`reply_of`/`model_of`/`memory_of`/`tools_of`/`delta`/`think` 等无关解析保持原样。
- `answer()` 内以局部 `period: Option<String>` 收集本轮锚点；SSE 与工具事件处理完后：
  - 若拿到 `period_id`，写入 `job_slot`。下一轮 `POST /v1/chat` 请求体仍使用 `"job_id": prev_job` 入参字段，但值是该 `period_id`（legacy 与 Foundation 响应一致）。
  - 若缺失/为空，清空 `job_slot` 并返回具名失败：`响应缺少 period_id，无法设置唯一续聊锚点（不回退到 job_id 摘要）`；不静默回退到 `job_id` 摘要，也不读 `replay_job_id`。
- 未新增 JSON 非 SSE 兼容分支；当前仍走既有 SSE 路径。

### 1.2 会话列表恢复

- `fetch_session_jobs` 返回类型改为 `Option<Vec<(Option<String>, String)>>`：从 `/v1/sessions` 每条只取 `period_id`（缺失/空记为 `None`）与 preview 前 20 字符；不再把 `job_id` 摘要当恢复句柄。
- `resume_session`：
  - 条目有 `period_id` → `job_slot = Some(period)`，日志 `继续会话: period=...`，成功提示 `继续会话 {period}`。
  - 条目缺 `period_id` → 返回 `ActionResponse::Failure { error: "第 {idx} 条会话缺少 period_id，无法恢复（不回退到 job_id 摘要）", recoverable: true }`，不发起 `/v1/chat`。
  - 越界/列表取不到沿用原 `resume_error` 文案；`fetch_sessions` 侧栏展示字段保持原样。
- 内联单元测试新增 `period_anchor_is_period_id_only`（legacy/Foundation/缺字段/空字符串四类）。

### 1.3 测试与夹具

- 新增 `live-agent/tests/period_anchor_recovery.rs`（stdlib TCP mock + `StdioTransport` 启动真实 `live-agent` 二进制），含 4 个集成测试：
  1. `direct_chat_anchors_next_turn_on_period_id_for_both_runtimes`：legacy 与 Foundation 两种 SSE 形状下，第 2 轮请求 `job_id` 入参均等于上轮 `period_id`，且不等于摘要/`replay_job_id`。
  2. `resume_uses_selected_period_id_when_two_periods_share_a_job_digest`：两条会话共享 `job_id` 摘要、不同 `period_id`；选中 index 1 后请求 `job_id` 为该条 `period_id`；连续两轮锚点递进；mock 对摘要锚点返回 409 `parent_ambiguous` 且断言未触发。
  3. `resume_without_period_id_is_named_failure_not_digest_fallback`：缺 `period_id` 恢复返回具名 Failure（含 `period_id` 与 `不回退`），无 `/v1/chat` 请求。
  4. `direct_chat_without_period_id_is_named_failure_and_never_uses_digest_anchor`：chat 响应仅有 `job_id`/`replay_job_id` 而无 `period_id` 时具名失败并清空锚点，下一轮请求不带 `job_id`。
- 既有本地 mock 测试补契约字段（保留原断言强度）：
  - `live-agent/tests/degraded_upstream_escalates.rs` 三处 SSE final frame 增加 `period_id`：`p-degraded-001`、`p-plan-001`、`p-answer-001`。
  - `live-agent/tests/tools_payload_failures_are_named.rs` final reply 增加 `"period_id":"p-tools-001"`。

## 2. 验证读数与原始证据

| 项 | 命令 | 结果 | 原始日志 |
|---|---|---|---|
| live-agent 全测试 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH CARGO_NET_OFFLINE=true cargo test -p live-agent` | **exit 0；27 passed / 1 ignored / 0 failed**（提交后复跑同结果） | `/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/cellrix_live_agent_test_final.txt`；首轮完整日志 `evidence/cellrix_live_agent_test.txt`；中间日志 `evidence/cellrix_live_agent_test_try1.txt` |
| 范围/状态 | `git diff --name-only`、`git status --short`、各仓 `rev-parse`/`status` | 仅 `live-agent` 4 个文件；其他仓干净 | `/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/cellrix_scope_status.txt` |
| 提交 | `git log -1`、`git status --short` | `567e416 fix(live-agent): anchor continuation and resume on period_id`；worktree 干净 | 见本报告第 1 节与上方状态证据 |

通过数分布：unittests 7；`bridge_roundtrip` 0 passed/1 ignored（既有忽略）；`cold_start` 2；`degraded_upstream_escalates` 2；fixture 1；`period_anchor_recovery` 4；`real_chain` 1；sessions 5；`tools_payload_failures_are_named` 2；`upstream_shape` 3。

提交信息及 hook 输出：`fix(live-agent): anchor continuation and resume on period_id`；提交时钩子输出 `anaphase 行预算：FAIL 清单 ⊆ 已登记（空），无新增`。

## 3. 范围与停止线核对

- 只改 `Cellrix/live-agent`：`live-agent/src/main.rs`、`live-agent/tests/degraded_upstream_escalates.rs`、`live-agent/tests/tools_payload_failures_are_named.rs`、新增 `live-agent/tests/period_anchor_recovery.rs`（4 files changed，358 insertions，24 deletions）。
- 未改 `Cellrix` 主工作区（仍干净 @`3148752`）；未改 `anaphase-helix`、`helix-tentacle`、`Tuck`、`helix-mind`。
- 未 push、未合并、未切默认；未引入新依赖、未访问 live/真实凭据/付费外网（测试全部本地 mock/临时目录/真实本地二进制）。
- 遵循 handoff 的 `period_id` 唯一锚点语义：Foundation 下 `/v1/chat` 的 `job_id` 已是 period_id，legacy 下 `job_id` 仍是摘要但 `period_id` 才是恢复锚点；本单不做 Anaphase 侧变更。

## 4. 只读基线说明与未验证项

- `helix-mind` 实际干净 HEAD 为 `421c5ae`（handoff 写 `bd76595`，实际是其后代：`321b30b`、`421c5ae` 两个 docs-only 提交，diff 仅 acceptance 文档），本单未改它，按只读背景登记。
- `cargo fmt --check` 未执行：该仓原始基线本身不干净；本单未做无关格式化。
- 未跑真实 Foundation `anaphase-helix` 联调进程（该仓不在本单授权范围）；真实二进制级验证使用 `period_anchor_recovery.rs` 的本地 SSE mock。
- 停在本地分支，等 lead 复核/决定是否合并与 push。