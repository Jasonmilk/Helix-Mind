# 计划：Cellrix Critical 审批 428 pending / resume 用户面接入（2026-12-31）

## 边界与前置

- 唯一可写仓：`Cellrix`，基线 `rs@567e416`；其余五仓只读且已核对 HEAD/clean：`anaphase-helix 1a45052`、`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind 88d0943`、`FlowModus 94d5f22`。
- 不改 Anaphase 协议或任何只读仓；不 commit/push/merge；不新增批准/拒绝/freeze 入口；不 shell/eval/伪 TTY 执行 `operator_hint`。
- 目标卡：`临时资料存放/db-agent-handoff-critical-approval-ui-2026-12-31.md`；三条补充 UI 硬要求：500+executed=true 醒目告警且无普通“重试”、所有 428/resume 展示字段转义、“续接此工具”请求返回前禁用防双击。
- JW-Zen：Anaphase 是 pending/resume 唯一事实源；Cellrix 只做类型化投影与显式用户动作；坏响应 fail-closed 具名失败；不伪造 pending/成功、不自动轮询/续接；测试必须跑真实进程链路而不是静态假 UI。

## P0 合同与类型化通道（fail-closed）

1. `cellrix-protocol` 追加审批展示类型：`ApprovalPending`（公开六字段，无 handle）与 `ApprovalResumeOutcome`（保留上游 HTTP 状态、status、success/executed/pending/resumed、result、journal_error、detail、428 pending 视图），并在 `ActionResponse` 末尾追加 `ApprovalPending` / `ApprovalResume` 变体；更新 TUI 匹配，保持既有语义不回归。
2. `live-agent` 严格解析 `/v1/chat` **HTTP 428**：仅接受 Foundation `approval_pending` 完整公开 JSON（顶层/`approval`/`resume` 字段一致、`method=POST`、`path=/v1/approvals/resume`、body 仅 request_id）；拒绝坏 JSON、缺字段、未知/额外字段（含 handle 字段）并具名失败，绝不伪造 pending。
3. `live-agent` manifest 始终声明 `resume_approval`（仅 `request_id` 参数）；合并上游 manifest 时保留既有 actions。
4. 实现 `resume_approval`：参数只允许 `request_id`；每次用户动作只 POST 一次 `/v1/approvals/resume`，body 仅 `{"request_id":...}`；不调用 `/v1/chat`/LLM/FlowModus/Mind，不重规划；逐状态解析 200 tool_completed/tool_failed、428 仍 pending、403 denied/frozen、404、409、500 journal failed、503/502/400；未知/坏响应具名失败，非 2xx 强制 `success=false`（400 bad_request 按 Anaphase 实际字段以 error 补 status）。

## P1 WebUI 投影与显式动作

1. `cellrix-cli serve` 在既有 `Live` 中保存最新审批投影（pending/last_result），`/api/action` 转发新的结构化 `ActionResponse` 为稳定 JSON；`/api/state` 附带 `approval` 字段，刷新页面可恢复展示；不新增路由、不新增可写入口。
2. 内嵌页面新增审批卡：显示 `tool`、`request_id`、失效时间、`critical_reason`、`action_fingerprint`、完整 `operator_hint`，明确提示需在真实 TTY 运行 `tentacle-operator`；仅提供“复制命令”（只复制文本）与“续接此工具”（显式单次 POST `resume_approval`，请求未返回前 `disabled`/`aria-busy`，无自动请求/自动轮询/自动续接）。
3. 结果卡具名显示所有续接状态；200 成功展示工具结果并明确“只完成这一条待批工具调用，原周期仍 ApprovalPending，原任务未自动完成”；500 且 `executed=true`（`approval_resume_journal_failed`）显示醒目告警“工具已执行，但本地记录落盘失败，请先核对结果，切勿盲目重试”，保留工具结果与 `journal_error`，不渲染任何普通“重试”按钮；500/拒绝/不可用绝不显示成功。
4. 所有来自 428/resume 的动态展示字段统一经 `esc()`/`textContent` 转义（tool、request_id、critical_reason、action_fingerprint、operator_hint、result/data/error、journal_error、detail 等）；复制按钮只写文本；不引入 `eval`/`Function`/`innerHTML` 直插未转义字段。

## P2 验证与证据

- `live-agent` 真实进程 + 本地 HTTP stub 集成测试：428 结构化 pending、用户动作前无第二次请求、resume 仅 POST `/v1/approvals/resume` 且 body 仅 request_id、全状态具名结果、坏 JSON/缺字段/额外字段不误判、无 handle 泄漏。
- `cellrix-cli serve` 真实进程 + `live-agent` + 本地 HTTP stub 集成测试：`/api/action` 与 `/api/state` 合同、pending 持久投影、各结果映射、500+executed=true 字段保真。
- 真实 Chrome headless/CDP 交互探针：页面点击发送→pending 卡字段与转义（恶意 `<img onerror>` 作为文本不生成元素）、复制仅文本、点击“续接此工具”期间按钮禁用且只产生一次 resume 请求、无自动请求、500+executed=true 告警文案且无“重试”按钮、各失败不显示成功。
- 回归：`cargo test -p cellrix-protocol`、`-p live-agent`、`-p cellrix-cli` 相关测试与既有 chat/session/period_id 回归；`git diff --check`；只读仓仍 clean；`git status --short` 仅 Cellrix 预期改动。
- 停止线：若需改 Anaphase/其他只读仓、真实接口与 handoff 字段冲突、或无法在不引入自动请求/绕过 operator 根的前提下修通，立即停下报告；不靠改绿或静态 mock 冒充真 UI/进程链路。
- 交付：Cellrix 本地工作树 + 一页证据卡（关键行号、真实命令/日志/exit code、点击到 HTTP 证据、无自动续接/无 handle 扫描、已知边界、`git status --short`）。
