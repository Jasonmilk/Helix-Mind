# 计划：Anaphase Tentacle Critical 审批客户端接线（2026-12-31）

## 目标与边界

按 `db-agent-handoff-critical-approval-client-2026-12-31.md` 完成客户端闭环：真实 gRPC 状态具名分类、handle 仅在内存与显式续接 metadata 中传递、`/v1/chat` 呈现 pending、显式续接单条工具调用、`up` 注入 0700 security-state-dir 并展示 operator 命令。

- 唯一可写仓库：`anaphase-helix`；不 commit/push，不改只读五仓。
- 不弱化本地 HITL/安全门，不改 B17/安全总账，不切默认 runtime。
- 所有新增/改动完成后：rustfmt、`git diff --check`、`ci/check_line_budget.py`、相关测试与新增真实 E2E、handle 全盘扫描；全量 `cargo test --all-targets` 按既有工程债如实登记。

## JW-Zen 实施顺序

### P0 单一事实源与具名边界（适配器层）

1. 在 `src/adapters/tentacle.rs` 增加 `TentacleExecutionError` 具名变体：`ApprovalPending`、`ApprovalDenied`、`ExecutionFrozen`、`ApprovalUnavailable`、`SecurityStateUnavailable`、`ApprovalProtocolError`、`Other`。
2. 严格解析 `APPROVAL_PENDING: <challenge JSON>`（先解析、后产生任何错误/日志；坏 JSON/缺字段/多余不合法字段只返回具名协议错误，绝不回显原始 status message）。
3. `ApprovalHandle` 使用 redacted Debug/Display；只在显式续接时把 `x-tentacle-approval-handle` 加到 tonic metadata，调用方 `Authorization` 拦截器保持必选。
4. 现有 `execute_tool`/`execute_tool_with_labels` 兼容接口保留，既有 caller auth 错误字符串不变。

**判据/测量命令**：`cargo test --lib adapters::tentacle` 与新增单测；断言 6 类状态各自映射、坏 JSON/缺字段不 pending、无 handle 字符串泄露、续接 metadata 只在该路径出现、无 key 仍失败。

### P0 运行时 pending 与显式续接（不重跑 LLM）

1. 新增 `src/runtime/approval.rs`：内存 `ApprovalRegistry`（按 `request_id` 保存原 tool/参数/调用方 action/identity labels/trace/bloom/handle；handle 仅内存）；`begin_resume` 单飞 + 单次消费，终态/失败后不可复用，重启进程自然清空；operator hint 由 `ANAPHASE_TENTACLE_OPERATOR_COMMAND` 或默认占位生成。
2. `ActionPort` 增加带 approval handle 的显式续接方法；`TentacleAction` 透传。
3. `KernelEvent`/`JobStatus`/`JobState`/`LedgerRecord` 增加 `ApprovalPending` 与 `ApprovalResumed` 具名记录（无 handle）；pending 保留 step running，job 进入 `ApprovalPending`，停在此处不继续后续步骤。
4. `execute_controlled_steps` 在进入 transport 失败分支前分流 pending：先完成本地 HITL + Tuck gate 才调用 Tentacle；pending 记录后才注册到 registry；其他具名错误分别记录，不折叠成普通 transport failure。
5. 续接由新 HTTP 接口 `POST /v1/approvals/resume`（仅接受 `request_id`）驱动：从 registry 取原调用，创建独立续接 journal（不调用 LLM/不重规划/不追加工具），只重放该工具调用；拒绝/过期/冻结/不可用/坏协议均具名不执行；重复续接/未知 id fail-closed 不触达 Tentacle。成功副作用由 Tentacle 执行一次，registry 消费后再次续接必失败。

**判据/测量命令**：新增适配器/registry/runtime 单测 + `cargo test --lib`；断言 pending 不写 journal 参数以外的 handle；重复续接、未知续接、换参/换工具（接口根本不接受）均不触达 Tentacle。

### P0 待批呈现与 `up` 启动面

1. `/v1/chat` 当 job 为 `ApprovalPending` 返回 HTTP 428 JSON：`status=approval_pending`、`pending=true`、`approval` 对象及顶层字段含 `tool/request_id/expires_at_ms/action_fingerprint/critical_reason/operator_hint/resume_url`，`done/success=false`，不含 handle；SSE 请求同样返回该 JSON（不走成功帧）。
2. `up` 在状态目录下创建 `security-state`（0700，失败不放宽），启动 Tentacle 时始终传 `--security-state-dir <该目录>`；支持 `HELIX_CRITICAL_POLICY` 时原样透传 `--critical-policy`；在启动输出打印可复制 `tentacle-operator --security-state-dir <同一目录>`；Anaphase 环境注入同一命令/hint 来源；停机清理只删凭据/launcher，不删安全状态账本；检查 Unix socket 路径预算并 fail-closed 提示更短状态目录。
3. 调整 `tests/up_tool_catalog_e2e.rs` 临时目录为短 `/tmp` 路径以适配真实 macOS `operator.sock` 104 字节限制；新增 `up` 真实启动断言：security-state 目录 0700、`operator.sock` 存在且可连接、输出 operator 命令可执行（真实 PTY `status`）。无自动批准路径，无凭据/handle 写日志。

**判据/测量命令**：`cargo test --bin up` 单测（命令拼装/状态目录/策略透传/退出码不回归）；`cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1 --nocapture` 全绿。

### P0 真实 E2E 与 handle 扫描

1. 新增 ignored 真实 E2E（`tests/up_tool_catalog_e2e.rs` 内或独立文件）：真实 `tentacle`（`--security-state-dir`、`--critical-policy`、受控 CLI `critical_cli` 真实写文件）+ 真实 `anaphase` + 真实 PTY `tentacle-operator`（`/usr/bin/script -q -F /dev/null ...`），LLM/Mind/FlowModus/Tuck/audit 用本地合成替身。
2. 场景：
   - 首次 Critical 调用 → HTTP 428 pending 且副作用文件不存在；
   - PTY 看到审批卡并 `approve <request_id>`，`POST /v1/approvals/resume` 只执行一次，副作用文件出现一次且内容正确；
   - 再次续接 → 具名失败且无第二次执行；换参/换工具请求被接口拒绝且无执行；`deny` 后显式续接 → 具名拒绝且无执行；`freeze` 下续接 → 具名冻结且无执行；独立短 TTL stack 覆盖过期具名失败；重启 Anaphase 后旧续接 fail-closed；普通 `numbers` 调用仍成功。
   - 扫描 stdout/stderr、journal、ledger、session events、HTTP 响应与工作树无 handle 明文（测试内只在内存中标记 handle 并断言日志不打印）。
3. 保留并重跑既有相关回归：`approval_outcome`、`safety_gate`、`foundation_main_path` mock/real、`tentacle_caller_key`/`tentacle_caller_key_e2e`、`up_fail_closed`、`security_gate`、`tuck_gate`、`execution_gate`、`replay_guard`。

**判据/测量命令**：上述测试全部通过；`ci/check_line_budget.py` PASS；`git diff --check` PASS；`rustfmt --check` 改动文件 PASS；`git status --short` 仅包含预期工作树改动；证据卡记录命令、退出码与关键行号。

## 停止线

- 若必须修改只读仓/Cellrix UI、必须改弱既有本地 HITL 语义、或需要真实模型/安全审计后端才能验证：立即停下报告，不悄悄越界。
- 若全盘扫描发现 handle 落入任何磁盘/日志/HTTP 响应：停止收口，先修复泄露面再继续。
- 若无真实 operator PTY 批准 → 显式续接链路可运行：不得宣称完成。
