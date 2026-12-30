# default-switch-3c 返修交付卡：四类阻断项修复与重新验证（2026-12-31）

- 状态：**返修完成，停在本地工作树等待验收**；未 commit/push/merge。仅改 `anaphase-helix`（HEAD `845e984`）；只读五仓 `helix-tentacle@7c94999`、`Tuck@b2389ce`、`helix-mind@94a64be`、`Cellrix@567e416`、`FlowModus@94d5f22` 均 clean。未改 B17 权威条目、安全总账、live/真实凭据；3b 仍等待真实审计/模型后端，未切默认 runtime。
- 返修计划：`PLAN-default-switch-3c-rework-2026-12-31.md`（先计划后推进）。
- 针对上一轮退回的四类阻断项逐项修复，并处理了 `TUCK_GATEWAY__AUDIT_PATH`、`ci/pits.toml` B17 摘要、`stop_cellrix_group` SIGKILL 后确认组消亡三个非阻断项。

## 1. 四类阻断项修复

### ① CI guard 门：manifest/tag 对齐，`ci/check_guards.py` exit 0

- `ci/guards.toml`：
  - 退役 `governed-is-dead`、`undefined-names-stay-loud`，写明 2026-12-31 退役理由（两条前提都有真实来源，旧“无来源/幽灵名”断言删除，由新守卫接管）。
  - 新增 5 条有效守卫：`governance-states`（`governance.rs:427` unknown 分支）、`probes-false-never-governed`（`governance.rs:338`）、`audit-growth-required`（`governance.rs:384`）、`auth-failure-blocks`（`governance.rs:372-373`）、`gate-probe-not-tcp`（`health.rs:184`）。
  - 修复既有漂移：`hitl-error-blocks` 锚点更新到当前 `GateAdmission` fail-closed 分支（`src/run_cycle/safety_gate.rs:104-105`，变异体可编译且方向 fail-closed→fail-open）；`config-fields-classified` 锚点去掉 `bind_state_path` 后唯一命中，且测试 `every_option_config_field_is_classified` 已带 `// guards: config-fields-classified`。
  - 全部 guard tag 均在 `#[test]` 之上；`check_guards.py` 校验通过。
- `ci/pits.toml` B17 摘要同步为两条前提 `tuck_endpoint capability or Tuck audit_path`，并注明未满足/未验证必须 ungoverned，不能靠裸 TCP/未探测 check 报 governed。
- 读数：`python3 ci/check_guards.py` **exit 0，13 guard(s) verified**（每条声明变异使指定测试变红、可编译、恢复后绿）；日志含 WARN 856s > 240s 预算，仅为耗时告警不失败（`evidence/default-switch-3c-rework/ci-check-guards.log`）。

### ② B17 治理真实能力探测，裸端口不再报 governed

- `src/governance.rs` 仍保留两条真前提 `PRECONDITIONS=2`（`:31`），`unlocated_preconditions()` 为空；状态机 `unmet → ungoverned`、`unknown → indeterminate`、否则 `governed`（`:425-431`）。
- **端点能力而非端口**：
  - `probe_gate_route`（`:73`）只读 GET `/v1/security/gate`；真实 Tuck 返回 `405 + Allow: POST` 视为路由存在；也接受 2xx 且 JSON 含字符串 `decision` 的 gate-shaped 响应；裸 TCP、404、普通 200 JSON、无响应均失败。
  - `probe_gate_decision`（`:127`）用现有 `HttpSecurityGate::with_token` 发真实 POST 鉴权探针（scope=`anaphase`，tool=`governance-capability-probe`）；`Pass/Reject/HitlRequired/Observed/HardOverride` 视为已认证 gate 能力成立；`AuthFailure`（缺 token/错 token/scope 不足）、`GateUnavailable`（503 等）、网络错误均记 `unmet["tuck_endpoint"]`。
  - `gate_available`（`:152`）被 `health::gate_ok`（`health.rs:182`）与 health `tuck` 检查（`health.rs:105`）共用，均不再用 `tcp_reachable` 冒充 Tuck gate；裸 TCP listener 会令 `gate_ok` Err、health `tuck.ok=false`、`governance.state=ungoverned`。
- **审计能力物理证明**：
  - `TUCK_GATEWAY__AUDIT_PATH` 为 Tuck 有效来源优先（非空覆盖 `[gateway].audit_path`，空/空白忽略回退文件，见 `read_tuck_audit_path_with_env` `:174`）；`tuck_config_path` 未配置且无 env 时保持 `unknown`（不复制 Tuck 默认）。
  - 先解析 audit source 并做无副作用可写检查（`audit_path_writable` `:251`；不存在文件找最近存在祖先目录）。只有 audit source 为 `Writable` 才对已配置端点发认证 POST；否则端点记 `unknown`（未认证验证，不发 POST），避免误称能力成立或污染审计。
  - POST 前后记录 audit 文件长度，用 `audit_grew`（`:292`）确认 Tuck 真正追加了探针行（`None→len>0` 或 `Some(b)→Some(a>b)`）；若 Tuck 返回 200/verdict 但文件未增长（模拟 Tuck 吞写入错误），给 `tuck_audit_path` 加 `unmet`（detail 含 `did not grow after authenticated gate probe`）→ `ungoverned`。
- **启动日志不再误报**：`warning()`（`:476`）改用 `status(cfg, true)` 真实探测；`probes=false` 时端点进 `unknown`，绝不 satisfied/不得 governed；旧 `tuck.invalid:1` 场景已由测试固定为告警 `ungoverned`。真实栈 `up` 启动日志中 governed 时无 warning。
- **health 与 governance 一致**：`health::checks` 仍将 `governance` 独立于 `ok`，但 `tuck` 检查和 `governance` 分别使用共享的真实能力探针；真实 Tuck 场景 `tuck` check 为 `gate capability verified (...)`，governance detail 为 `gate capability verified: reject` + `tuck_audit_path persisted a probe audit row`。未配置 `tuck_config_path` 的既有 `foundation_main_path` real E2E 保持 `indeterminate` 并告警，不冒充 governed。
- **测试**（`src/governance_tests.rs`，15 passed；`health::tests` 8 passed）：内嵌 `MockGate` 覆盖：
  - 裸 TCP / 非 Tuck 404 / 非 gate 200 → ungoverned；
  - audit 路径 `/dev/null/audit.chain`、目录、Tuck 返回 200 但 `PassNoAuditWrite` 文件不增长 → ungoverned（并断言不发/发了 1 次 POST）；
  - 缺 token 401、错 token 401、403、503 → ungoverned，不把认证失败当满足；
  - 空/缺失/坏 TOML/无 `gateway.audit_path` 审计源 → ungoverned；无 `tuck_config_path` 且端点路由可达 → indeterminate（不发 POST）；
  - `probes=false` → indeterminate，真实探针 → governed（校验 Bearer、audit 文件创建/增长）；
  - `TUCK_GATEWAY__AUDIT_PATH` 非空覆盖文件、空值忽略；
  - `warning` 对 ungoverned/indeterminate 告警、governed 不告警（含旧 `tuck.invalid:1` 场景）；
  - health 与裸 TCP 不健康；policy reject/hitl 仍证明已认证 gate 能力；config 字段分类。

### ③ SIGTERM/SIGINT 捕获提前，覆盖 HTTP 服务窗口与显式输入活跃周期

- 新增 `ShutdownSignal`（`src/shutdown.rs:74`，`:82 install`）：`unblock_shutdown_signals()` 后在 Tokio runtime 内注册 SIGTERM/SIGINT handler 与 watch channel，保留首个信号名供所有 waiter 复用。
- `src/main.rs:49` 在 stdio 分支之后、加载配置与 `build_agent` 之前立即 `ShutdownSignal::install()`；因此 HTTP listener 绑定/服务之前启动窗口已有 handler。
  - 启动阶段 `build_agent` 用 `tokio::select!` 与 `shutdown_signal.wait()` 竞争（`:65-73`），收到信号直接进入 `finish_http_shutdown` 并退出。
  - HTTP server `with_graceful_shutdown` 同时监听 oneshot 与 `ShutdownSignal`（`:848-856`）。
  - 空闲守护路径等待同一保留信号（`:896`）。
  - 显式 `--input`/`smoke_input` 活跃周期每轮 `agent.run_cycle` 用 `tokio::select!` 与信号竞争（`:942-948`），命中记录 `interrupted_by_signal`、break，打印 `Cognitive cycle interrupted by {signal} during an active period.`（`:978-979`，不再误报 completed / cycle-cap），随后进入同一 `finish_http_shutdown`、脱水与退出码路径。
- 真实进程测试：
  - 既有非 ignored `anaphase_3c_standalone_sigterm_and_sigint_log_drained_and_release_port` 通过（SIGTERM/SIGINT 均 exit 0、`shutdown_drained`、端口释放）。
  - 新增非 ignored `anaphase_3c_sigterm_during_active_explicit_cycle_drains_and_exits_zero`（`tests/up_tool_catalog_e2e.rs:2654`）：慢 LLM + 显式 `--input` + HTTP 开启，等端口开放且 LLM 收到请求（证明 HTTP 可服务且周期活跃）后发 SIGTERM；断言 exit 0、`shutdown_drained: signal=SIGTERM`、`Cognitive cycle interrupted by SIGTERM during an active period.`、`Shutting down... (SIGTERM)`、不出现 `Cognitive cycle completed successfully.`、端口关闭且无残留。实测通过（0.84s 量级）。

### ④ `up` 传播 Anaphase 非零退出码，不把 drain server error 归零

- `src/bin/up.rs`：
  - `stop_anaphase_gracefully`（`:279`）按 `status.code()` 打日志：0 为 graceful；3 保留原具名 drain timeout 文案；其他非零打印 `Anaphase stopped (nonzero exit code {code}: {status}) — propagating exit code {code}` 并返回该 code；信号死亡/强制杀死映射 3。
  - 纯函数 `anaphase_exit_code(own_exit, code)`（`:364`）：`!own_exit → 3`；`Some(0)→0`；`Some(c)→c`；`None→3`。`shutdown_stack`（`:408`）改用它，不再把 1 归零；随后依赖强杀只在退出码仍为 0 时置 4。
  - Cellrix 确认（非阻断项）：`stop_cellrix_group`（`:329`）返回 `(clean, confirmed_stopped)`；超时 SIGKILL 后最多等 5s 轮询 `process_group_alive(pgid)`；仍存活打印 `still alive after SIGKILL — descendants NOT confirmed stopped` 并 `(false,false)`；确认消失打印 `confirmed gone after SIGKILL` 并 `(false,true)`；正常路径 `(graceful,true)`；无进程 `(true,true)`。
  - `shutdown_stack`：`deps_ok &= cellrix_clean`，`all_stopped = cellrix_stopped`；只有 `all_stopped` 才清理 credential/launcher 并打印 `all descendants stopped`，否则打印 `cleanup skipped: descendants not confirmed stopped` 且不清理、退出码 4（若原本 0）。
- 测试：`cargo test --bin up` **13 passed**；新增 `anaphase_exit_code_propagates_nonzero`（0/1/2/3/None/`own_exit=false` 映射）与 `shutdown_stack_returns_anaphase_nonzero_exit_code`（spawn `/bin/sh -c "exit 1"` 经 `shutdown_stack` 返回 1）。

## 2. 最终验证读数（日志在 `evidence/default-switch-3c-rework/`）

| 项 | 命令 | 结果 | 日志 |
|---|---|---|---|
| 库单测全量 | `cargo test --lib` | **exit 0，381 passed；0 failed**（含 governance 15、health 8、shutdown 3 等） | `lib-tests.log` |
| up 单测 | `cargo test --bin up` | **exit 0，13 passed** | `up-unit-tests.log` |
| guard 门 | `python3 ci/check_guards.py` | **exit 0，13 guard(s) verified**（WARN 856s > 240s 仅耗时告警） | `ci-check-guards.log` |
| 3c 真实栈 4 场景 + 其余既有 | `cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1 --nocapture` | **exit 0，12 passed；0 failed**（4 个 3c + 8 个既有真实场景） | `up_tool_catalog_e2e-ignored.log` |
| 非 ignored 进程测试 | `cargo test --test up_tool_catalog_e2e` | **exit 0，2 passed；12 ignored**（standalone + 新增 active-cycle SIGTERM） | `up_tool_catalog_e2e-nonignored.log` |
| foundation non-ignored | `cargo test --test foundation_main_path` | **exit 0，5 passed；1 ignored** | `foundation_main_path-nonignored.log` |
| 既有 real ignored | `foundation_main_path --ignored`；`tentacle_caller_key_e2e --ignored` | 各 **exit 0，1 passed**；foundation real 日志显示无 `tuck_config_path` 时为 `indeterminate` 且告警 | `foundation_main_path-real-ignored.log`、`tentacle_caller_key_e2e-ignored.log` |
| 目标回归非 ignored | `up_fail_closed`/`tentacle_caller_key`/`security_gate`/`tuck_gate`/`execution_gate`/`replay_guard`/`ci_line_budget` | 全部 **exit 0**：5 / 6 / 15 / 3 / 3 / 7 / 19 passed | `regression-nonignored.log` |
| 行预算 | `python3 ci/check_line_budget.py --root .` | **exit 0 PASS**（8 个既有过期 waiver 与 350 长行 advisory 不变） | `ci-line-budget.log` |
| 静态 | `git diff --check`；`rustfmt --edition 2021 --check src/shutdown.rs` | 均 **exit 0** | `static-checks.txt` |

真实栈关键读数（`up_tool_catalog_e2e-ignored.log`）：

- 3 个真实栈 3c health 均为 `ok=true`、`governance.state="governed"`、`preconditions_total=2`、`preconditions_readable=["tuck_endpoint","tuck_audit_path"]`、`preconditions_unlocated=[]`、`unmet=[]`、`unknown=[]`；`checks` 的 `tuck` 为 `ok=true, detail="gate capability verified (http://127.0.0.1:...)"`；`governance.detail` 同时含 `gate capability verified: reject` 与 `tuck_audit_path persisted a probe audit row`，audit 文件为本次 Tuck 配置同目录的 `tuck-gateway-audit.chain`。
- hold：`up_exit=Some(0)`，入口/退出顺序含 `begin signal=SIGTERM` → `Anaphase stopped (graceful: exit status: 0)` → Cellrix → Tuck → Tentacle → `cleared caller credential and launcher` → `all descendants stopped` → `== stack down ==`；`ports_closed=true credential_absent=true launcher_absent=true state_dir_kept=true no_leftover_cmdline=true`。
- in-flight SSE：排空完整 SSE 尾、journal 整行 JSON 解析、up exit 0、清理断言通过。
- timeout：`up_exit=Some(3)`，stderr 保留 `Anaphase drain timeout (exit code 3)`，仍清理栈。
- TTY：SIGINT 退出 0、pty 日志顺序与清理断言通过。
- active-cycle 新测试：exit 0，断言中断日志/`shutdown_drained`/无 `Cognitive cycle completed successfully.`/端口关闭无残留。
- 既有 8 个真实场景全部通过；两个 Mind 非空记忆场景正常。

行预算变更（均按实测写 reason，不掩盖）：

- `src/shutdown.rs` seed NOCL **134 → 181**（文件 228 行；`rustfmt` 后实测）。
- `src/governance.rs` split allowance **80 → 310**（seed 88 + fix 4 + 310 = 402 实测）。
- `src/health.rs` fix cap **30 → 79**（实测 199 → 271，+72；按上限 79 内；删除了冗余的第二个 health HTTP-200 子场景，该非 Tuck 200/404 场景已由 governance 测试覆盖）。
- `src/bin/up.rs` split allowance **470 → 536**（545 + fix 218 + 536 = 1299 实测）。
- `src/` split allowance **1853 → 2219**（direct src 总实测 7116 = 4792 + fix 105 + 2219）。

## 3. 红队自查 / 残余风险与未验证项

1. **全量 `cargo test --all-targets` 未跑**：按既有登记工程债处理，本轮按要求不把它改成专项回归替代；仍未验证项。
2. **3b 真实审计/模型后端未接入**：真实栈的 Mind/FlowModus/LLM/安全 audit 仍为本地合成替身；Tentacle/Tuck/Cellrix WebUI/Anaphase 为真实进程。未切默认 runtime。
3. **`TUCK_GATEWAY__AUDIT_PATH` 有效来源**：已有 mock 单测覆盖非空覆盖/空白忽略；真实栈 E2E 使用 Tuck 配置文件指针读取，未单独用真实 Tuck + env 重定向再跑一遍（需改只读 Tuck 启动环境，不修改 Tuck 仓）。
4. **Cellrix SIGKILL 后确认**：已有正常路径真实 E2E 与错误码/清理门实现；未构造“SIGKILL 后进程组仍存活”的不可杀进程测试（需特权/不可杀状态），该分支由 `process_group_alive` 轮询与返回 `(false,false)` 保护。
5. **guard checker 耗时**：13 guard 实测 856s > 240s 预算，但 exit 0；仅告警不阻断，后续可考虑 tier 慢 guard。
6. 未 commit/push/merge；未改 B17 权威条目、安全总账、live/真实凭据；只读五仓 HEAD/clean 已核对（`readonly-repos.txt`）。

## 4. 最终改动文件

`git status --short`（`git-status-short.txt`）：

- `M ci/baseline.toml`
- `M ci/guards.toml`
- `M ci/pits.toml`
- `M src/bin/up.rs`
- `M src/config.rs`
- `M src/governance.rs`
- `M src/governance_tests.rs`
- `M src/health.rs`
- `M src/lib.rs`
- `M src/main.rs`
- `M tests/foundation_main_path.rs`
- `M tests/up_tool_catalog_e2e.rs`
- `?? src/shutdown.rs`

`git diff --stat`（`git-diff-stat.txt`）：12 个已跟踪文件，**2389 insertions(+), 579 deletions(-)**（不含未跟踪的 `src/shutdown.rs` 228 行）。`src/run_cycle/safety_gate.rs` 已确认无 diff、`target/guards-backup` 不存在。
