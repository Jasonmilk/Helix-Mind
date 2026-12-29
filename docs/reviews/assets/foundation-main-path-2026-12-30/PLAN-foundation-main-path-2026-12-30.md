# Foundation 第 2 单实施计划：真实主入口接线（2026-12-30）

依据：`/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-foundation-2-main-path-2026-12-30.md`
工程哲学：`/Users/jason/Developer/Jasonmilk/临时资料存放/JW-Zen 工程哲学-v4.md`

## 1. 目标与边界

- **目标**：把已验收的 Anaphase Kernel/Runtime 接到一条真实主入口，完整保留 Helix-Mind、FlowModus/模型路由与单凭据边界、Tuck `/v1/security/gate`、HITL/安全审计、Tentacle 行动链路；旧 `run_cycle`/`pipeline` 保留为显式可回退旧路径，不静默 fallback。
- **选定入口**：`anaphase` 主二进制 HTTP `POST /v1/chat`（panel 输入框在用的真实入口），由显式开关 `--runtime foundation` 或 `ANAPHASE_RUNTIME=foundation` 选用；默认仍是 legacy，不偷切主入口。旧 `run_cycle`/`pipeline` 一行不删。
- **不做**：不改 `helix-mind` / `helix-tentacle` / `Tuck` / `FlowModus` 源码与契约；不实现 SD-03/SD-05 策略本体；不把当前控制层称为完整权限系统；不 push、不合并、不删旧路径和旧 period。

## 2. 实施项（按优先级）

### P0-A：Kernel/Runtime 主路径能力（单事实源不变）
1. Kernel 增加只追加、不改变现有 `JobState` 字段与既有 checkpoint 摘要口径的事件：
   - `ModelRouted` / `SafetyChecked` / `SecurityGateChecked`（观测事实，`apply_event` 校验运行态后不改状态，仅进同一 `SessionEventStream` 的 `data.kernel`）；
   - `RoundPlanned`（多轮计划：为 `r{round}s{i}` 步骤追加状态，用于等价 A→B→A 早停测试）。
2. Runtime 增加可选 `ControlChain`（不改 Foundation 1 默认构造行为）：
   - 模型路由端口：调用既有 `model_routing::resolve_turn_route`，按偏好/FlowModus 纯裁决锁定 `RouteSlot`，失败具名 `model_route_failed`，不 fallback。
   - 每步先经既有 `run_cycle::safety_gate::admit_detailed`（HITL 四值闭集 + `SafetyAdapter::audit`，审计 `Err` → Block，reason `audit_unavailable: ...`），再经 `HttpSecurityGate` 真实查询 `/v1/security/gate`；拒绝写 `LedgerRecord::Blocked`，reason 沿用 SD-01 的 `gate_auth_failed` / `gate_insufficient_scope` / `gate_unavailable` / `gate_reject` / `gate_hitl_required`（映射收拢到 `GateVerdict::blocked_reason` 单处）。
   - 无门时保留既有语义：高风险 `capability-undeclared` 阻断，低风险记录 `gate=none` 后放行。
   - 多轮计划支持：模型可继续给 calls；每轮后计算 `(calls, 本轮 evidence)` 签名，非连续重复（A→B→A）立即 `no_progress_stop` 失败并落 checkpoint；轮数上限取配置 `run_cycle.cycle_cap`，超限具名失败。
   - 行动仍只经 `ActionPort` / `TentacleAction`，携带 `trace_id`、身份标签、`seen_entropy_bloom`。
3. 旧 period 只读：`inspect_period` 用 `SessionJournal::open_replay` + `Kernel::replay`；旧 period 缺 `data.kernel` 返回 `legacy_read_only`（`MissingKernelPayload` 具名），不删不改文件、不回报成功。

### P0-B：真实入口与适配器装配
1. 新增 `foundation_entry`：
   - `--runtime` / `ANAPHASE_RUNTIME` 显式开关；未知值启动报错退出，不静默当 legacy。
   - `POST /v1/chat` 在 `gate_ok` 后分流：显式 foundation 模式直接走新 Runtime 并返回；任何错误都在新路径具名返回，绝不调用 `run_cycle`/`pipeline`。
   - foundation 模式要求配置 `mind_endpoint` / `tentacle_endpoint` / `reasoning_endpoint` / `tuck_endpoint` / `session_events_path`，缺项 503 具名。
   - 装配真实适配器：`GrpcMindAdapter`、`HttpReasoningAdapter`（带 RouteSlot）、`GrpcTentacleAdapter`、`HttpSecurityGate`（可选 Bearer `ANAPHASE_SECURITY_GATE_TOKEN`）、`HttpSafetyAudit`（`ANAPHASE_SAFETY_AUDIT_URL`，未配置/不可达/非 2xx 返回 `Err` → 审核不可用 Block）、默认 `HITLApprover::default()`（无应答者 fail-closed）。
   - 请求 `identity_labels` 可选对象原样传给 GateCheck 与 Tentacle；`job_id` 指向旧 period 时返回 `409 legacy_read_only`，指向已支持之外的续聊不静默跳过。
   - 新增只读 `GET /v1/runtime/info`、`GET /v1/runtime/period?id=`（内核/旧 period 状态）。
2. 旧路径保留：`run_cycle`/`pipeline` 及默认 `/v1/chat` 行为不变；仅加显式开关与分流。

### P1：测试与证明
1. 新增 `tests/foundation_main_path.rs`（真实 `anaphase` 二进制 + 本地契约兼容服务：mock gRPC Mind/Tentacle、脚本 HTTP 模型上游、FlowModus 契约/路由服务、Tuck gate 服务、审核服务；合成凭据，无付费 API key）：
   - 成功路径：FlowModus 路由锁定（`route` 审计事件）、Mind 记忆、Tuck gate Pass、审核 allow、Tentacle 执行、evidence/ledger/reply、身份标签传入 gate、全行 `data.kernel`、replay 一致。
   - 失败路径：Tuck 401 / 403 / 503 / 200 reject；HITL 不可用 Block；审核不可用 Block / 审核拒绝 Block；均不触达 Tentacle。
   - A→B→A 早停：三轮 A/B/A 后 `no_progress_stop`，不在第四轮继续。
   - 旧 period：`legacy_read_only` + `MissingKernelPayload`，文件字节不变，`job_id` 续聊 409。
   - 显式开关：默认 legacy；foundation 失败不回落旧路径（响应与账本均在 foundation 路径内结束）。
2. Runtime 级 HITL 夹具测试（合成 `HITLApprover`）：AllowedOnce 放行 / Rejected / Cancelled / Unavailable 四值分别落 named reason，拒绝路径不触达 Tentacle。
3. 既有测试全绿，不删弱旧断言。

### P2：预算与文档
- 新增文件按实测登记 `ci/baseline.toml` seeds + 新 pit `FOUNDATION-MAINPATH-02`，修改文件登记 `fix_window`；`src/` 目录 allowance 实测更新并在报告说明，不 broad re-base。
- 产出：一页方案/现状、证明报告、不变量/风险清单、改动范围清单、证据 `.txt`；交付后停下等 lead 验收。

## 3. 判据 / 测量命令 / 阈值 / 处置

| 项 | 测量命令 | 阈值 | 不满足处置 |
|---|---|---|---|
| 全量测试 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH CARGO_NET_OFFLINE=true cargo test --all-targets` | exit 0，0 failed；既有 626 passed 不减 | 修复后重跑；禁止 skip/删弱断言 |
| 主入口测试 | `cargo test --test foundation_main_path -- --nocapture` | 全部通过 | 定位真实链路，不放宽判据 |
| Kernel/Runtime 专项 | `cargo test --test kernel_foundation --test foundation_vertical_slice --test foundation_ownership_guard` | 全部通过 | 修复；ownership 禁止 runtime 直写事件文件 |
| 行预算 | `python3 ci/check_line_budget.py --root .` | exit 0，PASS ratchet held | 只登记实测 seed/fix_window/allowance，不 broad rebase |
| 原始日志 | 上述命令输出保存至项目目录 `evidence/*.txt`（含 exit code）与 `git status --short` | 齐全、原始 | 补齐 |
| 停止线 | 任一 P0 语义无法通过真实主入口验证；需改其他仓契约 | — | 停下说明缺口，不伪造 live/不写假 key、不跨仓大改 |

## 4. 执行顺序
1. 建 worktree：`/Users/jason/Developer/Jasonmilk/.foundation-main-path/anaphase-helix`，分支 `db-agent/foundation-main-path`（基于 `rs@3c06c75`），补齐该目录测试所需生态仓只读符号链接（不改其他仓）。
2. 改 Kernel 观测/多轮 → `safety_gate` detailed + `GateVerdict::blocked_reason` → Runtime ControlChain/多轮/legacy inspect → `HttpSafetyAudit` → `foundation_entry` → main 开关/路由 → 测试。
3. 跑全量 + 专项 + 预算，写实测预算登记；整理原始日志、报告、范围清单与迁移建议。
4. 停下交付，不 push、不合并、不删旧路径/旧 period。