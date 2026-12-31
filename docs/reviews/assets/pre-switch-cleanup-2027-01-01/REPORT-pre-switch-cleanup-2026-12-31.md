# 证据卡：pre-switch-cleanup-2026-12-31

## 状态与边界

- 任务卡：`db-agent-handoff-pre-switch-cleanup-2026-12-31.md`
- 冻结计划：`PLAN-pre-switch-cleanup-2026-12-31.md`
- 可写仓：`anaphase-helix@cbc7d2b`、`Cellrix@86c212e`；**未 commit / push / merge**。
- 只读仓 `helix-tentacle`、`Tuck`、`helix-mind`、`FlowModus` 均 clean（`git status --porcelain` 均为 0 行）。
- 未改默认 runtime、未切默认、未接 3b 真实模型/审计；未改 `up.rs`/`foundation_entry.rs` 结构。

## P1 正式 HTTP 契约 ADR（Draft）

- 新增 `anaphase-helix/docs/decisions/ADR-0058-approval-and-model-preference-http-contract.md`（207 行），状态 **Draft**（未自签 Active）。
- 覆盖：`/v1/chat` Foundation Critical 428 pending 公开字段与无 handle；`POST /v1/approvals/resume` 仅收 `request_id` 与 400/403/404/409/428/500/502/503/200 语义、执行后 journal 失败保持 HTTP 500 + `executed=true` + 结果 + `journal_error`；`GET/POST /v1/model-preference` 四模式/严格拒绝/存储/新会话草案与 root 续聊；安全边界如实写明 CAP 监听 `0.0.0.0:<cap_http_port>`、未绑定态 `verify_bearer` open、`/v1/health` 免鉴权，不宣称 remote 安全；已知语义边界（仅 Foundation、续接仅执行单条工具调用、原周期仍 `ApprovalPending`、无 approve/deny/freeze API、无 handle 泄漏）。
- 索引：`docs/decisions/README.md:81` 追加 0058 `Draft` 行。
- `python3 ci/check_adr_refs.py`：exit 0，501 处引用全部可解析（0 悬空/未知）。

## P2 ApprovalRegistry TTL/容量上界

- `anaphase-helix/src/runtime/approval.rs`
  - `:165` `APPROVAL_CONSUMED_TTL_MS = 10*60*1000`；`:167` `APPROVAL_PENDING_CAPACITY = 1024`；`:168` `APPROVAL_CONSUMED_CAPACITY = 4096`。
  - `:239` 纯 `prune(now_ms) -> (usize, usize)`：清过期 pending（跳过 in-flight）与过期/超容量 consumed。
  - `:246` `remember` 先 prune 再查重/容量，pending 满返回具名 `approval_registry_pending_capacity_exceeded`。
  - `:297` `begin_resume_at(request_id, now_ms)`：过期 pending 清理后返回 `approval_continuation_unknown`（404），**不触达 Tentacle**；未过期重复/已消费仍 409；in-flight 不被清理。
  - `:395` `consume_terminal` 同一把锁内释放 in-flight、删 pending、插 consumed 时间戳并 prune。
- 新增单测 `src/runtime/approval_tests.rs:548/576/639`：过期 pending 不达 Tentacle；consumed TTL/容量上界后回落 unknown；in-flight 过期 prune 存活且只完成一次。
- 既有 E2E 过期断言同步为 handoff 新契约：`tests/up_tool_catalog_e2e.rs:3153-3170` 期望 404 `approval_continuation_unknown`、`executed=false`、无副作用。
- 证据：`cargo test --lib runtime::approval` → 12 passed / 0 failed（`/tmp/approval_unit_with_ttl_tests.log`）。

## P3 Cellrix live-agent 动作失败/边界测试

- 新增 `Cellrix/live-agent/tests/webui_actions_failures.rs`（本地 HTTP stub + 真实 `live-agent --mode stdio`）：
  - `:227` manifest 仅四个真实动作 `resume_approval`/`resume_session`/`send_message`/`set_model_preference`，无 status/steer_message/approve/deny/freeze；`resume_approval` 参数仅 `request_id`。
  - `:249` `resume_session`：非对象、未知字段、新参数与 legacy `index` 混用、缺字段、半空、非法类型/控制字符/超长；未知 conversation、period 不属于 root、`/v1/sessions` 不可用；失败不改锚点；空/空清锚点且不读 sessions；`{conversation_id, period_id}` 与 legacy index 均落到真实 period；legacy index 解析 root 供偏好请求使用。
  - `:362` `set_model_preference`：14 类非法参数、未选中会话却带 conversation_id 本地拒绝且 0 POST；四种 mode 成功请求体 canonical 且每次有效请求严格 1 次 POST；显式 root 不匹配本地拒绝；上游 404/503/坏 JSON/`ok:false`/缺 ok/回显 conversation_id 或 mode 不一致/default 非 null 回显均具名失败，mismatch `recoverable=false`，失败不改锚点。
- 证据：`cargo test -p live-agent --test webui_actions_failures` → 3 passed / 0 failed（`/tmp/live_agent_actions_test.log`）。

## P4 /v1/health 短 TTL 缓存与并发合并

- `anaphase-helix/src/health.rs`
  - `:175` `HEALTH_CACHE_TTL = 3s`；`:186` `HealthCache`；`:204` `with_ttl`（测试可配）；`:217` `checks(&cfg)` 使用 Mutex+Condvar single-flight：TTL 内返回快照，过期/冷启动仅一个调用者真实 `health::checks(cfg)`，其余共享结果；刷新成功替换快照；失败/panic 清旧快照与 in-flight。
  - `:125` 原 `checks(cfg)` 保留为真实探测；`gate_ok` 未改，仍每次真实 probe。
- `anaphase-helix/src/main.rs:119` 创建共享 `health_cache`，`:531-540` `/v1/health` 走 `spawn_blocking(move || cache.checks(&acfg))`，外部 JSON 字段未变。
- 新增 `tests/health_probe_cache.rs:222/264/296`：TTL 内一次 probe/审计行、过期与失败后重新真实探测且不报 governed、并发冷请求合并为一次、`gate_ok` 每次调用真实探测。
- 证据：`cargo test --test health_probe_cache` → 3 passed / 0 failed（`/tmp/health_probe_cache_test.log`，最终全量日志同绿）。

## P5 孤儿 live-agent 清理

- `Cellrix/cli/tests/serve_approval_flow.rs:154` `KillOnDrop`：`:194` serve `process_group(0)` 独立进程组；Drop 对 `-pgid` 先 SIGTERM、有界等待、再 SIGKILL，最后 wait；`:474` 测试结束扫描 `ps` 断言该 serve pid 及其进程组无存活，且无本次 stub endpoint 的 live-agent。
- `Cellrix/tools/approval_ui_probe.js:113` serve、`:194` Chrome 均 `detached: true`；`:196` `terminateGroup` 对进程组 SIGTERM→等待退出→SIGKILL；`:224` async `cleanup` 在成功/失败路径 await 清理 chrome、serve 组与 stub，并移除临时 user-data-dir。
- 证据：`cargo test -p cellrix-cli --test serve_approval_flow` → 1 passed / 0 failed（`/tmp/serve_approval_flow_test.log`）；`node tools/approval_ui_probe.js` → exit 0，全部检查 ok（`/tmp/approval_ui_probe.log`）。本次修复后运行探针/测试并扫描 `ps`，无新增 live-agent/serve 孤儿；系统上存在更早日期遗留的旧测试进程（如 15 天前 cellrix-cli/live-agent、22 小时前 anaphase），非本次运行产生，未误杀。

## P6 完整门禁与行预算

### Anaphase

- **单命令全量**：`cargo test --all-targets` → **exit 0；67 suites，693 passed，0 failed，27 ignored**；日志 `/tmp/anaphase_full_final.log`。
- 串行 ignored 真栈 E2E：`cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1` → **14 passed / 0 failed / 0 ignored / 2 filtered out，exit 0**；日志 `/tmp/up_tool_catalog_e2e_ignored_v2.log`。
- `ci/check_line_budget.py --root .` → exit 0（PASS ratchet held；8 个过期 waiver 仅 WARN）；`ci/check_adr_refs.py` → exit 0；`ci/check_ci144_profile.py` → exit 0（8 declarations: absent=5, adopted=1, deviated=2, rejected=0, withdrawn=0）。
- `ci/check_guards.py` 全量 → **exit 0**，**13/13 guard(s) verified**；耗时 1377s（超 240s 预算 WARN，按 handoff 可接受），`CI7-SUMMARY` 记于 `/tmp/check_guards_final.log`。
- `git diff --check` → exit 0。

### 行预算登记

- 先在 `ci/pits.toml:320` 新增 pit `PRE-SWITCH-CLEANUP`，未手改 `ci/ratchet.gen.toml`。
- `ci/baseline.toml`：`src/runtime/approval.rs` seed 537→647；`src/health.rs` fix cap 保持 79，新增 `src/health.rs` split_window 57（199 ratchet + 79 fix = 278，实测 335）；`src/` split allowance 2781→2846（实测 direct src 7743）；均附实测理由。

### Cellrix（已知基线红，不称全绿）

- **全 workspace**：`cargo test --all-features --no-fail-fast` → **exit 101；103 suites，767 passed，3 failed，8 ignored**；日志 `/tmp/cellrix_all_features_nofailfast.log`。失败均位于本次未改动路径：
  1. `cellrix-cli --test cfg_marker_reaches_the_real_screen`：`a_broken_config_is_visible_on_the_real_screen`（真 PTY 屏幕未含 marker；该测试文件与 cli 源码均未改；commit `b9e71ba` 已记录 PTY flake）。安静环境单独复跑 `2 passed / 0 failed`（`/tmp/cellrix_rerun_cfg_marker_reaches_the_real_screen.log`）。
  2. `cellrix-transport --test p3_pty_contracts`：`c1_signal_forwarding_reaches_the_process_group`，4 passed / 1 failed；单独复跑同样失败（`/tmp/cellrix_rerun_p3_pty_contracts.log`）。
  3. `cellrix-transport --test pty_child_resets_ignored_signals`：`a_pane_child_resets_signals_that_the_parent_ignores`，0 passed / 1 failed；单独复跑同样失败（`/tmp/cellrix_rerun_pty_child_resets_ignored_signals.log`）。
  - 2、3 为 `cellrix-transport` 未改动测试/源码的既有 PTY 失败；本次未删断言、未改绿。
- `git diff --check` → exit 0。

## 改动文件

- `anaphase-helix`（未提交，10 项 status）：
  - `M ci/baseline.toml`、`M ci/pits.toml`
  - `M docs/decisions/README.md`、`?? docs/decisions/ADR-0058-approval-and-model-preference-http-contract.md`
  - `M src/runtime/approval.rs`、`M src/runtime/approval_tests.rs`
  - `M src/health.rs`、`M src/main.rs`
  - `M tests/up_tool_catalog_e2e.rs`、`?? tests/health_probe_cache.rs`
- `Cellrix`（未提交，3 项 status）：
  - `M cli/tests/serve_approval_flow.rs`
  - `M tools/approval_ui_probe.js`
  - `?? live-agent/tests/webui_actions_failures.rs`

## 已知边界

- `/v1/health` 缓存只影响健康展示响应，不缓存 `gate_ok`/推理 gate/安全授权；TTL 固定 3s 常量。
- 审批 428/续接仍仅 Foundation runtime；续接仅执行单条工具调用，原周期仍 `ApprovalPending`，无最终回答/终态；无 approve/deny/freeze API；handle 不落盘不泄漏。
- 行预算 8 个过期 waiver 维持原 WARN，未在本次扩权/清理。
- 本卡完成不等于默认切换；3b 真实模型/审计仍待端点、凭据引用与预算。
