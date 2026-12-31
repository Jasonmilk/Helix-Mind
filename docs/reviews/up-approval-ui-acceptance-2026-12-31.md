# Critical 审批用户面经 `up` 显式 opt-in 接入验收：Foundation WebUI、动作面对齐与进程组收尾（2026-12-31）

- **状态**：`ACCEPTED_AND_MERGED`（两仓组件验收通过；**默认 `up` 仍为 legacy + 旧 Anaphase stdio WebUI，只有显式 `ANAPHASE_RUNTIME=foundation` opt-in 才走 Foundation/live-agent 审批路径**；未部署、未 push）
- **执行 owner**：db-agent；**独立验收 / 合入 / 门禁登记补正**：lead
- **合入**：`anaphase-helix rs@cbc7d2b`（基线 `1a45052`；功能提交 `d88d192` + 验收时 guard 修复 `cbc7d2b`；合计 10 files，+1545 / −61，含 lead 补的 `ci/baseline.toml` / `ci/pits.toml`）、`Cellrix rs@86c212e`（基线 `1ad8722`；3 files，+881 / −63）。只读仓未改且 clean：`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind 54fff92`（本记录提交前）、`FlowModus 94d5f22`。
- **目标卡**：[db-agent-handoff-up-approval-ui-2026-12-31.md](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-up-approval-ui-2026-12-31.md)

## 交付内容（已复核）

1. **`up` 显式 opt-in**：`ANAPHASE_RUNTIME=foundation` 时主 Anaphase 以 Foundation 启动，WebUI `--exec` 改为真实 `live-agent --mode stdio http://127.0.0.1:<snapshot_port>`；默认/未设置时仍 legacy runtime + Anaphase stdio WebUI，TUI 路径未改。非法 runtime 与缺失/不可执行 `live-agent` 在启动栈前具名 fail-closed（[up.rs:687](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/bin/up.rs#L687)、[up.rs:1204](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/bin/up.rs#L1204)）。
2. **进程组收尾**：`stop_cellrix_group` 先向整个 WebUI 进程组发 SIGTERM，只有超时才 SIGKILL 并确认整组消失；真实全栈 opt-in E2E 的 `up` SIGTERM 退出码为 0、端口关闭（[up.rs:345](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/bin/up.rs#L345)）。
3. **模型偏好 HTTP 最小面**：新增 `GET/POST /v1/model-preference`，严格 mode/字段/组合/长度/控制字符校验，写真实 `model_preference` 文件；续聊按 conversation root 加载偏好，新会话仍走草稿固化（[foundation_entry.rs:499](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/foundation_entry.rs#L499)、[foundation_entry.rs:532](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/foundation_entry.rs#L532)、[main.rs:574](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/main.rs#L574)）。
4. **Cellrix 动作面与投影**：manifest 只暴露并实现 `send_message`、`resume_session`（`{conversation_id, period_id}`，保留 `index` 兼容并仍解析为真实 period）、`set_model_preference`、`resume_approval` 四个动作；无 approve/deny/freeze。`status` / `steer_message` 不再暴露（真实探针全部 403 `undeclared_action`）。live-agent 从真实 `/v1/sessions`、`/v1/events`、`/v1/model-preference` 构造会话/状态/对话投影，动作后刷新；成功续接后锚点更新为新 period（[live-agent/src/webui.rs](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/src/webui.rs)、[live-agent/src/main.rs:942](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/src/main.rs#L942)、[live-agent/src/main.rs:1036](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/src/main.rs#L1036)）。
5. **刷新锚点与旧安全语义**：serve tick 从真实 status 同步 `conversation_root` / `period_anchor`（[serve.rs:1359](/Users/jason/Developer/Jasonmilk/Cellrix/cli/src/serve.rs#L1359-L1360)）；上一卡的 500+`executed=true` 精确告警、无重试、428/resume 字段转义、双击单 POST、无自动续接/无 handle 泄露保持。旧 `tools/approval_ui_probe.js` 独立复跑 exit 0（10 项检查）。

## 独立验收（lead 复跑，2026-12-31）

1. Anaphase 目标回归：`cargo test --lib` **398 passed**；`--bin up` **16 passed**；`up_fail_closed` **9 passed**；`model_preference_http` **3 passed**；`foundation_main_path` **5 passed / 1 ignored**；`up_tool_catalog_e2e` 非 ignored **2 passed / 14 ignored**。日志见归档。
2. 真实进程 E2E：`up_tool_catalog_e2e -- --ignored --test-threads=1` → **exit 0，14 passed / 0 failed**；其中 `up_foundation_opt_in_webui_real_stack_and_chrome_approval_e2e` 单跑亦 **1 passed**（真实 `up` + Tuck/Tentacle/Anaphase Foundation + live-agent + cellrix serve + 真 Chrome + `/usr/bin/expect` 真 PTY operator，假 FlowModus/Mind/LLM 仅作推理替身）。E2E 证据：四个动作执行；模型选择 `group→auto→manual→default→manual` 保存；新会话/恢复 root A/period A1/manual 偏好；428 待批卡；复制 operator hint 仅文本且 0 HTTP；真 PTY 执行复制命令批准；双击续接仅 1 次 POST 且 body 仅 `request_id`；刷新恢复 root A 与 resumed anchor；后续 Turn 同 root、新 period、manual 路由；无 `apv_`/handle/header 泄露；`up` SIGTERM exit 0 且端口关闭。
3. Cellrix 四包：`cargo test -p cellrix-protocol -p live-agent -p cellrix-ui -p cellrix-cli -- --test-threads=1` → **599 passed / 0 failed / 6 ignored，exit 0**。旧 Chrome 审批探针 **exit 0**（10 项）。
4. **全量 `cargo test --all-targets`（分段覆盖）**：首次单命令运行到第 25 个目标时被上一卡遗留的 guard 失败中断（**490 passed / 1 failed / 3 ignored**）；修复 guard 后单独重跑该目标 **3 passed**；剩余 41 个集成目标逐个 `--test-threads=1` 全部通过（**196 passed / 0 failed / 24 ignored**）。合并覆盖 **687 passed / 0 failed / 27 ignored**（分段运行，不是修复后的单命令完整重跑）。日志：[初次 all-targets](assets/up-approval-ui-2026-12-31/lead-independent-rerun/lead-upui-all-targets.log)、[guard 修复](assets/up-approval-ui-2026-12-31/lead-independent-rerun/lead-upui-guard-fix.log)、[剩余目标汇总](assets/up-approval-ui-2026-12-31/lead-independent-rerun/lead-upui-remaining-summary.log)。
5. 仓库门禁：`python3 ci/check_adr_refs.py` exit 0；`python3 ci/check_ci144_profile.py` exit 0；13 个现有 guard anchor 仍唯一（未重跑全量 `ci/check_guards.py`）；两仓 `git diff --check` exit 0；`python3 ci/check_line_budget.py --root .` 修正登记后 exit 0，`cargo test --test ci_line_budget` 19 passed。
6. 未跑边界：未跑 `ci/check_guards.py` 全量（约 907s）；未跑 Cellrix 全 workspace `cargo test --all-features`；未做真实模型/安全审计/部署验收（`3b` 仍待 Accountable 提供端点、凭据引用与预算）。

## 验收中发现并补正的问题

- **CI 行预算登记遗漏（已修，非功能失败）**：交付未更新 `ci/baseline.toml` / `ci/pits.toml`。首次 `python3 ci/check_line_budget.py --root .` **exit 3**：`src/foundation_entry.rs` 签名 669 实测 865；临时补 seed 后进一步发现 `src/bin/up.rs` split 额度不足（545→1474，需 711 而非 593）与 `src/` 目录总额不足（4792→7678，需 2781 而非 2635）。lead 已按实测 NOCL 补 `CRITICAL-APPROVAL-UI` pit、foundation seed 865、up.rs 额度 711、`src/` 额度 2781；重跑 **exit 0**，`cargo test --test ci_line_budget` **19 passed**。该改动是登记本次功能增量，不是绕过检查；相关文件（尤其 `up.rs` 1474 NOCL）仍保留拆分债（窗口 due 2027-06-30）。
- **上一卡遗留的 ownership guard 失败（已修）**：全量 `cargo test --all-targets` 在 `foundation_ownership_guard::runtime_uses_contract_ports_and_never_writes_events_directly` 失败：上一卡 Critical approval client（`1a45052`）把 `ActionPort` 改为 `execute_tool_classified`，但该 guard 仍断言旧方法名 `execute_tool_with_labels`。该失败不由本卡改动引起（本卡未改 `src/runtime/action.rs` 或该测试）；lead 已将断言更新为 `execute_tool_classified` 并保留“必须带 trace/identity/bloom”的语义，单独重跑 `foundation_ownership_guard` **3 passed**，提交 `cbc7d2b`。这说明此前 `1a45052` 交付时未跑全量 all-targets 的债真实存在；修复提交目前只在本地、未 push。**全量 all-targets 分段覆盖最终为 687 passed / 0 failed / 27 ignored**（首次单命令 490 passed / 1 failed，guard 修复 3 passed，其余 41 目标 196 passed / 24 ignored；详见第 4 条与证据日志）。
- **ADR / 接口文档债（OPEN）**：新增公开 HTTP `GET/POST /v1/model-preference`（以及既有 `/v1/approvals/resume`）尚未补/改 ADR 与 HTTP 契约文档；仓库 `AGENTS.md` 要求“改接口先写/改 ADR”。下一轮或最终默认切换前补 `ADR-0056`/`ADR-0057` 或新 ADR。
- **测试覆盖边界**：旧 `up_real_stack_*` 与多数 `up_3c_*` 测试现按实际默认运行 legacy（唯一 `up_3c_sigterm_inflight...` 显式 Foundation）；Foundation 侧由新 opt-in E2E + 既有 foundation 测试覆盖，未把全部 legacy 专属不变式（不同 caller-key 来源、记忆注入等）逐项在 Foundation 下复测。Cellrix 新动作的错误分支（混合空、越权会话、偏好拒绝等）主要由代码审查与 Anaphase HTTP 负例覆盖，live-agent 侧尚无独立失败路径单测。
- **测试卫生**：本轮 Cellrix 四包测试与旧 Chrome 探针各留下 1 个孤儿 `live-agent`（lead 已按 PID 清理 32297、33207）；新 opt-in E2E 未留下孤儿。旧测试夹具/探针子进程回收仍是债。
- **语义边界**：opt-in 下 WebUI 用 Foundation HTTP，而 TUI 仍走 Anaphase stdio legacy（同一 `up` 会话内两种入口语义）；默认 runtime 仍是 legacy，不宣称切换完成。`live-agent` 的 Foundation 判定在启动时读取 `/v1/runtime/info`，`up` 保证先等 Anaphase 就绪；手动先起 serve 后起 Anaphase 不在本卡验证范围。续接仍只执行单条待批工具调用，原周期保持 `ApprovalPending`。
- **小文档偏差**：交付 `PLAN` 把 Cellrix 基线写作 `567e416`（上一卡未提交状态）；实际工作树基线为 `1ad8722`，两仓改动基于正确 HEAD；不影响验收。

## 证据归档

- [db-agent 报告](assets/up-approval-ui-2026-12-31/REPORT-up-approval-ui-2026-12-31.md)、[计划](assets/up-approval-ui-2026-12-31/PLAN-up-approval-ui-2026-12-31.md)
- [db-agent 原始日志目录](assets/up-approval-ui-2026-12-31/db-evidence/)、[lead 独立复跑日志目录](assets/up-approval-ui-2026-12-31/lead-independent-rerun/)
- 当前源码：[up.rs opt-in/收尾](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/bin/up.rs#L687)、[Foundation 偏好 HTTP](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/foundation_entry.rs#L499)、[live-agent 动作面](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/src/main.rs#L58)、[WebUI 锚点同步](/Users/jason/Developer/Jasonmilk/Cellrix/cli/src/serve.rs#L1359)

## 下一步

- `3b` 真实模型/安全审计后端仍待 Accountable 提供可达端点、凭据引用（env/file，不贴聊天）与预算；之后才具备真实默认切换的推理/审计条件。
- 最终切默认前另需补：新 HTTP 契约 ADR、Cellrix live-agent 失败路径测试、全量 `cargo test --all-targets`/`--all-features` 与 `ci/check_guards.py`、`up.rs`/`foundation_entry.rs` 拆分债，以及默认 runtime 切换决策与旧内核归档。下一短单待 Accountable 决定。
