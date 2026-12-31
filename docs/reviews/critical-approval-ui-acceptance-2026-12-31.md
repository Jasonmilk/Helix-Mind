# Critical 审批用户面验收：Cellrix 428 pending 与显式续接（2026-12-31）

- **状态**：`ACCEPTED_AND_MERGED`（**Cellrix 组件验收通过**；**默认 `up` WebUI 尚未接入，标准 `up` 面板看不到审批卡**；未部署、未 push）
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **合入**：`Cellrix rs@1ad8722`（10 files，+2188 / −29；基线 `567e416`；含新增 `protocol/src/approval.rs`、`live-agent/tests/approval_flow.rs`、`cli/tests/serve_approval_flow.rs`、`tools/approval_ui_probe.js`）。只读五仓未改且 clean：`anaphase-helix 1a45052`、`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind 88d0943`（本记录提交前）、`FlowModus 94d5f22`。
- **范围**：live-agent 严格解析 Anaphase Foundation `/v1/chat` 的 428 公开 pending、`resume_approval` 单次显式动作、协议类型、`cellrix-cli serve` 内嵌 WebUI 的 pending/result 卡、真实 Chrome 交互探针；TUI 仅补 `ActionResponse` 匹配臂（无审批卡）。

## 结论

三条追加硬要求与主流程都由独立复跑确认通过；Cellrix 组件已合入。**但该能力只在 `cellrix-cli serve --exec "live-agent --mode stdio <Anaphase HTTP endpoint>"` + Anaphase `--runtime foundation` 路径可用。** 默认 `up` 启动的 WebUI 走的是 `cellrix-cli serve --exec <anaphase_launcher>`，其 Anaphase stdio `send_message` 使用 legacy `run_cycle_gated`，不会产生 428 / `ApprovalPending`；把审批用户面接到默认 `up` 入口是下一项需要 Accountable 决策的工作（见“集成边界”）。

## 三条硬要求复核

1. **500 + `executed=true` 精确告警且不提供重试**：
   - live-agent 对非 200 强制 `success=false`；500 `approval_resume_journal_failed` 且 `executed=true` 时必须带 `result` 与 `journal_error`（[live-agent/src/main.rs:799](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/src/main.rs#L799-L808)）。
   - serve 接收续接结果后清除对应 pending，只保留 `last_result`（[cli/src/serve.rs:1509](/Users/jason/Developer/Jasonmilk/Cellrix/cli/src/serve.rs#L1509-L1527)）。
   - 页面仅在 `HTTP 500 + executed===true + approval_resume_journal_failed` 时渲染精确告警「工具已执行，但本地记录落盘失败，请先核对结果，切勿盲目重试」；结果卡不渲染任何按钮（含普通重试），无自动重试（[cli/src/serve.rs:1289](/Users/jason/Developer/Jasonmilk/Cellrix/cli/src/serve.rs#L1289-L1316)）。
   - 真实 Chrome 探针检查 `500 executed=true journal alert exact + 0 retry buttons + no auto retry` 通过。
2. **428 / resume 展示字段全部转义**：
   - `esc()` 覆盖 `& < > " '`（[cli/src/serve.rs:817](/Users/jason/Developer/Jasonmilk/Cellrix/cli/src/serve.rs#L817)）；pending 卡的工具、request_id、失效时间、critical reason、action fingerprint、完整 `operator_hint` 全部经 `esc()`（[cli/src/serve.rs:1263](/Users/jason/Developer/Jasonmilk/Cellrix/cli/src/serve.rs#L1263-L1283)）；结果卡的 request_id/tool/period_id/journal_path/executed/pending/HTTP 状态/status/error/detail/journal_error/result JSON 也全部经 `esc()`（[cli/src/serve.rs:1293](/Users/jason/Developer/Jasonmilk/Cellrix/cli/src/serve.rs#L1293-L1313)）。
   - 真实 Chrome 注入 `<img>/<script>/<svg>` 探针结果：`all pending/resume fields escaped (0 injected elements, __xss=0)`。
3. **续接双击仅 1 次 POST，body 仅 request_id**：
   - 点击处理同步置 `resumeInFlight=true` 并立即重绘 `disabled aria-busy="true"`，再发起唯一一次 `POST /api/action`（`action_id=resume_approval`，`parameters` 仅 `request_id`）；完成前再次点击直接返回（[cli/src/serve.rs:1339](/Users/jason/Developer/Jasonmilk/Cellrix/cli/src/serve.rs#L1339-L1353)）。
   - live-agent 只接受 `{request_id}` 且仅 POST 一次 `/v1/approvals/resume`（[live-agent/src/main.rs:831](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/src/main.rs#L831-L887)）。真实探针结果：`double click -> 1 POST, body only request_id`、`no auto chat/resume; chat=4 resume=4`。

## 其他已复核行为

- **428 严格解析**：顶层 15 字段、`approval` 6 字段、`resume` 的 `method/path/body` 全部精确校验；顶层与 `approval` 重复字段必须一致；未知/额外字段（含 `handle`）、缺字段、坏 JSON、`runtime` 非 `foundation` 都具名失败，不伪造 pending（[live-agent/src/main.rs:551](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/src/main.rs#L551-L674)）。
- **不绕过操作者**：manifest 只新增 `resume_approval`，无 approve/deny/freeze 入口；未声明动作在 serve 白名单被 403 拒绝；`operator_hint` 仅文本展示与复制，复制按钮不发 HTTP、不执行命令（[cli/src/serve.rs:1328](/Users/jason/Developer/Jasonmilk/Cellrix/cli/src/serve.rs#L1328-L1336)）；`handle` 未进入 Cellrix 类型/请求。
- **结果具名与范围说明**：200 `tool_completed`/`tool_failed`、428 仍 pending、403 denied、409 in-progress 等按状态渲染；成功卡明确“只完成这一条待批工具调用，原周期仍为 ApprovalPending，原任务未自动完成”；500 失败绝不显示成功。
- **探针检查数**：db-agent 报告正文写“9 项检查”，实际探针与 lead 复跑输出均为 **10 项**；清单逐一通过，仅文档计数偏差，非功能问题。

## 独立验收（lead 复跑，2026-12-31）

1. **四个包全量（单线程）**：`cargo test -p cellrix-protocol -p live-agent -p cellrix-ui -p cellrix-cli -- --test-threads=1` → **exit 0，595 passed / 0 failed / 6 ignored**，76 个 `test result` 块全部 ok。[日志](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/lead-cellrix-all-seq.log)
2. **新增真实进程合同测试**：`cargo test -p cellrix-cli --test serve_approval_flow` → **1 passed**（真实 `cellrix-cli serve` + 真实 `live-agent` + 本地 HTTP stub：[测试源码](/Users/jason/Developer/Jasonmilk/Cellrix/cli/tests/serve_approval_flow.rs#L222)）。[日志](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/lead-cellrix2-serve-approval.log)
3. **既有 loopback 套件单线程**：`serve_is_loopback_read_only` → **12 passed**。[日志](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/lead-cellrix2-serve-loopback.log)
4. **真实 Chrome headless 探针**：`node tools/approval_ui_probe.js` → **exit 0**，`ok: true`，10 项检查全部通过；页面/请求无 `apv_` 或 handle header（日志中唯一 `apv_` 命中是检查项标签文字）。[日志](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/lead-cellrix2-probe.log)
5. **其余三个包（`--all-features`）**：`cargo test -p cellrix-layout -p cellrix-transport -p mock-agent --all-features -- --test-threads=1` → **exit 0，168 passed / 0 failed / 2 ignored**。[日志](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/lead-cellrix-rest-allfeatures.log)
   - **feature 门说明**：默认 features 下该命令曾 exit 101，`transport/tests/logging_file_actually_written.rs:27` 的 `tracing::warn!` 报 E0433（`tracing` 是 optional feature，非本次改动引入）。单独 `cargo test -p cellrix-transport --features tracing --test logging_file_actually_written` → 1 passed；仓库 CI 本身运行 `cargo test --all-features`。默认 features 失败日志保留于 [lead-cellrix-rest.log](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/lead-cellrix-rest.log)。
6. **workspace 编译检查**：`cargo check --workspace --all-targets --all-features` → **exit 0，0 errors**（仍有既有 warning）。未加 `--all-features` 的 `cargo check --workspace --all-targets` 因同一 feature 门 exit 101，日志保留于 [lead-cellrix-workspace-check.log](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/lead-cellrix-workspace-check.log)。[all-features 日志](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/lead-cellrix-workspace-check-allfeatures.log)
7. **树状态**：`git diff --check` exit 0；提交后 `Cellrix` 工作树 clean、HEAD `1ad8722`；其他五仓 clean 且基线未动。

## 集成边界（必须与“通过”一起读）

- **默认 `up` WebUI 不走本路径（最重要的剩余缺口）**：[anaphase-helix/src/bin/up.rs:1098](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/bin/up.rs#L1098-L1110) 启动 `cellrix-cli serve --mode stdio --exec <anaphase_launcher>`；launcher 以 stdio 启动 Anaphase（[up.rs:651](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/bin/up.rs#L651-L662)）。Anaphase stdio 的 `send_message` 直接调用 `run_cycle_gated`（[anaphase-helix/src/main.rs:1408](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/main.rs#L1408)），不会返回 HTTP 428 / `ApprovalPending`；只有非 stdio 的 HTTP `/v1/chat` 在 `is_foundation_mode()` 时走 `http_chat`（[main.rs:618](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/main.rs#L618-L625)）。因此只有在 Anaphase 以 `--runtime foundation` 通过 HTTP 服务、且 WebUI 的 `--exec` 指向 `live-agent --mode stdio <该 HTTP endpoint>` 时，审批卡才会出现（本次测试/探针即此路径）。本卡明确只写 `Cellrix`，未改 `up`/Anaphase；**不能把标准 `up` 面板说成已支持审批卡**。
- **仅 Foundation runtime**：默认 legacy 不产生 428 / `/v1/approvals/resume`；本卡未改默认 runtime。
- **续接只执行单条工具调用**：原周期仍为 `ApprovalPending`，续接的新周期没有最终回答，也不自动恢复整条计划或完成原任务。
- **TUI 无审批卡**：只新增枚举匹配臂维持编译与摘要，用户面仅 WebUI。
- **未接真实 Anaphase/模型/安全审计后端**：本卡测试为真实 `serve` + 真实 `live-agent` + 本地 HTTP stub 及 Chrome 探针；没有真实 Anaphase Foundation 进程联调，也没有真实模型/审计后端；3b 仍待 Accountable 提供端点、凭据引用与预算。
- **未跑完整门禁**：未跑全 workspace `cargo test --all-features`（仅上述七个包测试 + all-features 编译检查），未跑 `ci/check_guards.py` 全量门禁；最终切默认前仍需补全量回归。
- **测试卫生债**：
  - lead 首次并行运行四包时，既有 `serve_is_loopback_read_only::the_viewport_is_a_parameter_and_is_reported_as_used` 在生成 `cellrix-cli serve` 后卡住（子进程变僵尸、留下孤儿 `live-agent`）；终止后单线程重跑 12/12 通过。该测试本身是既有夹具，并非新增审批测试。
  - 本轮复跑后出现 3 个新的孤儿 `live-agent`（PID 76245 / 76570 / 77143），lead 已终止；系统仍有更早残留。新测试/探针的 Drop 只杀 `serve`，未验证级联清理子 `live-agent`，建议后续补进程级清理。
  - 保留的挂起日志：[lead-cellrix-tests.log](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/lead-cellrix-tests.log)。

## 下一步建议（待 Accountable 决定）

1. **建议优先**：把默认 `up` 的 WebUI 入口接到审批用户面。需要先决定运行时/入口策略，可选：
   - 保持默认 legacy，仅在显式 opt-in 下让 `up` 以 Foundation 运行 Anaphase，并让 WebUI 的 `--exec` 使用 `live-agent --mode stdio <Anaphase HTTP endpoint>`；或
   - 提前把 `up` 切到 Foundation（属最终切默认的更大决策）；或
   - 给 Anaphase stdio/CI-144 增加 pending/resume 支持（改动更大的协议路径）。
   这会改 `anaphase-helix`（`up` / stdio）以及可能影响默认 runtime，超出本卡范围，需 Accountable 明确裁决。
   - **不能只把 `up` 的 WebUI `--exec` 换成 live-agent**：live-agent 目前只实现 `send_message`、`resume_session`（按 `index`）与 `resume_approval`，而 Anaphase stdio manifest 还声明 `status`、`steer_message`、`set_model_preference`，且 `resume_session` 参数形状不同（WebUI 发 `conversation_id/period_id`，live-agent 读 `index`）。方案 A/B 需先对齐动作面，否则模型选择、会话恢复、steer 会回归。
2. `3b` 真实模型/安全审计后端仍放最后；如现在已有可用端点、凭据引用与预算上限，可改开 `3b`。
3. 补全量 `cargo test --all-features` 与 guard 全量门禁，放在最终切默认之前。

## 证据归档

- [db-agent 交付报告](assets/critical-approval-ui-2026-12-31/REPORT-critical-approval-ui-2026-12-31.md)、[计划](assets/critical-approval-ui-2026-12-31/PLAN-critical-approval-ui-2026-12-31.md)
- [db-agent 全量回归日志](assets/critical-approval-ui-2026-12-31/db-evidence/cellrix_regression_tests.log)、[Chrome 探针日志](assets/critical-approval-ui-2026-12-31/db-evidence/cellrix_approval_ui_probe.log)
- [lead 独立复跑日志目录](assets/critical-approval-ui-2026-12-31/lead-independent-rerun/)（含四包 595、三包 all-features 168、feature 门说明、workspace 检查与挂起日志）
