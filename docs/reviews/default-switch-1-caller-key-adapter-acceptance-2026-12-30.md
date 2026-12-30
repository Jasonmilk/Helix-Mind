# 默认切换封口 1 验收：Anaphase → Tentacle caller-key 客户端适配（2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（2026-12-30；仅 **Anaphase 侧 caller-key 客户端适配**；默认 runtime 仍为 legacy，旧内核未归档；未部署、未 push）
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **合入**：`anaphase-helix rs@48e3e0b`（22 files，+1369 / −81），基线 `56dad94`。只读五仓未改且 clean：`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind d0e5fc6`（本验收记录提交前）、`Cellrix 567e416`、`FlowModus 94d5f22`。
- **范围核对**：仅 `anaphase-helix`；未改 Tuck；未做 Critical 审批/续接客户端集成、未切默认 runtime、未做 `up`/工具目录、真实审计/模型、非空记忆、governance/SIGTERM；未碰 live/真实凭据。

## 独立验收

1. **全量回归（lead 独立复跑）**：`cargo test --all-targets` → **exit 0，63 套件，641 passed / 0 failed / 13 ignored**。db-agent 交付时列出的全量/mock 回归“首次启动阻塞”在本轮未复现；因此交付报告的未验证项已由 lead 补齐。[全量日志](assets/default-switch-1-2026-12-30/lead-independent-rerun/lead-ds1-all-targets.log)
2. **凭据/匿名拒绝专项**：`cargo test --test tentacle_caller_key -- --nocapture` → **exit 0，6 passed**（脱敏 Debug、非法格式不回显、缺/空/双源冲突/保护文件权限、mock 匿名 RPC 拒绝且无副作用、生产 `resolve_binding` 缺 key 不建连）。[日志](assets/default-switch-1-2026-12-30/lead-independent-rerun/lead-ds1-caller-key-unit.log)
3. **真实 Tentacle + 真实 Tuck gate E2E**：`cargo test --test tentacle_caller_key_e2e -- --ignored --nocapture` → **exit 0，1 passed（0.18s）**。正确 key 完成 `ListManifests` + `ExecuteTool(numbers)`；仅 `manifest:read` 的 key 执行得到 `PermissionDenied / INSUFFICIENT_SCOPE`；错误/撤销/过期 key 均得到 `Unauthenticated / INVALID_TOKEN`，错误不含 secret；Tuck SD-01 gate 的 pass/403/401 回归通过；日志、审计链、hash-only key 文件扫描 secret 与 `Bearer ` 均 0 命中。[日志](assets/default-switch-1-2026-12-30/lead-independent-rerun/lead-ds1-caller-key-e2e.log)
4. **真实 `/v1/chat` E2E**：`cargo test --test foundation_main_path foundation_http_chat_real_tentacle_caller_key_and_real_tuck_gate -- --ignored --nocapture` → **exit 0，1 passed（1.01s）**。真实 Anaphase `--runtime foundation` + 真实 Tentacle（`--caller-keys`）+ 真实 Tuck gate：正确 key 下经真实 gate/工具执行返回 `The answer is 14.`；缺 key 与空 key 均在 503 返回 `foundation_unavailable / tentacle_unavailable / tentacle_caller_key_missing`，无 period/事件、无 LLM/审计/Tuck 新记录；全量日志 secret 与 `Bearer ` 0 命中。lead 复核合并日志中 `execute tool=numbers` 仅出现 1 次（成功路径），缺/空 key 无工具副作用。[日志](assets/default-switch-1-2026-12-30/lead-independent-rerun/lead-ds1-real-chat-e2e.log)
5. **静态门**：`python3 ci/check_line_budget.py --root .` exit 0（行预算 ratchet held；另有 8 条既有 past-due waiver 警告，非本 slice 引入）；`git diff --check` exit 0；新文件 `rustfmt --check` exit 0。[行预算日志](assets/default-switch-1-2026-12-30/lead-independent-rerun/lead-ds1-line-budget.log)

## 代码抽验

1. **全 RPC 认证**：生产代码仅 `src/adapters/tentacle.rs` 一处构造 Tentacle 客户端；`TentacleServiceClient::with_interceptor` 挂载 `Authorization: Bearer <key_id>.<secret>`，`Interceptor::call` 覆盖该客户端所有 RPC；当前生产实际 RPC 为 `ListManifests` 与 `ExecuteTool`（`src/adapters/tentacle.rs:142` 起、`:169` 起、`:193` 起、`:233` 起）。proto 另有 `GetManifest` / 流式 `ExecuteToolStream`，但当前 Anaphase 无调用点；客户端级拦截器对后续经该客户端的 RPC 同样生效。
2. **凭据与 fail-closed**：`TentacleCallerCredential` 无 `Display`/访问器，`Debug` 固定 `<redacted>`；凭据仅从 `ANAPHASE_TENTACLE_CALLER_KEY` / `ANAPHASE_TENTACLE_CALLER_KEY_FILE` 读取，双源冲突、缺失、空、非法格式、文件权限含 group/other 位均具名失败（`src/adapters/tentacle.rs:28` 起）。与 Tuck gate 的 `ANAPHASE_SECURITY_GATE_TOKEN` 完全独立。
3. **先拒绝、后连接/副作用**：`/v1/chat` 在任何 Tentacle/Mind/Tuck 连接与父任务解析前先取凭据，失败直接 503（`src/foundation_entry.rs:225`）；`resolve_binding_with_credential` 在缺凭据时返回 `Unreachable` 且不调用 `GrpcTentacleAdapter::new`（`src/pipeline/mod.rs:619` 起）；legacy 启动路径保留 `Unreachable` 状态，执行点据此拒绝工具调用而不落匿名/legacy 执行（`src/main.rs:1157`、`src/run_cycle/mod.rs:1299` 起）。身份工具目录的失败也改为具名 degraded。
4. **错误映射与回归迁移**：`map_rpc_status` 保留 tonic code + message（`src/adapters/tentacle.rs:151`），真实 E2E 验证 `Unauthenticated`/`PermissionDenied` 具名语义；mock server 同步要求认证，新增匿名 RPC 拒绝且零副作用断言；既有测试只迁移构造参数，未删弱安全断言；新增 `tests/tentacle_caller_key.rs`、`tests/tentacle_caller_key_e2e.rs` 及 `tests/foundation_main_path.rs` 真实 E2E。
5. **Tuck 只读**：真实 Tuck gate 复核仍按 SD-01 对 key/scope 正确判定；本轮未修改 Tuck；未见 Tuck 所需改动。

## 非阻断边界 / 后续注记

- **平台边界**：key 文件的 mode 校验在 `#[cfg(unix)]` 下；当前 macOS/Unix 目标满足，若未来支持 Windows 需补平台化权限强制或明确文档边界。文件权限校验为 metadata 检查后读取（同账户替换/symlink 竞态、内存清零不在本轮威胁模型；沿用 SD-05 本机操作者边界）。
- **未来绕行面**：生成的 `tentacle_api` 客户端仍可被测试/未来代码直接构造（本轮测试正是用它验证匿名被拒）；当前生产构造点已核查唯一。后续生产代码必须使用带凭据的 adapter/`resolve_binding`，`resolve_pipeline` 仅剩测试调用（仍会把 `Unreachable` 折叠为 `None`，不得用于新的生产装配）。
- **行预算**：`src/adapters/tentacle.rs` 实测 79→206 NOCL，按 `ci/baseline.toml` 记 47 fix + 80 bounded split window（due 2027-06-30）；`pipeline/mod.rs` fix cap 34→42、`src/` fix cap 81→92、三个 seed 计数更新，均走既有 `SD-01` pit。作为可跟踪技术债记在基线文件，不阻塞本 slice。
- **测试替身**：真实 E2E 的 Mind、LLM、安全审计端为本地合成 HTTP 替身；被测的 Anaphase 生产路径、Tentacle 二进制与 Tuck gate 二进制均为真实，使用本地回环与运行时合成凭据；未验证真实模型/真实审计后端，那不属于本卡。
- **未做**：Critical 审批/续接客户端集成（另单）；`up`/工具目录、真实审计/模型、非空 Mind 记忆、governance/SIGTERM；默认 runtime 切换与旧内核归档；生产部署验证。均不在本 slice 结论内。

**结论**：本 slice 在 Anaphase 侧验收通过并合入；缺 key/错 key/撤销/过期/scope 不足均被拒绝，正确 key 在真实 Tentacle + Tuck gate 链路可发现并执行非 Critical 工具，secret 未进入日志/审计链/错误文本。该结论不等于默认 runtime 已切换或生产已部署。

## 证据归档

- [db-agent 交付报告](assets/default-switch-1-2026-12-30/REPORT-default-switch-1-caller-key-adapter-2026-12-30.md)、[计划](assets/default-switch-1-2026-12-30/PLAN-default-switch-1-caller-key-adapter-2026-12-30.md)
- [db-agent 原始证据目录](assets/default-switch-1-2026-12-30/evidence/)（命令/exit code、红队自查、真实 E2E 原始日志、红/阻塞日志、git status/diff、行预算）
- [lead 独立复跑日志](assets/default-switch-1-2026-12-30/lead-independent-rerun/)
