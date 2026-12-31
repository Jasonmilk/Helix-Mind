# 证据卡：`up` WebUI 显式 opt-in 接入 Critical 审批用户面与动作面对齐（2026-12-31）

## 结论

按目标卡完成。未 opt-in 时 `up` 保持默认 legacy（主 Anaphase runtime + WebUI = 旧 Anaphase stdio）；设置 `ANAPHASE_RUNTIME=foundation` opt-in 后，主 Anaphase 走 Foundation，WebUI 通过真实 `cellrix-cli serve --exec "<live-agent 绝对路径> --mode stdio http://127.0.0.1:<snapshot_port>"` 启动，动作面补齐为四个真实动作，真实 Chrome + 真 PTY 全栈 E2E 通过。

未 commit / push / merge。两仓工作树待 lead 独立验收；四只读仓均 clean 且 HEAD 与目标卡基线一致：

| 仓库 | HEAD | status |
|---|---|---|
| `anaphase-helix`（可写） | `1a45052` | 5 个 M + `tests/model_preference_http.rs`、`tools/up_approval_ui_probe.js` 未跟踪 |
| `Cellrix`（可写） | `1ad8722` | 2 个 M + `live-agent/src/webui.rs` 未跟踪 |
| `helix-tentacle`（只读） | `7c94999` | clean |
| `Tuck`（只读） | `b2389ce` | clean |
| `helix-mind`（只读） | `54fff92` | clean |
| `FlowModus`（只读） | `94d5f22` | clean |

## 改动文件与关键行号

### anaphase-helix

- `src/bin/up.rs`
  - `foundation_web_opt_in()`（`687`）复用 `validate_runtime_mode()`，非法值 `up_runtime_invalid` fail-closed。
  - `resolve_live_agent_bin()`（`695`）/ `validate_live_agent_bin()`（`703`）/ `live_agent_exec_command()`（`731`）：解析 `HELIX_LIVE_AGENT` 或 `<workspace>/Cellrix/target/debug/live-agent`，启动任何子进程前校验存在/文件/可读/Unix 可执行位，并 `canonicalize` 为绝对路径 shell-quote；缺失等具名错误并给 `cd Cellrix && cargo build -p live-agent` 提示。
  - `main()` 早期解析 opt-in（约 `834`）并写入日志（`946`）；WebUI 启动块（约 `1204-1229`）opt-in 时 `--exec live-agent … http://127.0.0.1:<snapshot_port>`，默认仍 `anaphase_launcher`；未改 TUI 路径。
  - `stop_cellrix_group()`（`345`）：向 WebUI 整进程组发 SIGTERM，主进程退出且 `process_group_alive(pgid)==false` 才返回 clean；超时才 SIGKILL 并确认整组消失，修复 `live-agent` 不随 stdin EOF 退出导致 `up` SIGKILL/exit 4。单测 `stop_cellrix_group_gracefully_signals_descendants_in_same_group`（`1571`）覆盖同组子孙进程。
- `src/foundation_entry.rs`
  - `ConfigRoutePort.preference_root`（`162`）、`conversation_root_for_period()`（`263`）、续聊时解析会话根（`285-288`），修复 Foundation 续聊按 conversation root 加载模型偏好。
  - 新增 `http_model_preference_get()`（`499`）/`http_model_preference_set()`（`532`），严格校验 `default|auto|group|manual` 字段组合并复用 `model_preference` 持久化。
- `src/main.rs`：注册 `GET/POST /v1/model-preference`（`574`）。
- `tests/model_preference_http.rs`（新建）：3 个真实 HTTP 测试。
- `tests/up_fail_closed.rs`：新增 opt-in 缺失/不可执行 live-agent 与非法 runtime 3 个负例（`295/321/349`）。
- `tests/up_tool_catalog_e2e.rs`
  - `apply_up_env` 默认不设 `ANAPHASE_RUNTIME`、移除 `HELIX_LIVE_AGENT`；旧全栈回归现真实覆盖默认 legacy，并断言 `/v1/runtime/info == legacy` 与 legacy 日志。
  - 新增路由/LLM doubles、QuickJS 沙箱 Critical 探针插件，以及 `up_foundation_opt_in_webui_real_stack_and_chrome_approval_e2e`（`3240`）。
  - 旧默认测试的响应/事件断言按 legacy 合同校准：legacy 无 Foundation `journal_path`/`memory_node_ids`，改用 session events（`tool/result`、`verdict/status=Met`、`context/inject` 真实 Mind 节点）+ Tuck audit `"decision":"pass"` 取证；mock LLM 对 `numbers` 声明原生 `expect=numbers` 以覆盖 legacy criteria 的 `Met` 路径。
- `tools/up_approval_ui_probe.js`（新建）：真实 headless Chrome/CDP 探针 + `/usr/bin/expect` 真 PTY operator。

### Cellrix

- `live-agent/src/webui.rs`（新建）：读取真实 `/v1/sessions`、`/v1/events?id=`、`/v1/model-preference`，构造 `sessions` / `status`（`conversation_root`、`period_anchor`、`model_preference`、`active_model`）/ 顶层 `conversation`，含 4 个单测。
- `live-agent/src/main.rs`：manifest 仅暴露 `send_message`、`resume_session`、`set_model_preference`、`resume_approval`；`handle_resume_session`（`942`）支持 `{conversation_id, period_id}` 并校验真实归属、保留 `{index}` 兼容；`handle_set_model_preference`（`1036`）单次 POST 并校验 canonical 回显；`refresh_and_push`（`1177`）在每次动作返回前刷新快照；`foundation_mode`（`1604`）仅在 `/v1/runtime/info == foundation` 启用；续接成功后锚点更新为 `outcome.period_id`。
- `cli/src/serve.rs`：tick 同步 status 的 `conversation_root` / `period_anchor`（`1359-1360`），F5 恢复同一锚点；上一卡三条 UI 硬要求保持（500+`executed=true` 醒目告警且无“重试”、428/resume 字段转义、续接按钮 in-flight disabled）。

## 验证命令、退出码与日志

| 命令 | exit | 结果 | 原始日志 |
|---|---:|---|---|
| `cargo test --lib` | 0 | 398 passed / 0 failed | `/tmp/anaphase_lib_final.log` |
| `cargo test --bin up` | 0 | 16 passed / 0 failed | `/tmp/anaphase_up_unit_final.log` |
| `cargo test --test up_fail_closed` | 0 | 9 passed / 0 failed | `/tmp/anaphase_up_fail_closed_final.log` |
| `cargo test --test model_preference_http` | 0 | 3 passed / 0 failed | `/tmp/anaphase_model_pref_final.log` |
| `cargo test --test foundation_main_path` | 0 | 5 passed / 1 ignored | `/tmp/anaphase_foundation_main_final.log` |
| `cargo test --test up_tool_catalog_e2e` | 0 | 2 passed / 14 ignored | `/tmp/anaphase_up_e2e_fast_final.log` |
| `cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1` | 0 | 14 passed / 0 failed | `/tmp/anaphase_up_e2e_ignored_final.log` |
| `cargo test --test up_tool_catalog_e2e up_foundation_opt_in_webui_real_stack_and_chrome_approval_e2e -- --ignored --nocapture` | 0 | 1 passed | `/tmp/up_optin_e2e_final.log` |
| `cargo test -p cellrix-protocol -p live-agent -p cellrix-ui -p cellrix-cli` | 0 | 599 passed / 0 failed / 6 ignored | `/tmp/cellrix_up_tests_final.log` |
| `git diff --check`（两仓） | 0 | 无空白错误 | 上述命令内 |

## 真实全栈 E2E 证据

`up_foundation_opt_in_webui_real_stack_and_chrome_approval_e2e` 使用真实 `up` + Tuck + Tentacle + Anaphase Foundation + `live-agent` + `cellrix serve` + 真实 Chrome + `/usr/bin/expect` 真 PTY operator；日志 `/tmp/up_optin_e2e_final.log`：

- `up_approval_ui_e2e ok`
- `root_a=run-a8d655bfeb27d849-p006b36416b000000`、`root_b=run-a8d655bfeb27d849-p006b36416c000001`
- `route_modes=[manual, manual, manual]`（真实 FlowModus 路由请求按偏好生效）
- 探针检查全通过（8 项）：
  1. 四个真实动作端到端执行；`status`/`steer_message`/`approve`/`deny`/`freeze` 负向请求全部 403 `undeclared_action`
  2. 模型选择器 `group→auto→manual→default→manual` 5 次真实 `set_model_preference` 保存成功
  3. 首轮 `manual_exact`；新会话 `config_default`；侧边栏 `resume_session` 恢复 root A / period A1 / manual 偏好
  4. 428 pending 卡出现；复制 operator hint 仅复制文本且 0 HTTP
  5. 真实 PTY 执行复制出的 operator 命令批准成功；输出无 handle
  6. 双击“续接此工具”只产生一次 POST `{request_id}`；返回 200 / “续接执行完成” / 只完成单条待批工具调用边界说明
  7. 页面刷新恢复 root A 与 resumed period anchor，侧边栏 active 一致
  8. 后续 Turn 仍留在 root A、仍走 `manual_exact`、创建新 period

E2E 内断言覆盖：opt-in 日志、`/v1/runtime/info == foundation`、真实子进程链、Tuck audit pass、事件含 `approval_resumed` 与工具结果 `{"applied":"alpha"}`、扫描运行树/探针输出无 `apv_` / `x-tentacle-approval-handle` 泄漏、无 gate secret 泄漏、SIGTERM 后整组清理与端口关闭（`up` exit 0）。

默认 legacy 回归由 `up_real_stack_*` / `up_3c_*` ignored E2E 覆盖：`/v1/runtime/info == legacy`、日志 `WebUI 传输: legacy 默认`、不含 opt-in 文案、旧 Anaphase stdio WebUI 可用、真实 Tentacle 工具目录 + Tuck audit pass；`up_3c_sigterm_*`、`up_fail_closed` 9 项全绿。

## 边界与已知缺口

- 默认 `up` 仍是 legacy：只有显式 `ANAPHASE_RUNTIME=foundation` opt-in 后主 Anaphase 才走 Foundation，且只有 Foundation 路径会产生 428 / 审批卡；opt-in 下 WebUI 走 live-agent HTTP，TUI 仍走原 Anaphase stdio launcher（本卡未改 TUI 语义）。
- 续接仍只执行单条待批工具调用；原周期保持 `ApprovalPending`，不会自动生成最终回答/恢复整计划，UI 与探针均保持该边界文案。
- 本卡未跑耗时约 907s 的全量 `ci/check_guards.py`；P5 规定的两仓回归、真实 E2E、`git diff --check` 已按上表完成。
- 未 commit / push / merge，所有改动保留在两仓工作树。
