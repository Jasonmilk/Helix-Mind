# Foundation 2.5 返修报告：接口契约 ADR + 恢复口径 + 测试断言（2026-12-30）

结论：**返修完成，已提交到本地分支 `db-agent/foundation-switchover`（commit `41a9877bf7c221dd20c674900c9a7317fd63b798`，父 `fe9e636560d951c6ff47561b8ef3ce19e414203d`），未 push、未合并，停在 lead 复核线。** 新增 ADR-0057（`Proposed`，待 lead 验收决定转 `Active`）并登记索引；设计说明与报告补齐 `/v1/sessions` 恢复路径缺口；测试锁定 `replay_job_id == derive_job_id(message)`、重复相同输入锚点与 `/v1/runtime/period` 只读字段。未改任何生产逻辑、`Cellrix` 或其他仓。

## 1. 逐项回应手修要求

### 1.1 `job_id` 语义变更落 ADR（阻塞项已处理）

- 新增 `docs/decisions/ADR-0057-foundation-chat-contract.md`（本仓下一个可用号 `0057`，状态 **`Proposed`**），在 `docs/decisions/README.md` 决策索引登记：`0057 | Foundation 模式 /v1/chat 接口契约与双路径恢复口径 | Proposed | 2026-12-30`。
- 沿用 lead 已定方向，正式记录**显式 Foundation 模式** `/v1/chat` 字段契约：
  - `job_id` = 本轮新 period 的唯一 `period_id`（唯一续聊锚点，不是内容摘要）；
  - `replay_job_id` = `derive_job_id(input)` 的确定性内容摘要（可重复，不得作续聊锚点）；
  - `period_id` = 分配身份（成功响应中与 Foundation `job_id` 相等）；
  - `parent_period_id` = 直接续聊父 period id 或 `null`；
  - `memory` = **JSON 字符串**（`nodes` / `newest` / `colloid` / `tools[{tool,ok,ms,source}]`，单一来源 `run_cycle::memory_summary`）；
  - `identity_degraded` = 降级原因数组；`reply`/`delta`/`model`/`route`/`runtime`/`done`/`success`/`reason`/`failure_reason`/`evidence_ids`/`memory_node_ids`/`memory_degraded`/`checkpoints`/`journal_path` 保持既有含义；
  - `Accept: text/event-stream` 返回**单帧** `data: <同一 JSON>\n\n`，非 SSE JSON 响应体与其同构；失败响应（含 409 父引用错误）保持具名/同构。
- 与 ADR-0041 §7.2 / §7.6 双身份及 ADR-0026 D2b 的关系写明：双身份保留（`period_id` 身份/join 键，内容摘要移至 `replay_job_id`）；`job_id` 改为 period 身份仅限显式 Foundation `/v1/chat`，legacy 仍 `job_id = derive_job_id(input)`；本 ADR 未改写/未改状态旧 ADR 原文，若 lead 验收后需对旧 ADR 标 `部分取代`，由 lead 按 README 规则处理（未代签）。
- 同时写明 **`GET /v1/sessions` 仍返回 `job_id = 派生摘要`、`period_id = 分配身份`**（并有 `parent` / `conversation_id`），不得把 `/v1/chat` 新语义反推过去。
- `/v1/runtime/period` 新增外部可见字段已作为契约写入 ADR-0057 §2.4 与设计说明：`input`（kernel journal 已落盘输入只读回显，沿用既有写前脱敏；legacy 为 `null`）与 `parent_period_id`（直接父 period id；新根/legacy 为 `null`），连同 `ok`/`legacy_read_only`/`missing_kernel_payload`/`period_id`/`status`/`job_status`/`reply`/`failure_reason`/`reason`/`rows`/`journal_path`。本返修选择**保留并明确字段含义**（不收窄），并在 ADR 注明后续如收窄需另立契约变更、不得静默改义。

### 1.2 真实消费端恢复路径与报告口径

- 仓库设计说明 `docs/design/FOUNDATION-main-path-2026-12-30.md` 已更新：
  - 明确“真实消费端字段兼容”只覆盖**直接 chat 路径**（`POST /v1/chat` 响应/SSE 单帧）；不表述为完整 live-agent 兼容；
  - 新增“真实消费端两条恢复路径与已知缺口”章节：直接 chat 用响应 `job_id` 续聊（已验证）；`/v1/sessions` 的 `job_id` 仍是派生摘要、`period_id` 是唯一身份；`Cellrix/live-agent` 的 `fetch_session_jobs` / `resume_session` 当前取 `/v1/sessions.job_id` 作锚点，Foundation 下同一输入重复执行会产生多个共享摘要的 period，回传 `/v1/chat` 将得到 `409 parent_ambiguous`（不猜测），而直接 chat 用返回 `job_id`（即 `period_id`）不会歧义；
  - 给出消费者侧建议：从 `/v1/sessions` 恢复 Foundation 会话优先用 `period_id` 作为 `job_id` 锚点；`parent`/`conversation_id` 用于展示与 lineage；
  - “未覆盖项/已知限制”写明 `/v1/sessions` 恢复路径未做进程级联调、未在本仓修复摘要歧义；若 lead 要求切换默认前必须修消费端 `resume_session`，需另开跨仓变更授权（本返修未改 `Cellrix`）。
- 上一轮两个交付文档已加返修更正注记/限定，避免继续被读成完整兼容：
  - `/Users/jason/Doubao/chats/2026-12-30/new-chat/FOUNDATION-main-path-switchover-2026-12-30.md`：结论限定“直接 chat 路径”；字段对照加限定；未验证项补 `/v1/sessions` 缺口。
  - `/Users/jason/Doubao/chats/2026-12-30/new-chat/REPORT-foundation-main-path-switchover-2026-12-30.md`：顶部加返修更正块；字段对照标题限定直接 chat；未验证项补 `/v1/sessions.job_id` 摘要/重复输入 `parent_ambiguous`/建议用 `period_id`。

### 1.3 测试断言（两处 + 命名）

文件 `tests/foundation_main_path.rs`；**未新增进程，全部复用现有真实二进制三轮测试骨架**：

1. **`replay_job_id == derive_job_id(message)`**：三轮各断言一次（消息分别 `"What is 7 + 7?"`、`"Now add one more to that"`、`"And one more after that"`）；重复输入场景两轮也断言同值摘要。锁定“派生摘要仍保留，只是改放 `replay_job_id`”。
2. **重复相同 message 回归**（同一测试内执行）：
   - 两次无 `job_id` 发送完全相同 `"What is 7 + 7?"` → 两次均 HTTP 200、`done:true`；两次 `period_id` 不同、两次响应 `job_id` 不同且各自等于自己的 `period_id`（`job_id == period_id`）；两次 `replay_job_id` 相同且等于 `derive_job_id("What is 7 + 7?")`；两次 `parent_period_id` 均为 `null`；
   - 用第二次响应的 `job_id` 作为下一轮 `job_id` 发送 `"Continue from the duplicate anchor"` → HTTP 200、`done:true`、`success:true`，新 `period_id`、`job_id == 新 period_id`、`parent_period_id == 第二个重复 period`；live-agent `job_of` 解析出新锚点；
   - 同步验证 `/v1/sessions?limit=50`：两个重复 period 都在列表中，`period_id` 不同、两者的 `job_id` 都等于同一派生摘要（证明 `/v1/sessions` 仍按旧口径，不虚报已兼容）；
   - 同步验证 `GET /v1/runtime/period` 只读字段：重复 period 返回 `ok:true`、`status:"kernel"`、`legacy_read_only:false`、`input == 原消息`、`parent_period_id:null`；续聊后的 period 返回 `input == 续聊消息`、`parent_period_id == 重复 period id`。
3. **命名/注释修正**：`http_chat_rejects_unresolvable_parent_job_ids_and_kernel_resume` 重命名为 `http_chat_rejects_unresolvable_parent_job_ids_and_continues_kernel_periods`，heading 注释改为“parent resolution is never silently downgraded; kernel periods continue as new periods”；旧注释“no 409 gap”保持与行为一致。

## 2. 自证命令与原始读数

| 项 | 命令 | 结果 | 原始日志（`/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/`） |
|---|---|---|---|
| 全量测试 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH CARGO_NET_OFFLINE=true cargo test --all-targets` | **exit 0；61 suites；634 passed / 0 failed / 11 ignored**（与基线 634 一致；新增断言在既有测试内，无新增 test 数量） | `rework_foundation25_cargo_test_all_targets.txt` |
| 主入口专项 | `cargo test --test foundation_main_path -- --nocapture` | **exit 0；5 passed / 0 failed / 0 ignored** | `rework_foundation25_foundation_main_path.txt` |
| 新断言单测单独跑 | `cargo test --test foundation_main_path http_chat_foundation_three_turn_continuation_identity_tools_and_live_agent_contract -- --nocapture` | **exit 0；1 passed / 0 failed / 4 filtered out**（三轮 `replay_job_id` 断言 + 重复输入回归 + `/v1/sessions` + `/v1/runtime/period` 全过） | `rework_foundation25_new_assertions.txt` |
| ADR 引用可解析 | `python3 ci/check_adr_refs.py` | **exit 0；503 引用：本仓直接 355 / 带仓名 148 / 裸跨仓 0 / 悬空节号 0 / 未知仓 0** | `rework_foundation25_adr_refs.txt` |
| 行预算 | `python3 ci/check_line_budget.py --root .` | **exit 0；PASS ratchet held；DATA-ONLY branches <= 10；342 long lines advisory；8 过期 waiver 为既有项；ratchet RESTORED**（未改 `ci/baseline.toml`/`ci/ratchet.gen.toml`，生产 `src/` 未变） | `rework_foundation25_line_budget.txt` |
| 最终提交/仓库状态 | `git status --short`、`git rev-parse HEAD`、各仓状态 | worktree 干净；见下节 | `rework_foundation25_git_status.txt`、`rework_foundation25_commit.txt` |

## 3. 改动范围（commit `41a9877bf7c221dd20c674900c9a7317fd63b798`，4 files）

- 新增：`docs/decisions/ADR-0057-foundation-chat-contract.md`（96 行，状态 `Proposed`）。
- 修改：`docs/decisions/README.md`（+1 索引行）、`docs/design/FOUNDATION-main-path-2026-12-30.md`（+26/-6 节：直接 chat 限定、双路径缺口、`/v1/runtime/period` 契约、未覆盖项）、`tests/foundation_main_path.rs`（+91/-2：断言、重复输入回归、字段断言、测试改名）。
- **未修改**：`src/` 任何生产代码、`ci/baseline.toml`、`ci/ratchet.gen.toml`、旧 ADR-0026/0041 原文、默认 runtime、旧 `run_cycle`/`pipeline`、其他仓。

### 仓库状态（提交后实测）

- worktree `/Users/jason/Developer/Jasonmilk/.foundation-main-path/anaphase-helix`：分支 `db-agent/foundation-switchover`，HEAD `41a9877bf7c221dd20c674900c9a7317fd63b798`，`git status --short` 为空。
- 主区 `anaphase-helix`：`76477673d36ea54ca53b933ae63f6a403e16508c`，干净。
- `helix-mind`：`90994686a1dcfea374aa4a01778b88e8d46d59c6`，干净。
- `helix-tentacle`：`afc3ebdcc9f8807f91478bed2c4b95f604175d15`，干净。
- `Tuck`：`b2389ce4ce64fbe8c2cc24ef4b9997bdcce26e8f`，干净。
- 只读参考 `Cellrix/live-agent`：`31487526735cd503bc000ef7e30f3cc0f0107b57`，干净（未改）。
- 说明：提交被仓库 pre-commit 大 diff 门禁要求写明 `[large]` 理由；已在提交信息中记录“主要是新 ADR-0057 契约记录 + 设计说明 + 契约锁定测试，生产逻辑未改”。行预算钩子输出 `FAIL 清单 ⊆ 已登记（空），无新增`。

## 4. 停止线核对

- 未重写续聊/历史/identity 实现；未切默认；未删/归档旧 `run_cycle`/`pipeline`；未实现 SD-03/SD-05；未碰 live/真实凭据/付费外网；未改 `Cellrix` 或其他仓；未 push、未合并回 `rs`。
- ADR-0057 标 `Proposed`，不自行批准转 `Active`；若 lead 验收要求对 ADR-0026/0041 标 `部分取代` 或要求切换默认前修复 `Cellrix` `resume_session`，需 lead 指示/另开授权，本返修不越权。
- 交付后停在本地分支，等 lead 复核。