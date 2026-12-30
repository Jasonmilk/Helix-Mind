# SD-05 交付证据卡：Critical 人类带外批准、调用方认证与停止态（2026-12-30）

- 状态：**代码/测试/文档完成，停在本地工作树等待验收**；未 commit/push/merge。仅改 `helix-tentacle`（基线 `rs@6ea0028` = `6ea0028…`，进入任务时 clean；只读五仓与总账未动）。E0 保留为独立 ADR/变更单元，未提交。
- 范围：统一门 `freeze → 权限门 → Critical 批准 → 执行`（stdio/HTTP/gRPC/MCP、unary/stream、工具内部直接调用）；AllowedOnce 持久审批；本机真实 TTY 操作者审批/拒绝/freeze/unfreeze；HTTP/gRPC 每调用方密钥认证与空表 fail-closed；跨传输错误映射；删除生产自动同意路径 `NoopConsensus`/`--consensus`。不做 OS 沙箱、不改 trust-layer 权限语义、不做 Anaphase/Tuck 客户端适配。

## 1. 关键强制点（文件:行号）

- 统一门顺序：`crates/tentacle-core/src/permission.rs:454-483`（`execute_authorized` / `execute_stream_authorized`：`check_freeze → PermissionGate::authorize → guard_direct_execution → with_guarded_execution`）；`crates/tentacle-core/src/security.rs:144`（`guard_critical`）、`:184`（`guard_direct_execution`）、`:196/:209`（带上下文入口）。
- AllowedOnce / freeze：`crates/tentacle-core/src/approval.rs:422`（open/重启失效，`:493`）、`:537`（`check_frozen`）、`:553`（`set_frozen`）、`:640`（`create_or_get_pending`）、`:757`（`resume_and_consume` 锁内消费并持久化）、`:881`（`approve_by_operator`）、`:1084`（socket 0600）。调用方密钥：`crates/tentacle-core/src/caller_auth.rs:137`（严格解析）、`:208`（`verify_bearer` 常数时间/dummy/scope/revoked/expiry）、`:332`（常数时间比较）。
- 操作者根与启动拒绝：`crates/tentacle-core/src/operator_bridge.rs:45-51`（本机 Unix socket 0600）、`:209-224`（hello `{op:hello,tty:true,pid}`）；`crates/tentacle/src/bin/tentacle-operator.rs:61-65`（非 TTY `exit(2)`）；`crates/tentacle/src/main.rs:109`（`--consensus` 任值 `exit(1)`）、`:222-315`（keys/policy/runtime 初始化失败不启动、未配置状态目录 Critical fail-closed）。直接工具兜底：`wasm_tool.rs:72`、`js_tool.rs:70`、`targeted_scraper.rs:247`、`runtime_loader.rs:403,516`、`controlled_cli.rs:1110`。
- 传输认证/审批映射：`crates/tentacle-transport-http/src/lib.rs:112`（CORS 外层认证中间件，空表 503/缺头 401+`WWW-Authenticate`/无效 401/scope 403）、`:225`（428 pending challenge）、`:251-262`（denied/frozen）；`crates/tentacle-transport-grpc/src/lib.rs:69`（`authenticate`）、`:114-121`（`FailedPrecondition`/`PermissionDenied`/`Unavailable`）；`crates/tentacle-transport-mcp/src/lib.rs:199`（`_meta.approvalHandle`）、`:256-284`（`-32004..-32008`）。
- E0：`crates/tentacle-core/src/network.rs:318`（`is_link_local_or_metadata_ip`）、`:61/:134/:182`（策略编译/URL/IP 分支三处拒绝）；`docs/decisions/ADR-0006-…` Active。SD-05 决策：`docs/decisions/ADR-0007-critical-approval-caller-auth-and-freeze.md` Active；README/README.zh-CN/`docs/spec/{safety,architecture,contract}.md` 已同步并保留诚实边界。

## 2. 验证读数（日志与原始输出在 `evidence/sd-05/`）

| 项 | 命令 | 结果 |
|---|---|---|
| 全量回归 | `cargo test --workspace` | **exit 0，245 passed / 0 failed / 0 ignored**（基线 222，+23） |
| tools 变体 | `cargo test -p tentacle-tools --features scraper` / `--all-features` | exit 0，**32 passed** / **56 passed**，0 failed |
| SD-05 真实主二进制 E2E | `crates/tentacle/tests/sd05_critical_approval_e2e.rs`（8 项，真实 PTY 夹具） | 8 passed（含 stdio/HTTP/gRPC/过期/freeze 跨重启/`--consensus`；`http_caller_auth_freeze_and_critical_approval_matrix` 并发抢用恰 `[200,403]` 且审计 allow 1 次） |
| 既有 E2E/跨传输迁移 | runtime 5、controlled-cli 4、security-1 4、security-2 3、transport-integration 11、HTTP integration 7 | 全部通过；未跳过/弱化断言 |
| 直接 guard 单测 | `crates/tentacle-core/src/security.rs:226` 起 | 1 passed，含无状态目录 fail-closed/单次/freeze |
| 故障注入 F1–F5 | 逐项备份→注入→对应 E2E 红（exit 101）→恢复原文件 `cmp` 一致→复跑绿（exit 0）：关闭 Critical 门、破坏单次消费、绕过 freeze、绕过 HTTP 调用方认证、破坏重启失效 | **5/5 红→绿**，见 `fault-injection-summary.txt` 与 `fault-injection-F{1..5}-{red,green}.log` |
| 静态检查 | `git diff --check` exit 0；6 个新增文件 `rustfmt --check` rc=0；无 `dbg!`/调试输出残留 | 通过，见 `static-checks.txt` |

## 3. 红队结果与未验证/边界（详见 `red-team-self-review.md`）

- 红队 20 项绕过尝试全部被拒绝/具名失败：空密钥表、缺/坏/撤销/过期密钥、scope 不足、待批越权、伪造句柄、换 caller/换参数、重放（HTTP/stdio/gRPC/MCP）、并发抢用、过期迟到批准、重启旧句柄、freeze 后带句柄/参数注入 `unfreeze`、`POST /v1/freeze` 404、非 TTY operator、`--consensus noop`、MCP 全映射、工具内部直接 guard；无拒绝路径产生副作用文件（E2E 逐项断言）。
- **已接受的残余风险（威胁模型外，不是已修复）**：同 OS 账户本机进程可访问 0700 状态目录/0600 `operator.sock` 并伪造 hello `{tty:true,pid}`（服务端 `tty`/`pid` 为客户端自报）；同账户可篡改/删除状态文件；freeze 不强杀已运行工具；外部 Rust 嵌入方绕过 `execute_authorized*` 直接调用未挂 guard 的自研 Tool 不受框架强制；stdio/MCP-stdio 为本机父进程信任边界，无网络 MCP；非 OS 沙箱，SD-03 未全部关闭，trust-layer 仍不强制 `permissions`（但受 freeze/Critical 门覆盖）。
- **未验证项**：真实跨机/远程操作者、网络 MCP/CAP、Anaphase/Tuck 密钥端到端（不在本卡）；OS 级审计；硬件终端（仅本机 PTY，且 Unix socket 路径需短目录）；Windows/非 Unix；磁盘满/只读状态文件 E2E（仅损坏单测与源码 fail-closed 路径）；`controlled_cli_e2e.rs:347` 耗时断言原样保留，属时间敏感断言，繁忙机器可能偶发抖动（本轮最终回归通过）。

## 4. 改动与最终状态

- `git diff --stat`（已跟踪 26 文件）：**1750 insertions(+), 320 deletions(-)**；未跟踪 8 文件：`approval.rs` 1682、`caller_auth.rs` 609、`operator_bridge.rs` 445、`security.rs` 307、`tentacle-operator.rs` 239、`sd05_critical_approval_e2e.rs` 1485、`ADR-0006` 43、`ADR-0007` 90 行。
- 最终 `git status --short`：26 个 `M`（README×2、core `consensus/error/lib/network/permission`、tools `controlled_cli/js_tool/runtime_loader/targeted_scraper/wasm_tool`、三传输 + HTTP/tests + 跨传输 integration、`tentacle/{Cargo.toml,src/main.rs}`、既有 4 个 E2E、`docs/spec/{architecture,contract,safety}`）+ 8 个 `??`（5 个 core/operator 新文件、`crates/tentacle/src/bin/`、SD-05 E2E、ADR-0006、ADR-0007）；原样见 `final-repo-status.txt` 与 `diff-stat.txt`。
- 证据根：`/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/sd-05/`；交付卡：`REPORT-sd05-critical-approval-and-caller-auth-2026-12-30.md`、`PLAN-sd05-critical-approval-and-caller-auth-2026-12-30.md`。
