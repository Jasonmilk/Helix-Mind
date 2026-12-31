# 切默认前收尾 A 验收：ADR-0058 Active、审批注册表 TTL/容量、health 探针缓存、失败单测与孤儿清理（2027-01-01）

- **状态**：`ACCEPTED_AND_MERGED`（**ADR-0058 已由 Draft 转 Active**；未接 3b、未切默认、未部署、未 push）。**重要未决**：Cellrix 全 workspace `--all-features` 在 db-agent 环境仍 exit 101（3 个 PTY/环境相关失败，lead 静默单项复跑 3/3 通过，全量未重跑）；新登记 **SD-09 Anaphase CAP HTTP 暴露面 OPEN**。
- **执行 owner**：db-agent；**独立验收 / 合入 / ADR Active 转换**：lead。
- **目标卡**：[db-agent-handoff-pre-switch-cleanup-2026-12-31.md](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-pre-switch-cleanup-2026-12-31.md)
- **合入**：`anaphase-helix rs@b98ddf6`（基线 `cbc7d2b`；10 files，+915 / −22；含 ADR-0058 与 lead 转 Active/补登记）、`Cellrix rs@c970462`（基线 `86c212e`；3 files，+651 / −9）。只读仓未改且 clean：`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind 5b2de62`（本记录提交前）、`FlowModus 94d5f22`。

## 验收内容与独立复核

1. **ADR-0058（P1）**：新增 [ADR-0058](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0058-approval-and-model-preference-http-contract.md)（209 行），覆盖 428 pending 公开字段、`POST /v1/approvals/resume` 全状态、`GET/POST /v1/model-preference` 四模式/严格拒绝/草稿与 root 续聊，以及本机安全边界。lead 复核后转为 **Active**（2027-01-01），并在 §3.5 记入实际 TTL/容量常量（pending 1024、consumed 4096、consumed TTL 10 分钟；满容量 `approval_registry_pending_capacity_exceeded` 不驱逐有效 pending），索引行同步 Active。`python3 ci/check_adr_refs.py` **exit 0（501 处引用，0 悬空/未知）**。
2. **ApprovalRegistry TTL/容量（P2）**：pending 过期（按 `expires_at_ms`）不再触达 Tentacle；consumed TTL/容量上界后回落 404 `approval_continuation_unknown`；in-flight 不被 prune。既有 E2E 过期断言从 403 `tentacle_approval_denied` 同步为新契约 404 `approval_continuation_unknown`（executed=false、无副作用），ADR 已明确记录这一语义变化。lead 复跑 `cargo test --lib runtime::approval` → **12 passed / 0 failed**；全量 `cargo test --all-targets` 也通过。
3. **live-agent 失败分支单测（P3）**：新增 `Cellrix/live-agent/tests/webui_actions_failures.rs`，真实 live-agent + 本地 HTTP stub 覆盖两个动作的非法参数、未知字段、混合空/越权会话、/v1/sessions 不可用、上游 404/503/坏 JSON/回显不一致、单次 POST、锚点不变与四动作 manifest。lead 复跑 **3 passed / 0 failed**。
4. **`/v1/health` 探针缓存（P4）**：加入 3s single-flight `HealthCache`，只包 `/v1/health` 路由；`gate_ok` 仍每次真实探测，安全/审批/路由判定不缓存；对外 JSON 顶层键不变。lead 复跑 `cargo test --test health_probe_cache` → **3 passed / 0 failed**（TTL 内一次 probe/审计行、并发合并、过期/失败不保持 governed、`gate_ok` 每次探测）。
5. **孤儿清理（P5）**：`serve_approval_flow` 与旧 `tools/approval_ui_probe.js` 改为独立进程组 + SIGTERM→等待→SIGKILL，并加入/执行退出后扫描。lead 复跑：`serve_approval_flow` **1 passed**，旧 Chrome 探针 **exit 0（10 项检查）**；运行前后孤儿 `live-agent` 清单不变（仍为 12 个更早的旧进程，**NEW_ORPHANS 为空**，见 [孤儿扫描](assets/pre-switch-cleanup-2027-01-01/lead-independent-rerun/lead-preswitch-orphan-scan.log)）。
6. **完整门禁（P6）**：
   - Anaphase 单命令 `cargo test --all-targets`：**exit 0，67 suites，693 passed / 0 failed / 27 ignored**（lead 独立复跑，[日志](assets/pre-switch-cleanup-2027-01-01/lead-independent-rerun/lead-preswitch-all-targets.log)）。
   - ignored 真栈 E2E：`cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1` → **14 passed / 0 failed，exit 0**（lead 独立复跑，[日志](assets/pre-switch-cleanup-2027-01-01/lead-independent-rerun/lead-preswitch-e2e-ignored.log)）。
   - `ci/check_line_budget.py --root .` → **exit 0**（`PRE-SWITCH-CLEANUP` pit；approval seed 537→647、health fix 79 + split 57、`src/` allowance 2781→2846）；`ci/check_ci144_profile.py` → exit 0；两仓 `git diff --check` → exit 0。
   - `ci/check_guards.py`：db-agent 全量 **13/13 guards verified，exit 0**（1377s，超 240s 预算仅 WARN，[日志](assets/pre-switch-cleanup-2027-01-01/db-evidence/check_guards_final.log)）；lead 未重跑 1377s，但复核 13 个当前 anchor 仍全部唯一（[日志](assets/pre-switch-cleanup-2027-01-01/lead-independent-rerun/lead-preswitch-guard-anchors.log)）。
   - Cellrix 新测试独立复跑：`webui_actions_failures` **3 passed**、`serve_approval_flow` **1 passed**；旧探针 **exit 0**。
   - **Cellrix 全 workspace `--all-features --no-fail-fast`（db-agent 日志）**：exit 101；103 suites，**767 passed / 3 failed / 8 ignored**。3 项失败均在本次未改动路径：
     - `cellrix-cli::cfg_marker_reaches_the_real_screen::a_broken_config_is_visible_on_the_real_screen`：PTY 屏幕取样 flake；lead 安静环境单项复跑 **2 passed**。
     - `cellrix-transport::p3_pty_contracts::c1_signal_forwarding_reaches_the_process_group`：lead 安静环境单项复跑 **5 passed**（含 c1）。
     - `cellrix-transport::pty_child_resets_ignored_signals::a_pane_child_resets_signals_that_the_parent_ignores`：lead 安静环境单项复跑 **1 passed**。
   三项测试与其 transport/cli 源文件均未在本卡改动；结合 db-agent 当时复现失败与 lead 安静环境复跑通过，属**环境/时序相关 PTY 测试不稳定**，不能据此声称 Cellrix 全量绿。最终切默认前仍需一次可靠的 Cellrix 全量绿或明确接受该测试环境边界。

## 验收中发现 / 登记的事项

- **新安全债务 SD-09（OPEN，非本卡引入）**：ADR-0058 §5 如实披露并经 lead 代码核实：启用 CAP HTTP 时默认监听 `0.0.0.0:<cap_http_port>`；除 `/v1/bind/` 与 `/v1/health` 外走 `verify_bearer`，但 bind state 未绑定时 `verify_bearer` 直接 `Ok(())`（无逐请求认证）；`/v1/health` 免鉴权。因此 `/v1/chat`、`/v1/approvals/resume`、`/v1/model-preference` 等 CAP 路由在未绑定/非可信网络中不具请求认证边界。已记入 [SECURITY-DEBTS](/Users/jason/Developer/Jasonmilk/helix-mind/docs/helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md) SD-09。**这不是本卡或 ADR 引入/解决的漏洞**；默认切换或非可信网络部署前须由 Accountable 裁决处理或明确接受“本机/可信网络”边界。
- **ADR Active 不代表该安全边界被接受**：Active 只固定已实现 HTTP 合同与已披露边界；不得据此宣称 remote/生产安全。
- **覆盖边界**：HealthCache 由独立测试覆盖，`main.rs` 路由包装由编译/代码审查确认，未另跑完整 main 的 HTTP 级 TTL 计数测试；pending 容量满的内部错误有单测（`approval_registry_pending_capacity_exceeded`），未做 HTTP/全栈容量压力测试，其失败路径沿用既有 blocked-step 处理。
- **ADR/行预算**：ADR-0058 已 Active；行预算按 `AGENTS.md` 在 `ci/pits.toml` 登记 `PRE-SWITCH-CLEANUP`、更新 `ci/baseline.toml`，未手改 `ratchet.gen.toml`；`up.rs`/`foundation_entry.rs` 结构拆分仍按计划后置。
- **未做**：未接 3b 真实模型/审计（仍待可达端点、凭据引用、预算）；未切默认 runtime/旧内核归档；未部署；未 push 本轮新提交。

## 证据归档

- [db-agent 报告](assets/pre-switch-cleanup-2027-01-01/REPORT-pre-switch-cleanup-2026-12-31.md)、[计划](assets/pre-switch-cleanup-2027-01-01/PLAN-pre-switch-cleanup-2026-12-31.md)
- [db-agent 日志目录](assets/pre-switch-cleanup-2027-01-01/db-evidence/)、[lead 独立复跑日志目录](assets/pre-switch-cleanup-2027-01-01/lead-independent-rerun/)
- 关键源码/文档：[ApprovalRegistry TTL/容量](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/runtime/approval.rs#L165)、[HealthCache](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/health.rs#L175)、[ADR-0058 Active](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0058-approval-and-model-preference-http-contract.md)、[live-agent 失败测试](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/tests/webui_actions_failures.rs)

## 下一步（待 Accountable 决定）

- `3b` 真实模型/安全审计仍待 Accountable 提供可达端点、凭据引用（env/file，不贴聊天）与预算；未就绪则不能做真实默认切换验收。
- 默认切换前另需：对 **SD-09** 做修复或明确的边界接受；Cellrix 全 workspace 取得一次可靠全量绿（解决/隔离 3 个 PTY 环境失败）；最终切默认前再跑完整门禁与旧内核归档决策。
