# 证据卡：Cellrix WebUI Critical 审批用户面（428 pending / 显式续接）

日期：2026-12-31。基线：`Cellrix rs@567e416`（唯一可写仓）。未 commit / push / merge。

## 结论

已按 `db-agent-handoff-critical-approval-ui-2026-12-31.md` 为 Cellrix WebUI 接入 Anaphase Foundation Critical 审批用户面：428 pending 结构化展示、复制 operator 命令、显式单次“续接此工具”、全状态具名结果、执行后 journal 失败醒目告警。三条追加硬要求均已实现并由真实 `cellrix-cli serve` + 真实 `live-agent` + 本地 HTTP 假上游 + 真实 Chrome headless 探针覆盖：

1. HTTP 500 且 `executed=true`（`approval_resume_journal_failed`）显示精确告警“**工具已执行，但本地记录落盘失败，请先核对结果，切勿盲目重试**”，结果卡不渲染任何按钮（含普通“重试”按钮），不自动重试。
2. 所有 428 / resume 展示字段均经 `esc()` HTML/文本转义后写入 `innerHTML`；恶意 `<img>/<script>/<svg>` 只以文本出现，探针实测注入元素 0、`__xss=0`。
3. “续接此工具”点击前同步置 `resumeInFlight=true` 并重绘为 `disabled aria-busy="true"`；请求返回前保持禁用，双击实测仅 1 次 POST，body 仅 `{request_id}`。

四个包全量回归通过：**595 passed / 0 failed / 6 ignored**（76 个测试块全部 ok）。

## 架构与关键实现位置

Anaphase 仍为唯一事实源：Cellrix 不新增批准/拒绝/freeze 入口，不把 `operator_hint` 交给 shell/eval/伪 TTY，不自动调用 `/v1/approvals/resume` 或 `/v1/chat`。`operator_hint` 仅作为文本展示与复制。

| 位置 | 内容 |
|---|---|
| `protocol/src/approval.rs:10,21,34` | `ApprovalPending`（六字段）、`ApprovalToolResult`、`ApprovalResumeOutcome`（保留 `http_status/status/success/resumed/executed/pending/ok/request_id/tool/period_id/journal_path/journal_error/error/detail/result/pending_approval`） |
| `protocol/src/action.rs:21,23`、`protocol/src/lib.rs` | `ActionResponse::ApprovalPending { pending }`、`ActionResponse::ApprovalResume { outcome }` 与导出 |
| `live-agent/src/main.rs:551` | `parse_approval_pending`：严格校验 428 顶层 15 字段、`approval` 六字段、`resume`；要求 `runtime=foundation`；未知/额外字段（含 `handle`）、缺字段、坏 JSON 具名失败，不伪造 pending |
| `live-agent/src/main.rs:689` | `parse_resume_outcome`：428、200 `tool_completed`/`tool_failed`、400/403/404/409/500/502/503 全状态具名解析；非 200 强制 `success=false`；500 journal 失败 `executed=true` 必须带 result 与 `journal_error`；兼容真实 400 `bad_request` 缺省字段 |
| `live-agent/src/main.rs:836,851` | `request_resume`：仅接受 `{request_id}`（拒绝多余字段/控制字符/空/超 256），每次动作只 POST 一次 `/v1/approvals/resume`，不调用 chat/LLM/FlowModus/Mind |
| `live-agent/src/main.rs:61,1106,1264,1395` | `with_resume_approval` 在 fallback/启动/恢复 manifest 合并声明 `resume_approval`；`resume_approval` 分支独立处理；不含 approve/deny/freeze |
| `cli/src/serve.rs:28` | `ApprovalUiState { pending, last_result }` 保存在 `Live`；`/api/state` 输出 `approval` 投影（连接失败为 `null`） |
| `cli/src/serve.rs:1250,1264,1302,1319,1339` | 内嵌 WebUI：`approvalStatusText`、`approvalPendingHtml`、`approvalResultHtml`（journal 告警、单条工具调用范围说明）、`renderApproval`、`approvalResume`（in-flight 禁用、单次 POST）；`/api/action` 映射 pending/resume 全状态 |
| `ui/src/app/handler.rs` | TUI 侧两处 `ActionResponse` 摘要匹配臂（允许编译并通过回归，未新增 TUI 审批卡） |
| `live-agent/tests/approval_flow.rs:195,276,406,510` | 4 个测试：结构化 428 与单次显式 resume、全命名结果含执行后 journal 失败与真实 400 缺省字段、坏 JSON/额外字段拒绝、manifest 合并保留既有 actions |
| `cli/tests/serve_approval_flow.rs:222` | 真实 `serve` + 真实 `live-agent` + 本地 HTTP stub：`/api/actions`、`/api/state` 持久投影、恶意字段保真、resume 单次 body、500 journal 保真、428 仍 pending、403 denied、多余参数不发请求、`approve`/`deny`/`freeze` 被 403 `undeclared_action` 拒绝 |
| `tools/approval_ui_probe.js:423-432` | 真实 Chrome headless CDP 交互探针（9 项检查）；已登记到 `tools/README.md`，`tools_inventory_is_complete` 4/4 通过 |

## 真实交互探针证据

命令：`node tools/approval_ui_probe.js > /tmp/cellrix_approval_ui_probe.log 2>&1`（先用 `cargo build -p cellrix-cli -p live-agent` 重建最终树二进制）。

结果：**exit 0**，日志 `/tmp/cellrix_approval_ui_probe.log`，输出 `ok: true`，检查项：

- `428 pending card fields`
- `all pending/resume fields escaped (0 injected elements, __xss=0)`
- `copy only text, 0 HTTP`
- `resume button disabled/aria-busy while in-flight`
- `double click -> 1 POST, body only request_id`
- `200 tool_completed result + single-call scope note`
- `500 executed=true journal alert exact + 0 retry buttons + no auto retry`
- `403 denied not success`
- `428 resume keeps pending card`
- `no auto chat/resume; chat=4 resume=4; no apv_/handle header`

探针覆盖的真实点击到 HTTP 证据：复制命令动作不产生任何 HTTP 请求；双击“续接此工具”仅产生 1 次 `POST /api/action`，其 `parameters` 仅 `request_id`，live-agent 对上游只发 1 次 `POST /v1/approvals/resume`；全程 chat 请求数 = 用户发送数（4），resume 请求数 = 用户显式有效续接数（4），无自动请求。页面文本、请求 body、请求 header 均不含 `apv_` 或 `x-tentacle-approval-handle`（探针日志中唯一 `apv_` 命中是末条检查项标签文字，非数据）。

## 测试与回归

命令（PATH 加入 `/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin`，在 `Cellrix`）：

`cargo test -p cellrix-protocol -p live-agent -p cellrix-ui -p cellrix-cli > /tmp/cellrix_regression_tests.log 2>&1`

结果：**exit 0**；`595 passed; 0 failed; 6 ignored`；76 个测试结果块全部 `ok`。关键包含：

- `cellrix-cli` 单元：**18 passed**（含页面 18 项既有契约测试：唯一 `role="alert"` 仍为 senderror，审批告警用 `role="note"`）
- `live-agent/tests/approval_flow.rs`：**4 passed**
  - `chat_428_is_structured_pending_and_resume_is_one_explicit_post`
  - `resume_preserves_named_outcomes_including_journal_failure`
  - `malformed_pending_and_extra_fields_fail_named_without_fake_pending`
  - `upstream_manifest_keeps_existing_actions_and_adds_resume_approval`
- `cli/tests/serve_approval_flow.rs`：**1 passed**（`pending_and_resume_projection_through_real_serve_and_live_agent`）
- `cli/tests/tools_inventory_is_complete.rs`：**4 passed**
- 既有 `serve_is_loopback_read_only` 12 passed、聊天/PTY/会话/Mode/HTML 投影等 CLI 与 UI 集成全部通过

辅助检查：`git diff --check` exit 0；最终 `git status --short` 仅下列 Cellrix 预期文件；只读五仓均 clean 且在基线：`anaphase-helix 1a45052`、`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind 88d0943`、`FlowModus 94d5f22`。

## 已知边界（不得误读）

- **只覆盖 Foundation runtime**：只有 `--runtime foundation` 会产出 428 与 `/v1/approvals/resume`；默认 legacy runtime 与 `up` 默认启动不会出现 428。本卡不改 Anaphase，不改默认 runtime，不碰 live/真实凭据与安全总账。
- **续接只执行单条工具调用**：原周期仍停在 `ApprovalPending`；续接创建的新周期只有该工具调用与 `approval_resumed` 记录，没有最终回答或整计划恢复。WebUI 在成功结果卡明确写“只完成这一条待批工具调用，原周期仍为 ApprovalPending，原任务未自动完成”；`executed=true` 的 500 失败也明确只执行了这一条、原周期仍待批。
- **不自动批准/拒绝/freeze**：唯一批准渠道仍是真实 TTY 中的 `tentacle-operator`；Cellrix 只展示/复制 `operator_hint` 文本，不执行；无 approve/deny/freeze 动作，未声明动作在 serve 白名单被 403 拒绝。
- **TUI**：仅增加 `ActionResponse` 匹配臂保持编译和摘要，未做 TUI 审批卡；本卡范围为 WebUI。
- 未运行 `cargo test --all-targets`；未运行 `ci/check_guards.py` 全量门禁（本卡只改 Cellrix WebUI/live-agent/protocol 与探针；所有相关协议/live-agent/CLI/UI 包回归已全绿）。

## 最终 `git status --short`（Cellrix）

```
 M cli/src/serve.rs
 M live-agent/src/main.rs
 M protocol/src/action.rs
 M protocol/src/lib.rs
 M tools/README.md
 M ui/src/app/handler.rs
?? cli/tests/serve_approval_flow.rs
?? live-agent/tests/approval_flow.rs
?? protocol/src/approval.rs
?? tools/approval_ui_probe.js
```

工作树统计：已跟踪 6 文件 `+708 / -29`（`git diff --stat`），另新增 4 个未跟踪文件。工作树保持未提交状态，等待复核。
