# 计划：切换前清理（pre-switch cleanup，2026-12-31）

## 0. 目标与边界

按 `db-agent-handoff-pre-switch-cleanup-2026-12-31.md` 在既有基线上完成六项收口，不扩展产品范围，不 commit / push / merge：

- 基线：`anaphase-helix@cbc7d2b`、`Cellrix@c52bb38` 可写；`helix-tentacle@7c94999`、`Tuck@b2389ce`、`helix-mind@5b2de62`、`FlowModus@94d5f22` 只读且 clean（已核对）。
- 仅修改任务列出的文件及必要测试/文档/行预算登记；不改变既有外部 JSON 契约字段（健康检查仅保持原字段），不把审批授权/安全决策迁入缓存。
- JW-Zen：真实证据、可红测试、fail-closed、不假绿、不凭旧摘要臆造；每个修复先测量/复现再改，最终以原始日志、exit code、通过数与 diff 交付。

## P1（先落地，独立修复验证）：ADR-0058 审批/偏好 HTTP 合同事实源

- 新增 `anaphase-helix/docs/decisions/ADR-0058-approval-and-model-preference-http-contract.md`，在现有 `README.md` 追加 ADR-0058 索引（不改旧 ADR）。
- 逐条记录并核对代码事实：
  1. `/v1/chat` 428 pending：字段、`complete=true`、`error=approval_pending`、`approval` 对象与顶层平铺字段、`resume` 描述、无 `period_id`/`model`/`journal_path`/handle；只 Foundation runtime。
  2. `/v1/approvals/resume`：只收 `request_id`；字段/类型校验 400 `bad_request`；未知/重启 404 `approval_continuation_unknown`；已消费/并发 409 `approval_continuation_consumed`；deny/freeze/expired/invalidated 403 具名 `tentacle_approval_denied`/`tentacle_execution_frozen`；仍 pending 428；执行成功 200 `tool_completed`；工具执行失败 200 `tool_failed`（`ok=false`）；执行后 journal 失败 500 `approval_resume_journal_failed`（保留 `executed=true`/result/journal_error）；执行前 journal 失败 500 `approval_resume_journal_failed`（`executed=false`）；Tentacle/protocol/不可用分别 502 `approval_protocol_error`/503 `approval_unavailable`；注明各响应 `ok/done/success/resumed/executed/pending` 值语义与“续接只执行单条工具调用，原周期仍 ApprovalPending，原任务未自动完成”。
  3. `GET/POST /v1/model-preference`：query/body 字段、四模式白名单与组合规则、空/选中/未知会话规则、草案 `_new.json` 与原子写路径、200 回显（`ok=true,conversation_id,preference`）及 400/404/500/503 具名错误；只读健康不涉及路由裁决。
  4. 安全边界与已知缺口：本机 loopback、无逐请求认证（`verify_bearer` unbound 时 open），不得据此宣称对外安全；无 approve/deny/freeze 用户面；不持久化 handle；引用 ADR-0056/0057 与 Cellrix ADR-0051。

## P2：审批续接注册表 TTL/容量上界（`src/runtime/approval.rs`）

- 为 `ApprovalRegistry` 增加可测时钟/纯 `prune(now_ms)`（默认系统毫秒时间，测试可注入/直接调 `prune`）与命名常量：consumed 保留 TTL、pending/consumed 容量上限。
- 行为契约：
  - pending 过期后 `begin_resume` 立即拒绝并移除，不得再触达 Tentacle；错误仍用 `approval_continuation_unknown`（404），detail 明示 expired/unknown。
  - consumed 到期或容量淘汰后变为 unknown（404），未到期重复续接仍 409 `approval_continuation_consumed`；语义变化在 ADR/证据卡写明。
  - in-flight 条目不可被 prune 清理，仍返回 409 in-flight；执行开始后即使过期，后续本次续接正常收口，之后不再可续接。
  - `remember`/`begin_resume`/`consume_terminal`/`keep_pending`/`discard` 均维持原有语义，容量满时 pending 拒绝而非偷偷驱逐活审批，consumed 有界淘汰最旧墓碑；长寿命进程容量不增长。
- 单测覆盖：过期 pending 不触达/unknown；consumed TTL 到期变 unknown 且有界；in-flight 跨过期不可清理；重复 remember；容量上限；`prune` 幂等/计数。

## P3：Cellrix live-agent 关键动作失败/参数/状态边界测试

- 新增 `Cellrix/live-agent/tests/webui_actions_failures.rs`（本地 Task 5 HTTP stub + 真实 `live-agent --mode stdio`），覆盖：
  - `resume_session`：非对象/缺字段/未知字段/新旧 `{index}` 混用/半空/空-空清锚点/成功新合同/legacy index；未知 conversation、period 不属于 conversation、`/v1/sessions` 不可达失败；失败不改锚点（后续 `send_message` 请求 `job_id` 断言）。
  - `set_model_preference`：非对象/未知字段/字段组合非法/缺字段；未选中会话却带 `conversation_id` 发 `conversation_not_selected` 且 0 次上游请求；选中会话后省略 `conversation_id` 解析当前根；上游 4xx/5xx/非 JSON/回显 `conversation_id` 或 `preference` 不一致/ok≠true 失败不改锚点不伪造成功；有效偏好每个只发一次 POST；成功路径回显更新状态。
  - 若测试暴露实现 bug，仅修名实不符处，并以失败断言证明。
- 跑 `cargo test -p live-agent` 与全 Cellrix 回归。

## P4：`/v1/health` 短 TTL 缓存与并发合并（`src/health.rs` + `src/main.rs` + 测试）

- 在 `health.rs` 增加 `HealthCache`（命名常量 `HEALTH_CACHE_TTL` 默认短 TTL，`with_ttl` 可测配置），整包缓存 `health::checks` 结果；TTL 内直接返回缓存，过期后合并并发请求为单次真实刷新（Condvar/single-flight，刷新后替换缓存，不长期回退旧 governed；panic 时清理 in-flight 不伪装成功）。
- `main.rs` 的 `/v1/health` 路由改为通过共享 `Arc<HealthCache>` 调用（可走 `spawn_blocking` 避免占住 async 线程），路由不再直接每次执行同步探针；`gate_ok()` 保持无缓存逐次真实探测，实际推理 gate 判定不变。
- 外部 JSON 字段不变；仅在 evidence/report 说明缓存行为。
- 新增本地 Tuck 形 stub 测试（`tests/health_probe_cache.rs` 或模块测试），统计 GET/POST probe 与审计行：
  - 连续请求 TTL 内认证 gate probe/审计行 ≤1 次；
  - 并发 cold 请求合并为单次 probe；
  - TTL 过期后 probe/审计行再次增加；
  - 成功后切换 stub 失败，TTL 过期后刷新结果 `ok=false` 且 `governance.state != governed`；
  - `gate_ok` 连续调用仍逐次真实探测；
  - 校验外部 JSON 顶层键与原字段集合不变。
- 运行 `cargo test --lib`、新测试及既有 governance/health 测试。

## P5：Cellrix 测试与探针孤儿清理（仅杀 serve 漏 live-agent）

- 盘点并修复：`cli/tests/serve_approval_flow.rs`（`KillOnDrop`/失败也清理）、`tools/approval_ui_probe.js`（serve 脱离失败正常结束时清理，包括失败路径）；同步核查其他 spawn serve/live-agent 的测试，只改“杀 serve 未回收 live-agent 子进程”的路径，避免触碰正常 PTY 组清理。
- 方案：为 serve 建立独立进程组（Rust `process_group(0)` / Node `detached: true`），清理时向 `-pgid` 发 SIGTERM、有界等待退出，超时 SIGKILL；Rust guard 在 `Drop` 兜底（含断言失败/panic），Node 在 finally/信号处理器清理并等待。
- 增加可红测试/验证：测试结束后进程表中无该次 spawned 的 `live-agent --mode stdio` 存活（按唯一 stub/端口/工作目录匹配），并验证失败/panic 路径也会清理。
- 运行 `cargo test -p cellrix-cli`、`node --check tools/approval_ui_probe.js`，如可运行探针则记录真实结果。

## P6：全门禁、行预算与证据卡

- 按最终工作树运行并保存原始日志：
  - Anaphase：`cargo test --lib`、`cargo test --test up_fail_closed`、`cargo test --test model_preference_http`、`cargo test --test foundation_main_path`、`cargo test --test approval_outcome`、`cargo test --test up_tool_catalog_e2e`（非 ignored 与 ignored，ignored 串行）、`cargo test --all-targets --all-features`。
  - Cellrix：`cargo test --all-features`；若基线有既有 red，保存基线对照，不掩盖、不把既有 red 说成新绿。
  - `git diff --check` 两仓；行预算 `python3 ci/check_line_budget.py --root .`（必要时按现有登记方式更新 `ci/baseline.toml` 的 seed/fix_window/split allowance 与 `ci/pits.toml` 新 pit，并复跑）。
  - 若 `python3 ci/check_guards.py` 可在本机完整运行则执行并保存日志；预计耗时约 907s，超时则记录未全量跑及已跑的局部 guard。
- 交付 `REPORT-pre-switch-cleanup-2026-12-31.md`：基线/HEAD、改动文件与关键行号、真实命令/exit code/通过数/原始日志路径、ADR 合同摘要、缓存/孤儿/失败测试证据、已知边界与未跑项；最终不 commit/push/merge，四只读仓 clean。

## 停止线

- 只读仓任何 dirty/HEAD 偏离即停并报告；不修改只读仓。
- 不改外部 API 契约、不缓存 `gate_ok`/安全授权、不泄露 handle、不用假成功或删断言“修绿”。
- 遇到测试基线既有红与新增红无法区分时先保存基线日志并具名报告，不宣称全绿。
- 行预算不得用大范围重写/格式化放大 diff；不做无关格式噪声。
