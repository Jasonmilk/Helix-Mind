# SD-05 实施计划：Critical 人类带外批准、调用方认证与停止态（2026-12-30）

## 边界与基线
- 仅写 `helix-tentacle`；基线 `rs@6ea0028`（HEAD `6ea00282d7c2792eab160111171a754aa08c4f2c`，进入任务时工作树 clean；基线全量测试 222 passed（Security-2 收口读数，见 `evidence/security-2/02-full-cargo-test-workspace.log`））。只读五仓 `anaphase-helix@56dad94`、`Tuck@b2389ce`、`helix-mind@bdb48a2`、`Cellrix@567e416`、`FlowModus@94d5f22` 不动。
- 交付方式：本地工作树交付，**不 commit / push / merge**；按用户指令优先于任务卡“E0 首个独立提交”的提交动作——E0 保留为独立变更单元（独立 ADR、独立文件/测试与相同文件改动），不代签、不改总账/其他仓。不触 live/真实凭据/公网。
- 工程红线（JW-Zen）：单一安全运行时与单一门顺序；策略/身份/状态持久化只在 `tentacle-core`；fail-closed；无自动同意/无测试后门 flag；不新增默认 ProcessTool/shell；不做 OS 沙箱，不宣称关闭 SD-03；文档不出现大厂名称/专有名词；不跑全仓格式化制造无关 diff。
- 停止线：若需改已签 ADR 语义、触只读仓/总账、引入默认自动批准或外网/真实密钥，立即停手并报告。

## P0：E0 独立先导变更（元数据/链路本地 IP 字面量收紧）
1. `tentacle-core/src/network.rs` 新增 `is_link_local_or_metadata_ip`：先 `canonical_ip`（含 IPv4-mapped），拒绝 `169.254.0.0/16`、`fe80::/10`、`100.100.100.200`、`168.63.129.16`、`fd00:ec2::254`。
2. `NetworkPolicy::from_entries` 返回 `ip_literal_forbidden[entry=...]`；`check_url_parts`/`filter_resolved_ips` 的显式 IP 字面量分支在 allowlist 匹配前再次拒绝；loopback/RFC1918/其它 ULA 显式 IP 仍允许。
3. 新增 `docs/decisions/ADR-0006-deny-link-local-and-metadata-ip-literals.md`（Active，不覆写既有 ADR）；同步 README / README.zh-CN / safety / architecture。
4. 单测正反覆盖：6 类禁止地址（含 IPv4-mapped/metadata）、允许的 loopback/私网、URL 与解析结果双入口拒绝。

## P1：核心安全运行时（approval / caller_auth / security / operator_bridge）
1. `caller_auth.rs`：每调用方密钥表（`<key_id>.<secret>`）；只存 SHA-256；常数时间比较；未知 key_id dummy 比较；scope/revoked/not_after 校验；secret 不进日志/响应/错误；拒绝未知字段/非法格式；支持非 hex 高熵 secret。
2. `approval.rs`：`CriticalCategory` 五类、`CriticalPolicy` 仅可升级 manifest Critical（最多 64 项）；规范化参数动作指纹；`SecurityRuntime` 状态目录 0700/0600（`freeze.json`/`approvals.json`/`audit.jsonl`/`operator.sock`）；原子写；AllowedOnce 账本（句柄 `apv_<request_id>.<48hex>` 只存 SHA-256；绑定 tool+caller+params+expiry；TTL 上限、队列上限、单 caller 上限、去重）；批准后原 caller 原参数单次消费；拒绝/过期/重放/换参/换 caller/伪造/撤销/重启失效；重启旧 Pending/Approved → `InvalidatedRestart`；freeze 撤销 Pending/Approved 且持久；损坏/不可读 fail-closed。
3. `security.rs`：线程局部上下文 + 全局运行时；唯一顺序 `freeze → 权限门 → Critical 批准门 → 执行`；`execute_authorized_with_context` / `execute_stream_authorized_with_context`；`guard_direct_execution` 兜底工具内部直接 `execute`（`wasm_tool.rs`、`js_tool.rs`、`targeted_scraper.rs`、`runtime_loader.rs`、`controlled_cli.rs`）。
4. `operator_bridge.rs`：本机 Unix socket 0600 桥；hello 校验 `{op:"hello",tty:true,pid}`；命令 `approve/deny/freeze/unfreeze/status/quit`；连接时下发 status/审批卡；不暴露任何网络批准 API。
5. 删除生产 `NoopConsensus` 自动同意路径；`error.rs` 新增 `ApprovalPending/ApprovalDenied/ApprovalUnavailable/ExecutionFrozen/SecurityStateUnavailable`。

## P2：主二进制、操作者客户端与三传输接线
1. `crates/tentacle/src/main.rs`：新增 `--security-state-dir`、`--critical-policy`、`--caller-keys`、`--approval-ttl-ms`、`--approval-max-pending`、`--approval-max-per-caller`；配置/运行时/桥初始化失败启动期 `exit(1)`；`--critical-policy` 缺状态目录 `exit(1)`；`--consensus` 任值 `exit(1)`；启动 `OperatorBridge` 并 `install_global_runtime`；stdio 顶层 `approval_handle` + 机器可读 JSON code。
2. 新增 `crates/tentacle/src/bin/tentacle-operator.rs`：stdin/stdout 必须 `IsTerminal`，否则拒绝并 `exit(2)`；连接状态目录 socket，展示审批卡/status/decision/freeze/error，逐行发送命令。
3. `tentacle-transport-http`：认证中间件位于 CORS 外层（空表 503 `GATE_AUTH_UNAVAILABLE`；缺失 401 `AUTH_MISSING`+`WWW-Authenticate`；无效 401 `INVALID_TOKEN`；scope 不足 403 `INSUFFICIENT_SCOPE`）；manifest 需 `manifest:read`，execute/execute_stream 需 `execute`；`x-tentacle-approval-handle`；待批 428 `APPROVAL_PENDING`（challenge 字段）、拒绝/停止 403、不可用/状态损坏 503；`POST /v1/freeze` 404。
4. `tentacle-transport-grpc`：4 个 RPC 先认证 metadata `authorization`（空表 `Unavailable GATE_AUTH_UNAVAILABLE`、缺失 `Unauthenticated AUTH_MISSING`、无效 `Unauthenticated INVALID_TOKEN`、scope 不足 `PermissionDenied INSUFFICIENT_SCOPE`）；manifest:read/execute 分权；`x-tentacle-approval-handle`；`execute_authorized_with_context`；映射 `FailedPrecondition("APPROVAL_PENDING: ...")`、`PermissionDenied("APPROVAL_DENIED/EXECUTION_FROZEN: ...")`、不可用 `Unavailable`。
5. `tentacle-transport-mcp`：crate 文档写明 stdio 本机父进程信任边界、未来网络 MCP 必须认证；`_meta.approvalHandle`；`execute_authorized_with_context`；JSON-RPC `-32004..-32008`，权限仍 `-32003`。

## P3：测试迁移与 SD-05 真实 E2E
1. 现有 E2E 全部补 `write_test_caller_keys`（`alice`/`unit-secret`）与 `--caller-keys`/Authorization metadata；不跳过、不弱化断言（保留 `controlled_cli_e2e.rs:347` 耗时断言）；HTTP/gRPC 跨传输集成测试同样迁移并保持原有 `EchoTool` 断言。
2. 新增 `crates/tentacle/tests/sd05_critical_approval_e2e.rs`（真实主二进制 + 真实本机 PTY `/usr/bin/script -q -F /dev/null`；短 `/tmp` 状态目录避开 Unix socket 路径上限）8 项：
   - stdio 待批→PTY 批准→单次→重放/伪造/换参拒绝、deny、重启失效、审计只真实 allow；
   - TTL 过期后迟到批准拒绝且无副作用；
   - 非 TTY operator exit2；freeze 撤销待批、带句柄/伪造 `unfreeze` 参数仍阻断；跨重启保持；新 PTY 解冻后回待批；
   - HTTP 认证/scope/空表/撤销/过期/缺头/伪造/每调用方矩阵（含 `/execute_stream`、并发抢用恰好一次 200+403、`POST /v1/freeze` 404）；
   - HTTP freeze 跨重启；
   - gRPC 认证/审批/重放 E2E；
   - `--consensus` 拒绝 + operator 非 TTY；
   - 辅助函数自检（避免 dead_code）。
3. core 直接 guard 单测：无状态目录 Critical fail-closed、批准后直接 guard 单次、重放拒绝、freeze 阻断。
4. 传输层单测：caller_auth 解析/校验、HTTP 状态与 scope、gRPC 认证/ revoked/expired/scope、MCP Critical 全映射与无运行时 fail-closed。

## P4：文档与证据收口
1. 新增 `docs/decisions/ADR-0007-critical-approval-caller-auth-and-freeze.md`（Active，不覆写 ADR-0002..0006）；写清策略五类、统一门顺序、AllowedOnce、操作者威胁模型、freeze、调用方密钥表、跨传输映射与未做边界。
2. 同步 `README.md`、`README.zh-CN.md`、`docs/spec/{safety,architecture,contract}.md`：移除 SD-05 OPEN/旧 `--consensus`/旧动态共识已实现表述；保留 SD-03 未全关、非 OS 沙箱、trust-layer 不强制 permissions、本地操作者同账户边界。
3. 验证：`cargo test --workspace`（完整退出码/通过数/无 ignored）；`cargo test -p tentacle-tools --features scraper`、`--all-features`；`git diff --check`；新文件 `rustfmt --check`；清理调试日志。
4. 故障注入红→绿（F1 关闭 Critical 门；F2 破坏单次消费；F3 绕过 freeze；F4 绕过 HTTP 调用方认证；F5 破坏重启失效；逐项备份→注入→红→恢复→cmp→绿，记录 exit code 与日志）。
5. 红队自查记录 + 未验证/残余风险；输出 ≤1 页交付证据卡 `REPORT-sd05-*.md`、`PLAN-sd05-*.md` 与 `evidence/sd-05/`（diff --stat、关键行号、测试/注入/红队、最终 `git status --short`）。

## 最终验收判据（全部满足）
- [x] E0 独立 ADR-0006 + 策略编译/运行双拒绝 + 正反单测通过；
- [x] Critical 门覆盖 stdio/HTTP/gRPC/MCP/stream/直接 Tool；无状态目录 fail-closed；
- [x] AllowedOnce 绑定与单次消费、重启失效、freeze 持久、非 TTY 拒绝、无自动同意/网络批准 API；
- [x] HTTP/gRPC 每调用方认证与空表 fail-closed、scope/撤销/过期拒绝、密钥不泄露；
- [x] 真实主二进制 + 真实 PTY E2E 8 项通过（含并发抢用/审计/无副作用断言）；
- [x] 全量 workspace 测试 exit 0（基线 222 → 245 passed，0 failed/0 ignored）；tools scraper 32 passed、all-features 56 passed；
- [x] 故障注入 F1–F5 均红→恢复→绿；红队记录与未验证项如实落盘；
- [x] 文档/ADR-0007 同步，`git diff --check` 0，新文件 rustfmt clean，最终改动仅 `helix-tentacle` 本地工作树未 commit。

## 执行清单
- [x] P0 E0 元数据 IP 收紧
- [x] P1 核心安全运行时
- [x] P2 主二进制/operator/三传输接线
- [x] P3 测试迁移与真实 E2E
- [x] P4 文档、故障注入、红队与证据卡
