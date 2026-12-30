# 默认切换封口 1：Anaphase Tentacle caller-key 客户端适配 + 真实网络 E2E 计划（2026-12-30）

## 目标与边界

在唯一可写仓 `anaphase-helix`（基线 `56dad940ae76`，clean）中，让所有实际发往 Tentacle 的 gRPC RPC 携带 SD-05 每调用方 key；`tentacle_endpoint` 已配置但缺 key/空 key 时 fail-closed，不发匿名请求、不静默回退；完成真实 Anaphase + 真实 Tentacle（`--caller-keys`）+ 真实 Tuck gate 的网络级 E2E 与 secret 日志扫描。不做 Critical 审批/续接客户端集成，不改其它仓，不切默认 runtime，不 commit/push/merge，不碰 live/真实凭据。

约束遵循 `JW-Zen 工程哲学-v4.md`：事实单源（配置只读 `ANAPHASE_TENTACLE_CALLER_KEY` / 可选受保护文件，不新增 config 字段）、职责单一、契约优先复用 SDK/tonic 拦截器、显式失败不静默回退、预算化行数账本、可测量验收与停止线。

## 实现方案

1. **凭据类型（与 Tuck gate token 完全独立）**
   - 在 `src/adapters/tentacle.rs` 增加 `TentacleCallerCredential`（不新增模块，避免破坏行预算/模块声明）：只接受 SD-05 格式 `<key_id>.<secret>` 并校验字符/长度/单点分隔；手写 `Debug` 全脱敏，不实现 `Display`/`Deref`，不暴露 secret。
   - 来源单源：`ANAPHASE_TENTACLE_CALLER_KEY` 环境变量；可选 `ANAPHASE_TENTACLE_CALLER_KEY_FILE`（Unix 要求文件权限无 group/other 位 `0600` 级，读入去掉行尾换行）；两者同时设置、缺失、空串/空白、格式非法均返回具名错误，不包含 secret。只读该环境变量/受保护文件，不进入模型上下文。
2. **全 RPC 统一认证，无匿名构造**
   - `GrpcTentacleAdapter::new(endpoint, credential)` 移除无凭据的 `new(endpoint)`；使用 tonic 0.10 `with_interceptor` 在客户端通道层注入 `authorization: Bearer <credential>`，使 `ListManifests`、`ExecuteTool` 以及未来/其它实际 RPC 都自动认证，不存在绕过路径。
   - tonic `Status` 统一映射为保留 `Unauthenticated`、`PermissionDenied`、`Unavailable` 等具名 code/message 的错误字符串（不吞成功、不输出 credential/metadata）。
3. **生产构造点全部迁移并 fail-closed**
   - `src/pipeline/mod.rs`：新增 `resolve_binding_with_credential(endpoint, config, Result<Credential,String>)`；原 `resolve_binding` 仅在配置了 endpoint 时从环境读取凭据。缺 key/空 key 返回 `PipelineBinding::Unreachable { reason: 具名 caller_key_missing... }`，建立 socket 前即停止。
   - `src/identity_prompt.rs`：仅在有 endpoint 时取凭据；缺失/非法则记录 `degraded` 具名原因，不连接、不发匿名请求。
   - `src/foundation_entry.rs`：`/v1/chat` 组装 adapter 前取凭据；失败返回 `ChatError::Unavailable("tentacle_unavailable: ...")`，不发送 Tentacle RPC，不执行工具。
   - `src/bin/foundation_run.rs`：CLI 启动前取凭据，失败具名退出码 2。
   - `src/main.rs`：改用 `resolve_binding` 并保留 `Unreachable` 三态原因（不再把“配置了 endpoint 但失败”塌缩成 `Unbound`），执行点继续拒绝工具调用。
   - `src/config.rs` 不新增字段（保持 DATA-ONLY 与无额外配置事实）。
4. **既有测试迁移（不删弱断言）**
   - `tests/common/mod.rs`：定义测试专用合成凭据 helper；mock Tentacle 服务端校验每个请求 metadata 的 `authorization` 必须匹配，否则返回 `Unauthenticated`，从 mock 侧也拒绝匿名。
   - 迁移所有 `GrpcTentacleAdapter::new` / `connect_tentacle` / `spawn_real_tentacle` 调用点与 `foundation_main_path` 启动的 anaphase 进程环境；`resolve_binding` 测试改用带凭据入口保持原断言并补缺 key 不发起连接的直接断言。
   - 新增凭据单元/集成测试：格式校验、环境变量/受保护文件、双源冲突、Debug/错误脱敏、全 RPC metadata 携带。
5. **真实网络 E2E 与日志扫描**
   - 新增 `tests/tentacle_caller_key_e2e.rs`（按仓库 live 测试约定 `#[ignore]`，验收时显式运行）：启动真实 `tentacle` 二进制（`--plugins-dir ../helix-tentacle/fixtures --caller-keys <临时哈希表>`），用生产 `GrpcTentacleAdapter` 覆盖：
     - (a) 缺 key / 空 key：生产装配入口/构造前置拒绝，无 RPC、无执行副作用；
     - (b) 错 key、撤销 key、过期 key：`ListManifests`/`ExecuteTool` 均拒绝且具名 `Unauthenticated`/`INVALID_TOKEN`；
     - (c) 正确 key（`manifest:read`+`execute`）：发现 `numbers` 并成功执行非 Critical 工具；
     - (d) 仅 `manifest:read`：发现成功，执行返回 `PermissionDenied`/`INSUFFICIENT_SCOPE`；
     - (e) 扫描 Anaphase/Tentacle/Tuck 原始 stdout/stderr、journal/session events 与错误文本，secret/完整 Authorization 命中数为 0。
   - 启动真实 Tuck gate（`tuck -c <临时 config>`，`gateway.enabled=true`、`gate_auth_keys` 仅存哈希、access 规则允许 `scope=anaphase` 的 `numbers`），用生产 `HttpSecurityGate`/真实 HTTP 验证 Tuck SD-01 既有 key 认证（缺/错 401、scope 不符 403、正确 200 pass）。
   - 在 `tests/foundation_main_path.rs` 增加真实二进制链路用例（`#[ignore]`，显式运行）：真实 `anaphase --runtime foundation` + 真实 `tentacle` + 真实 Tuck gate，正确 key 经 `/v1/chat` 工具发现与执行成功；缺 key/空 key 在进入 Tentacle 前 fail-closed，Tuck/Tentacle 无该 job 记录、无执行日志；所有日志扫描 secret 命中 0。
   - 临时密钥仅运行期生成于临时目录，证据只保留脱敏日志/命令（环境变量引用，不写明文）；不修改只读仓。

## 验收测度与阈值

| 项 | 测量命令 | 阈值 / 处置 |
|---|---|---|
| 原有+新增测试 | `cargo test --all-targets` | exit 0；任一失败先定位修复，不跳过/弱化 |
| 真实网络 E2E | `cargo test --test tentacle_caller_key_e2e -- --ignored --nocapture` | exit 0；(a)-(e) 全部断言通过 |
| 真实 Anaphase+Tentacle+Tuck 二进制 E2E | `cargo test --test foundation_main_path ... -- --ignored --nocapture`（具体测试名） | exit 0；成功链通过、缺/空 key 无副作用 |
| 日志扫描 | E2E 内扫描 + 证据目录 `grep`（只扫合成 secret 模式） | secret / `Authorization: Bearer` 命中数 = 0 |
| 行数账本 | `python3 ci/check_line_budget.py --root .` | exit 0；若增长越线，按规则补 `ci/baseline.toml` seed/fix_window/split_window 并留 measured 记录，不手改 `ratchet.gen.toml` |
| 格式/空白 | `git diff --check`；新增文件 `rustfmt --check` | exit 0 |
| 仓边界 | 六仓 `git status --short` / `git rev-parse HEAD` | 仅 `anaphase-helix` 有改动，其它五仓 clean 且 HEAD 不变，无 commit/push/merge |
| 证据卡 | 生成 `REPORT-default-switch-1-caller-key-adapter-2026-12-30.md` + `evidence/default-switch-1/` | ≤1 页：`git diff --stat`、2–3 关键行号、测试读数、红队结果、未验证项、`git status --short`、E2E 原始日志/命令/exit code |

## 停止线

- 真实 E2E 发现必须修改 Tuck 或 helix-tentacle 等只读仓才能通过：立即停止并报告，不越界修改。
- 需要触碰 live/真实凭据、切默认 runtime、做 Critical 客户端审批/续接、改 `up`/工具目录/审计/记忆/governance：停止，不纳入本单。
- 任何生产路径仍可无凭据发送 RPC、或缺失 key 被吞成成功/静默回退：视为未完成，先修复再验收。
