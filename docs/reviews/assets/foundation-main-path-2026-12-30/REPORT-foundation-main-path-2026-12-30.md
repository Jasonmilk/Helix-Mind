# Foundation 第 2 单交付证明报告（2026-12-30）

结论：**已完成并停等 lead 验收**。真实主入口 `anaphase` HTTP `POST /v1/chat` 在显式 `--runtime foundation` / `ANAPHASE_RUNTIME=foundation` 下完整走 FlowModus 路由 → Mind 记忆 → 安全审计/HITL → Tuck 安全门 → Tentacle；默认 legacy 未切换；旧 `run_cycle`/`pipeline` 保留；未 push、未合并、未删旧路径。全量测试 **630 passed / 0 failed / 11 ignored**，行预算 **PASS（exit 0）**。

## 1. 基线、工作区与提交

| 项 | 值 |
|---|---|
| 计划 | `/Users/jason/Doubao/chats/2026-12-30/new-chat/PLAN-foundation-main-path-2026-12-30.md` |
| 工作树 | `/Users/jason/Developer/Jasonmilk/.foundation-main-path/anaphase-helix` |
| 分支 | `db-agent/foundation-main-path` |
| 基线提交 | `3c06c758ba68b61a70e6f95eaf4a35cef35cc83f` |
| 交付提交 | `27361fab42afbb0b2bb686f6707dd7fa364db19c` |
| 其他仓基线（只读核对） | `anaphase-helix` 主区 `3c06c75` 干净；`helix-mind` `0cca56f` 干净；`helix-tentacle` `afc3ebd` 干净；`Tuck` `b2389ce` 干净 |

> 工作树父目录 `/Users/jason/Developer/Jasonmilk/.foundation-main-path/` 下为生态兄弟仓建立了只读符号链接，仅用于满足既有测试 `tests/security_gate.rs::the_declared_hook_repo_list_covers_every_repo_in_the_workspace` 对同级仓的扫描要求；未修改任何兄弟仓。

## 2. 命令、原始日志与读数

所有原始日志保存在 `/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/`：

| 判据 | 命令 | 结果 | 原始日志 |
|---|---|---|---|
| 全量测试 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH CARGO_NET_OFFLINE=true cargo test --all-targets` | **exit 0；61 个测试套件全 ok；630 passed / 0 failed / 11 ignored**（基线 626 passed，新增 4 个测试） | `foundation_main_path_cargo_test_all_targets.txt` |
| 主入口专项 | `… cargo test --test foundation_main_path -- --nocapture` | **exit 0；2 passed / 0 failed** | `foundation_main_path_spec.txt` |
| Kernel/Runtime 专项 | `… cargo test --test kernel_foundation --test foundation_vertical_slice --test foundation_ownership_guard` | **exit 0；7 + 5 + 3 = 15 passed / 0 failed** | `foundation_main_path_kernel_runtime_specs.txt` |
| 行预算 | `python3 ci/check_line_budget.py --root .` | **exit 0；PASS ratchet held**（DATA-ONLY branches <= 10；lines <= 120 仅 advisory，335 long lines） | `foundation_main_path_line_budget.txt` |
| 最终状态 | `git status --short` + 基线仓核对 | 工作树干净；其他仓干净；HEAD=`27361fa…` | `foundation_main_path_final_repo_status.txt` |

新增 4 个测试：
- `tests/foundation_main_path.rs::http_chat_foundation_main_entry_controls_fail_closed_and_legacy_read_only`
- `tests/foundation_main_path.rs::runtime_hitl_outcomes_keep_closed_set_and_only_allow_executes`
- `src/foundation_entry.rs::selector_tests::runtime_switch_defaults_to_legacy_and_rejects_unknown_values`
- `src/adapters/safety_audit.rs::tests::unconfigured_audit_is_an_error_not_an_allow`

## 3. 成功与失败路径读数（对照 handoff 要求）

测试 1 启动**真实 `anaphase` 二进制**（临时 config、临时 `session_events_path`、`--runtime foundation`、合成 `ANAPHASE_SECURITY_GATE_TOKEN=synthetic-gate-token`、`ANAPHASE_SAFETY_AUDIT_URL=<本地审计>`），上游全部为本机契约兼容服务。测试 2 直接构造 `FoundationRuntime::with_control` 并使用合成 `HITLApprover` 夹具。

| Handoff 要求 | 实测读数（来自测试断言与日志） |
|---|---|
| 完整成功链 | `POST /v1/chat` → 200；`runtime:"foundation"`、`done:true`、`success:true`、`reply:"The answer is 14."`、`reason:"completed"`；`route.mode="manual"` / `policy="manual_exact"` / supplier `local` / model `mock-model`；`memory_node_ids=["n1"]`；evidence 1 条；Tentacle trace `{period_id}#0`；FlowModus 收到 `GET /api/contract` 与 `POST /api/route`；Mind query 含原问题；Tuck 收到 `POST /v1/security/gate`，带 `Authorization: Bearer synthetic-gate-token`、`tool:"numbers"`、`args_json:"{}"`、`job_id=period_id`、`index=0`、`identity_labels`；安全审计收到 `content:"numbers"`；Tentacle wire 层收到同一组 `identity_labels`；journal 每一行 `data.kernel.schema==1`，含 `model_routed`、`safety_checked`、`security_gate_checked`、`step_started`、`step_finished`、`job_completed`；`Kernel::replay` 得到 `Completed` 且 reply 一致 |
| Tuck 401 | `done:false`，reason 前缀 `blocked: gate_auth_failed:`；安全门事件 `verdict="auth_failed:unauthenticated"`、`permits:false`；Blocked 账本 reason 同前缀；Tentacle 计数不增 |
| Tuck 403 | 同上，前缀 `blocked: gate_insufficient_scope:`，verdict `auth_failed:insufficient_scope` |
| Tuck 503 | 同上，前缀 `blocked: gate_unavailable:`，verdict `gate_unavailable` |
| Tuck 200 拒绝 | 同上，前缀 `blocked: gate_reject: mock policy denied`，verdict `reject` |
| 安全审计拒绝 | `done:false`，reason 前缀 `blocked: audit_rejected`；Tuck 计数不增、Tentacle 计数不增 |
| 安全审计不可用（D2=A） | HTTP 500 → `done:false`，reason 前缀 `blocked: audit_unavailable: safety audit returned HTTP 500`；Tuck 与 Tentacle 计数均不增；另有适配器单测证明未配置审计返回 `Err`（含 `not configured`），绝不返回 `Ok(true)` |
| HITL 不可用（主入口默认审批器） | 高风险 `rm` → `done:false`，reason 前缀 `blocked: hitl_unavailable:`；Tuck 与 Tentacle 计数均不增 |
| HITL 四值闭集（合成夹具） | `AllowedOnce` → Completed，Tentacle +1、Tuck +1、安全事件 `high_risk:true` / `hitl_outcome:"allowed_once"` / `cleared:true`；`Rejected` / `Cancelled` / `Unavailable` → Failed 且前缀分别为 `blocked: hitl_rejected:` / `blocked: hitl_cancelled:` / `blocked: hitl_unavailable:`，Tentacle 与 Tuck 均不增，`cleared:false`、`audit_outcome:null`；每个用例 `inspect_period` 返回 `status:"kernel"` |
| A→B→A 早停 | `done:false`，reason 前缀 `no_progress_stop:`；模型请求只增 **3**（未发第 4 次）；Tentacle 只执行 **3** 次；`step_started` 顺序 `(echo_a,0)`、`(echo_b,1)`、`(echo_a,2)`；journal 含 `round_planned` 与 checkpoint `no_progress_stop`；`Kernel::replay` 为 `Failed` |
| 旧 period `legacy_read_only` | 构造无 `data.kernel` 的旧 period（TurnStart/TurnEnd 两行）；`GET /v1/runtime/period?id=` → 200，`status:"legacy_read_only"`、`legacy_read_only:true`、`missing_kernel_payload:true`、`reason` 含 `MissingKernelPayload`、`rows:2`；`POST /v1/chat` 带该 `job_id` → **409** `error:"legacy_read_only"`、`legacy_read_only:true`、`detail` 含 `MissingKernelPayload`；模型请求计数不增；**旧文件字节完全不变** |
| 显式开关与默认值 | 单测：`None` / `""` / `"legacy"` → `Legacy`；`"foundation"` / `"kernel"` → `Foundation`；未知值 → `Err`；`main.rs` 校验失败 `exit 2`；foundation 模式分支直接返回，不落旧路径 |

## 4. 不变量逐条核对

1. **不绕控制点**：真实入口成功路径与所有阻断路径都经过同一 `FoundationRuntime::run_controlled` 控制链；Tuck/FlowModus 虽为本机契约兼容服务，但走的是生产代码里的真实 HTTP 客户端/路由/门适配器，未用跳过控制点的 stub。
2. **SD-01 不压平**：401/403/503/200 拒绝四类在返回 `reason`、journal 安全门事件 `verdict`、Blocked 账本 reason 三处都保持各自具名；映射统一收拢到 `GateVerdict::blocked_reason()` / `label()` 单处。既有 `security_gate` 等全量测试仍绿。
3. **D2=A fail-closed**：`safety_gate::admit_detailed` 审计 `Err` 直接返回未放行与 `audit_unavailable:`；`HttpSafetyAudit` 未配置/不可达/非 2xx/坏响应全部 `Err`；测试证明拒绝/500 时在 Tuck 与 Tentacle 之前结束。
4. **A→B→A 早停**：新主路径按 `(calls, 本轮 evidence)` 签名检测非连续重复，命中 `no_progress_stop` 且不请求第 4 次模型；旧 `run_cycle` 逻辑未删。
5. **HITL 闭集**：四值各自具名并写入 `safety_checked` 事件；只有 `AllowedOnce` 能继续；生产主入口使用 `HITLApprover::default()`，没有加自动放行开关。
6. **证据/账本/session 单一事实源**：没有新增事件库/状态库；所有事实写入既有 `SessionEventStream` 的 `data.kernel`；证据仍用 `EvidenceRecord`、账本仍用 `LedgerRecord`；测试断言 journal 每行 schema 1 且 `Kernel::replay` 与实时状态一致；旧 period 不删不改不回报成功。
7. **身份标签**：请求 `identity_labels` 经 `GateCheck` 到 Tuck、经 `TentacleAction`/`GrpcTentacleAdapter::execute_tool_with_labels` 到 Tentacle；测试在两侧 wire 层捕获到 `identity` 与 `tenant`。
8. **无静默 fallback**：未知 runtime 值启动失败；foundation 模式所有错误均带 `runtime:"foundation"` 在 foundation 路径返回；路由/模型/安全/审计/HITL/Tuck 失败都具名，不落回旧 `run_cycle`/`pipeline`。
9. **旧路径保留**：默认 legacy；旧 `run_cycle`/`pipeline` 主流程一行未删；626→630 全量测试（含既有 legacy 测试）全绿，未删弱旧断言。
10. **不改其他仓**：`helix-mind` / `helix-tentacle` / `Tuck` / 主工作区 `anaphase-helix` 基线提交与状态核对均为干净；未 push、未合并。

## 5. 真服务 vs 本地契约兼容替身（诚实边界）

- **真实生产代码**：`anaphase` 二进制、axum HTTP `/v1/chat` / `/v1/runtime/*`、`foundation_entry`、`FoundationRuntime`、`Kernel`、`SessionJournal` / `SessionEventStream` / `Kernel::replay`、`GrpcMindAdapter`、`HttpReasoningAdapter`、`HttpSecurityGate`、`HttpSafetyAudit`、`GrpcTentacleAdapter` / `TentacleAction`。
- **本地契约兼容测试服务（非 live）**：Mock Mind gRPC、Mock Tentacle gRPC、脚本化 HTTP 模型上游（三种脚本模式 SuccessNumbers / SuccessHighRisk / Aba）、Mock FlowModus `/api/contract` + `/api/route`、Mock Tuck `/v1/security/gate`、Mock 安全审计 HTTP。
- **凭据**：仅合成 `synthetic-gate-token` 经测试进程 env 注入；无付费 API key，无外部付费 LLM 调用，无真实用户数据/生产凭据写入仓库或日志。
- **本地模型上游**：HTTP 脚本替身，不是真实 LLM；FlowModus 单凭据/RouteSlot 消费路径由既有 `resolve_turn_route` 与 `HttpReasoningAdapter` 真实代码执行，但未接 live FlowModus 服务。

## 6. 行预算登记（实测）

`ci/check_line_budget.py --root .` → `PASS ratchet held`，`exit 0`；`ci/ratchet.gen.toml` 未手改（checker 运行后按其规则 RESTORE 回原状）。新增 pit：`FOUNDATION-MAINPATH-02`。登记内容：

- **新文件 seed（5）**：`src/foundation_entry.rs` 292、`src/runtime/main_path.rs` 253、`src/runtime/period.rs` 57、`src/runtime/control.rs` 18、`src/adapters/safety_audit.rs` 61。
- **既有 seed 更新（同一 Foundation 单元扩展）**：`src/kernel/state.rs` 482→546、`src/kernel/journal.rs` 270→296、`src/kernel/engine.rs` 167→185、`src/runtime/mod.rs` 304→320、`src/runtime/prompt.rs` 77→94；`k_id` 追加 `FOUNDATION-MAINPATH-02` 并在 reason 写明实测变化。
- **既有 fix_window 更新**：`src/main.rs` 167→175（实测 1201→1209，+8；含 `--runtime` 开关、两条新只读路由、`/v1/chat` 分支及既有日志字符边界修复）、`src/lib.rs` 5→6（+1）、`src/adapters/mod.rs` 24→25（+1）。
- **新增 fix_window**：`src/run_cycle/safety_gate.rs` cap 26（实测 57→83，+26；`admit_detailed` 与四值/审计/拒绝原因记录；未超 47 行上限）。
- **超 fix 上限的有期窗口**：`src/security.rs` 基线 68、fix 上限 47、实测 68→137（+26 新增 `GateVerdict::label()` / `blocked_reason()`；历史累计 69 超过 47 上限），因此 fix cap 提到上限 47，并登记 **`[[split_window]] target="src/security.rs" allowance=22 due=2027-06-30`**；原因与实测数字写在 baseline 中，供 lead 复核。
- **目录窗口**：`src/` 的既有 `split_window` 1465→1504（实测 direct `src/` 6377 = 4792 基线 + 1504 窗口 + 81 既有 fix）；未 broad re-base 其他文件。
- **未修改**：`ci/ratchet.gen.toml` 保持原样；8 个既有过期 waiver warning 与 335 条 long-line advisory 为仓库既有状态，不是本单新增阻塞。

## 7. 改动 / 新增文件范围（提交 `27361fa`，22 files）

**新增（6）**
- `src/foundation_entry.rs`：显式开关、`/v1/chat` foundation 装配、`/v1/runtime/info`、`/v1/runtime/period` 响应、路由端口、SSE 响应。
- `src/runtime/control.rs`：`RoutePort` trait 与 `ControlChain` 依赖面。
- `src/runtime/main_path.rs`：受控主路径循环、多轮计划、安全/门检查、Blocked 账本、A→B→A 早停。
- `src/runtime/period.rs`：只读 period 检查与 `legacy_read_only` / `MissingKernelPayload` 具名返回。
- `src/adapters/safety_audit.rs`：部署层 `HttpSafetyAudit`（`ANAPHASE_SAFETY_AUDIT_URL`），全错误路径 fail-closed。
- `tests/foundation_main_path.rs`：真实二进制端到端测试 + 合成 HITL 四值夹具测试 + 本地契约兼容 HTTP/gRPC 测试服务。

**修改（16）**
- `src/main.rs`：`--runtime` 解析/校验、`/v1/runtime/info`、`/v1/runtime/period`、`/v1/chat` foundation 分支；附带修复既有 identity-head 日志的字节截断 panic。
- `src/lib.rs`：声明 `foundation_entry`。
- `src/security.rs`：`GateVerdict::label()` 与 `blocked_reason()` 单处映射。
- `src/pipeline/mod.rs`：`blocked_reason` 委托共享方法，移除不再使用的 import（行为不变）。
- `src/run_cycle/mod.rs`：`safety_gate` 改为 `pub mod`。
- `src/run_cycle/safety_gate.rs`：新增 `GateAdmission` / `admit_detailed`，原 `admit` 保留委托。
- `src/adapters/mod.rs`：声明 `safety_audit`。
- `src/kernel/state.rs` / `journal.rs` / `engine.rs` / `mod.rs`：观测事件（ModelRouted / SafetyChecked / SecurityGateChecked）、`RoundPlanned`、对应命令与 journal 编码；保持既有状态摘要口径与旧重放兼容。
- `src/runtime/mod.rs`：`ControlChain` 可选装配、`run_controlled` 分派、`TaskReport.route`。
- `src/runtime/prompt.rs`：`continue_prompt`（多轮继续/结束）。
- `ci/baseline.toml`：上述 seeds / fix_window / split_window 实测登记。
- `ci/pits.toml`：新增 `FOUNDATION-MAINPATH-02` pit。
- `tests/common/mod.rs`：Mock Tentacle 增加 wire 层 `identity_labels` 捕获（供身份标签测试断言）。

## 8. 未验证项、风险与停止线

- **未验证（非阻塞但诚实登记）**：
  - 未连接 live FlowModus / Tuck / Helix-Mind / Tentacle / 真实 LLM；端到端证明使用本机契约兼容服务 + 脚本化 HTTP 模型上游。
  - foundation 模式已有 kernel period 的续聊返回 `409 resume_not_supported`（明确不静默跳过），未实现跨进程/崩溃续跑；旧 period 永远只读。
  - `HttpSafetyAudit` 是新增部署层 env 契约；本机没有生产安全审计后端，需 lead 在部署层确认审计服务契约与地址配置。
  - 未做 live 网络故障注入之外的超时/并发压力测试；安全审计只验证了未配置、拒绝、HTTP 500 路径。
  - 未实现 SD-03 / SD-05 权限策略本体；当前安全门/HITL/审计不宣称为完整权限系统。
- **风险**：
  - `src/security.rs` 触及 fix 上限后使用了有期 `split_window`（22 行，due 2027-06-30），需预算 owner 复核是否接受该登记；这是为了让 SD-01 映射保持单处，而不是为压缩行数拆散语义。
  - 旧内核归档/删除尚未进行，旧 `run_cycle`/`pipeline` 仍在默认 legacy 路径运行；这是本单有意保留的回退边界。
- **停止线**：本单交付后按 handoff 要求停下等 lead 验收；不合并、不 push、不自行删旧路径/旧 period。未触碰其他仓契约；若 lead 认为新增 `ANAPHASE_SAFETY_AUDIT_URL` 部署契约或安全审计适配器需另行裁决，可在此停点讨论，不影响已完成的 Kernel/Runtime 主路径接线。

## 9. 原始证据文件索引

目录：`/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/`

- `foundation_main_path_cargo_test_all_targets.txt`（全量，含 EXIT_CODE=0）
- `foundation_main_path_spec.txt`（主入口专项，含 EXIT_CODE=0）
- `foundation_main_path_kernel_runtime_specs.txt`（Kernel/Vertical/Ownership 专项，含 EXIT_CODE=0）
- `foundation_main_path_line_budget.txt`（行预算，含 EXIT_CODE=0）
- `foundation_main_path_final_repo_status.txt`（最终分支/HEAD/工作树状态/基线仓状态）