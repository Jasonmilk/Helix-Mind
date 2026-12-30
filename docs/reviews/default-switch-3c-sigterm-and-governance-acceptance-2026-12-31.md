# 默认切换封口 3c 验收：SIGTERM/SIGINT 优雅停机、B17 能力型治理与 up 停机收口（2026-12-31）

- **状态**：`ACCEPTED_AND_MERGED`（lead 独立验收并合入；**3b 真实审计/模型不在本单**；默认 runtime 仍为 legacy，旧内核未归档；未部署、未 push）
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **合入**：`anaphase-helix rs@780ca8c`（13 files，+2617 / −579；基线 `845e984`；含新文件 `src/shutdown.rs` 228 行）。只读五仓未改且 clean：`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind 94a64be`（本记录提交前）、`Cellrix 567e416`、`FlowModus 94d5f22`。
- **范围核对**：仅改 `anaphase-helix`：`ci/baseline.toml`、`ci/guards.toml`、`ci/pits.toml`、`src/bin/up.rs`、`src/config.rs`、`src/governance.rs`、`src/governance_tests.rs`、`src/health.rs`、`src/lib.rs`、`src/main.rs`、`src/shutdown.rs`（新增）、`tests/foundation_main_path.rs`、`tests/up_tool_catalog_e2e.rs`；未改 B17 权威条目、未碰 live/真实凭据；db-agent 未改安全总账。

## 独立验收（lead 复跑）

1. **CI guard 门**：`python3 ci/check_guards.py` → **exit 0，13 guards verified**；退出码 0，耗时 **843s**（大于 240s 预算，脚本以 WARN 提示、非失败）。退役 `governed-is-dead`、`undefined-names-stay-loud`，保留/新增 B17 状态与能力守卫并修正 tag 与 `hitl-error-blocks` 锚点。[日志](assets/default-switch-3c-2026-12-31/lead-independent-rerun/lead-ds3cr-guards.log)
2. **B17 能力型治理**：`governed` 仅在 Tuck gate 路由存在、带 token 的 POST 鉴权成功、且同一有效审计文件在探针前后实际增长时出现；`probes=false` 或审计来源未知时为 `indeterminate`，裸 TCP、非 Tuck、认证失败、503、200 但不落盘均为 `ungoverned`。真实栈 E2E 的 health 为 `governance.state="governed"`，detail 含 `gate capability verified: reject` 与 `tuck_audit_path persisted a probe audit row`；`TUCK_GATEWAY__AUDIT_PATH` 非空覆盖与空值回退由单测覆盖。lead 复跑 `cargo test --lib` → **381 passed** 中包含 governance 15、health 8。
3. **SIGTERM/SIGINT 全路径**：`ShutdownSignal` 在构建 agent 与绑定 HTTP 之前安装（`src/main.rs:49`）；启动阶段、HTTP 服务、空闲等待、显式 `--input` 活跃周期均接入同一停机路径。真实进程测试 `anaphase_3c_sigterm_during_active_explicit_cycle_drains_and_exits_zero` 与 standalone SIGTERM/SIGINT 均通过，退出码 0、`shutdown_drained`、周期中断日志、端口与后代释放断言齐全；真实 up 栈的 in-flight SSE 排空后 journal 整行解析通过。
4. **up 退出码与清理时序**：Anaphase 非零退出码原样传播（含 drain server error 1）；Cellrix 进程组强杀后最多等待 5s 确认，未确认时跳过凭据/启动器清理并返回错误码；只有确认全部后代停止后才清理 `anaphase-caller-credential` 与 `anaphase-launcher.sh`。`cargo test --bin up` → **13 passed**；真实栈 hold/timeout/TTY/in-flight 场景全部通过。
5. **真实 E2E（ignored）**：`cargo test --test up_tool_catalog_e2e -- --ignored --nocapture --test-threads=1` → **exit 0，12 passed（23.19s）**（4 个 3c 场景 + 8 个既有真实场景）。[日志](assets/default-switch-3c-2026-12-31/lead-independent-rerun/lead-ds3cr-up-e2e-ignored.log)
6. **非 ignored 进程测试**：`cargo test --test up_tool_catalog_e2e` → **exit 0，2 passed / 12 ignored（1.13s）**，含新增 active-cycle SIGTERM 与 standalone SIGTERM/SIGINT。[带输出日志](assets/default-switch-3c-2026-12-31/lead-independent-rerun/lead-ds3cr-up-e2e-nonignored-nocapture.log)
7. **相关回归**：`up_fail_closed` 5、`tentacle_caller_key` 6、`security_gate` 15、`tuck_gate` 3、`execution_gate` 3、`replay_guard` 7、`ci_line_budget` 19、`foundation_main_path` non-ignored 5 passed / 1 ignored、foundation real 1、`tentacle_caller_key_e2e` real 1；全部 exit 0。[日志目录](assets/default-switch-3c-2026-12-31/lead-independent-rerun/)
8. **静态门**：`git diff --check` exit 0；`python3 ci/check_line_budget.py --root .` exit 0（PASS；8 条既有过期 waiver/350 长行 advisory 仍在）；`rustfmt --edition 2021 --check src/shutdown.rs` exit 0。[行预算日志](assets/default-switch-3c-2026-12-31/lead-independent-rerun/lead-ds3cr-line-budget-final.log)
9. **未运行全量 all-targets**：按已登记“Anaphase 全量测试启动耗时”工程债未重跑；本轮以相关回归 + 真实进程 E2E 作为独立验证，**最终切默认前仍必须补跑一次全量 `cargo test --all-targets`**（见 [DEBTS.md](../helixECO/DEBTS.md)）。

## 关键实现核对

1. **Guard**：`ci/guards.toml` 退役两条已失前提（有真实来源/幽灵名已消）并由 `governance-states`、`probes-false-never-governed`、`audit-growth-required`、`auth-failure-blocks`、`gate-probe-not-tcp` 接管；`config-fields-classified` 与 `hitl-error-blocks` 锚点随当前代码更新。全部 13 条通过 check_guards 的真实编译+变异+恢复验证。
2. **B17**：真实探针为 GET gate 路由 + 现有 `HttpSecurityGate` 带 token 的 POST 决策探针；仅将有效 gate verdict（含 Reject/HITL，它们仍带审计）视为鉴权成功，并用有效审计文件长度增长确认落盘。`warning()` 改用真实探测，避免启动日志把未探测端点报成 governed。`read_tuck_audit_path_with_env` 优先非空 `TUCK_GATEWAY__AUDIT_PATH`，否则读 `tuck_config_path` 的 `[gateway].audit_path`；空/未知来源不复制默认。未配置 `tuck_endpoint`、裸端口、非 Tuck/非 gate 响应、鉴权失败与 audit 不增长均不会出现 `governed`。
3. **停机**：`src/shutdown.rs` 新 `ShutdownSignal`（watch 保留首个信号名）在 main 入口安装；构建阶段用 select 竞争信号；HTTP server 的 graceful shutdown 同时监听 one-shot 与共享信号；显式输入周期每轮用 select 中断并打印具名中断行，随后走同一 HTTP drain/脱水/退出码路径。`up.rs` 的 Anaphase 先停、Cellrix 独立进程组（含 `--exec` stdio 后代）确认、再 Mind/FlowModus/Tuck/Tentacle；`anaphase_exit_code` 不再把小非零退出码归零；清理门由 `confirmed_stopped` 控制。
4. **兼容性/范围**：`foundation_main_path` 测试计数改为只统计 POST 决策，避免把新增 GET gate 路由探针误算作控制决策；`src/health.rs` 的 Tuck 检查与 `gate_ok` 改用共享 gate 路由探针，完整鉴权+落盘证明由 governance 状态承担。未改 Tuck/Cellrix 代码。

## 非阻断边界 / 后续注记

- **未认证 `/v1/health` 的探针副作用（后续硬化项）**：绑定后 `/v1/health` 仍免 bearer；当前每次 health 调用会触发一次带服务端 token 的 Tuck gate 探针，并由 Tuck 追加审计行，且无缓存/限流。按当前可信本机/内网威胁模型不阻断 3c；若 CAP HTTP 暴露到非可信网络，应加限流/缓存或对昂贵探针做鉴权，并避免超时后残留探针线程。
- **`gate_ok` / health `tuck` 与 governance 的粒度**：前者只验证 gate 路由存在（405 Allow: POST 或 gate-shaped 200），完整 token 鉴权+审计落盘由 governance 状态证明；因此“只开端口不落盘”会显示 `governance.state=ungoverned`，但既有的“ungoverned 允许 legacy 推理”政策未改变（实际工具门仍按自身策略 fail-closed）。
- **Tuck 有效来源**：`TUCK_GATEWAY__AUDIT_PATH` 的单测使用注入值，未用真实 Tuck 进程改 env 重定向跑完整 E2E；真实 E2E 通过 `ANAPHASE_TUCK_CONFIG` 指针读文件路径。Tuck 仅忽略空 env，Anaphase 额外 trim 空白，两者对纯空白/带首尾空白 env 的路径解释存在边缘差异，不能把这两类 env 当作已验证的有效来源。
- **Cellrix 不可杀进程组**：强杀后确认组消亡的代码路径未构造不可杀进程测试；正常路径真实 E2E 与返回错误码的门已覆盖，需在真实特权/异常环境另行验证。
- **3b 仍未接入**：真实审计后端与真实模型端点仍未接入；本单真实栈的 Mind/FlowModus/LLM/安全 audit 为本地合成替身，Tentacle/Tuck/Cellrix WebUI/Anaphase 为真实进程。真实后端与凭据引用需 Accountable 提供；本单不宣称 3b。
- **全量测试与耗时**：全量 `cargo test --all-targets` 未跑（既有工程债，最终切默认前必补）；CI guard 全量校验 843s 超过 240s 预算，脚本仅 WARN，后续可评估慢 guard tier。
- **凭据停机清理**：3c 起 `up` 正常停机且确认后代退出后会删除 `anaphase-caller-credential`/`anaphase-launcher.sh`；运行期间文件仍为 0600、父目录 0700，同账户可读属既有本机威胁模型边界。3a 记录中“up 退出后保留”的边界由本单更新。

**结论**：3c 四类返修项（guard 门、B17 能力型治理、全路径 SIGTERM/SIGINT、up 非零退出码与清理门）独立验收通过并合入 `anaphase-helix rs@780ca8c`；真实栈 E2E/回归/静态门全绿。未发现新的认证绕过或 secret 泄露；未认证 health 探针副作用作为明确后续硬化项记录。3b 真实审计/模型、默认切换与旧内核归档仍未完成。

## 证据归档

- [返修交付报告](assets/default-switch-3c-2026-12-31/REPORT-default-switch-3c-rework-2026-12-31.md)、[返修计划](assets/default-switch-3c-2026-12-31/PLAN-default-switch-3c-rework-2026-12-31.md)
- [首轮交付报告](assets/default-switch-3c-2026-12-31/REPORT-default-switch-3c-sigterm-and-governance-2026-12-31.md)、[首轮计划](assets/default-switch-3c-2026-12-31/PLAN-default-switch-3c-sigterm-and-governance-2026-12-31.md)
- [返修原始证据](assets/default-switch-3c-2026-12-31/evidence/rework/)、[首轮原始证据](assets/default-switch-3c-2026-12-31/evidence/round1/)
- [lead 独立复跑日志](assets/default-switch-3c-2026-12-31/lead-independent-rerun/)
