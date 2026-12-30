# SD-05 红队自查与绕过记录（2026-12-30）

范围：仅 `helix-tentacle` 本地临时目录/回环端口/合成密钥/合成 PTY；未触真实凭据、公网、live 系统或只读生态仓。下面“证据”为仓内测试文件行号或命令结果；原始输出见本目录日志。

## 1. 尝试且被阻断/拒绝

| # | 绕过尝试 | 结果 | 证据 |
|---|---|---|---|
| R1 | 空 `--caller-keys` 表匿名访问 HTTP manifest/execute | 503 `GATE_AUTH_UNAVAILABLE`，无副作用文件 | `sd05_critical_approval_e2e.rs:857,866` |
| R2 | 缺失 `Authorization` | 401 `AUTH_MISSING` + `WWW-Authenticate: Bearer`，响应不泄 secret | 同文件 `:872-879` |
| R3 | 错误密钥/未知 key_id/已撤销/已过期/格式错误（HTTP 与 gRPC） | 401 `INVALID_TOKEN` / gRPC `Unauthenticated`；响应不含 secret 或哈希 | 同文件 `:888-915`；HTTP 单测；gRPC 单测 `:729,807` |
| R4 | 仅有 `manifest:read` 的调用方调用 execute | 403 `INSUFFICIENT_SCOPE`，不创建副作用文件 | 同文件 `:924-942`；gRPC `:778-795` |
| R5 | Critical 未批准直接执行（含 `/execute_stream`） | 428 `APPROVAL_PENDING`（gRPC `FailedPrecondition: APPROVAL_PENDING`；stdio 机器码），无副作用文件 | 同文件 `:953-958,1069-1073`；gRPC；stdio 流程 |
| R6 | 伪造审批句柄 | 403 `APPROVAL_DENIED`；stdio 同拒绝，无副作用 | 同文件 `:960-968,551-556` |
| R7 | 换调用方冒用已批准句柄（eve） | 403 `APPROVAL_DENIED`，无副作用 | 同文件 `:971-987` |
| R8 | 换参数/换目标文件复用句柄 | 403 `APPROVAL_DENIED`，目标文件不存在 | 同文件 `:988-1019` |
| R9 | 已消费句柄重放（HTTP/stdio/gRPC/MCP） | 403 / `approval_already_consumed`；MCP `-32005` | 同文件 `:1049-1055,544-546,1428-1433`；MCP 单测 `:923-930` |
| R10 | 两个线程并发抢用同一已批准句柄 | 恰一个 200、其余 403；审计 allow 恰 1 次 | 同文件 `:1101-1155` |
| R11 | 过期后操作者迟到批准并 resume | 操作者输出 `request expired`；resume `APPROVAL_DENIED`，无副作用 | 同文件 `:675-703` |
| R12 | 批准后停服重启复用旧句柄 | `approval_invalidated_restart` 拒绝，无副作用 | 同文件 `:626-633`；故障注入 F5 反证 |
| R13 | freeze 后带有效句柄或用工具参数写 `unfreeze` | 403/stdin 机器码 `EXECUTION_FROZEN`，不新建待批、无副作用 | 同文件 `:1157-1184`；stdio freeze 测试 `:705-768` |
| R14 | 通过 HTTP API 触发/解除 freeze 或批准 | `POST /v1/freeze` 返回 404；无批准/解冻 API | 同文件 `:1168-1172` |
| R15 | 非 TTY 执行 `tentacle-operator` | 打印拒绝并 `exit(2)` | 同文件 `:712-730,1465-1476` |
| R16 | 传 `--consensus noop` 恢复自动同意 | 启动期 `exit(1)`，stderr 明示已移除 | 同文件 `:1443-1462` |
| R17 | freeze 跨服务重启后继续执行 | HTTP/stdio 重启后仍 403/`EXECUTION_FROZEN`；新操作者 TTY 才能解冻 | 同文件 `:1218-1275,705-768` |
| R18 | 工具内部绕过传输直接 `Tool::execute` | 生产内置工具均调用 `guard_direct_execution`；核心单测验证直接 guard 无状态目录 fail-closed、批准后单次、重放拒绝、freeze 阻断 | `security.rs` 测试 `:226` 起；`wasm_tool.rs:72`、`js_tool.rs:70`、`targeted_scraper.rs:247`、`runtime_loader.rs:403,516`、`controlled_cli.rs:1110` |
| R19 | MCP：待批/批准/重放/freeze/拒绝/无运行时 | `-32004` 待批、approve 后单次成功、重放/拒绝 `-32005`、freeze `-32006`、未配置运行时 Critical fail-closed `-32007`；权限仍 `-32003` | `tentacle-transport-mcp/src/lib.rs:904-981` |
| R20 | 工具参数自填 `approved:true`/改 Critical 策略 | 策略只在启动期由 `--critical-policy` 静态加载，请求参数不参与策略/批准判定；无批准 API | 源码 `approval.rs` / `main.rs`；E2E 所有换参/伪造用例 |

## 2. 已知残余风险 / 威胁模型内接受（不是已修复漏洞）

1. **同账户本机自动化可伪造操作者**：`operator.sock` 以 0600 放在 0700 状态目录，但同 OS 账户进程天然可访问；服务端只校验客户端自报 `hello {op:"hello",tty:true,pid}`（`operator_bridge.rs:209-224`），`tentacle-operator` 的 TTY 检查在客户端（`tentacle-operator.rs:60-65`）。同账户恶意自动化/物理入侵不在首版威胁模型，不宣称远程证明或抗同账户篡改。
2. **同账户可篡改/删除状态目录文件**（包括 `freeze.json`）：0700/0600 只隔离其他 OS 用户；损坏状态 fail-closed，但同账户直接删除/改写文件不在威胁模型。生产部署需把状态目录放在受信 OS 账户/权限隔离下。
3. **已运行工具不会被 kill**：freeze 是执行入口闸（`check_frozen` 在入口阻断），不是进程冻结器；已进入执行中的工具可能完成，未做强制终止测试。
4. **嵌入式第三方 Tool 直接调用**：生产内置工具已挂 `guard_direct_execution`；若外部 Rust 调用方绕过 `execute_authorized*` 并直接 `Tool::execute` 一个未调用 guard 的自研 Tool 实现，框架无法强制；主二进制传输路径不受影响。
5. **本地信任边界**：stdio 与 stdio MCP 视为本机父进程启动的本地通道，身份固定本地父进程；当前无网络 MCP 入口，未来网络 MCP 必须另行认证。本轮未提供网络 MCP/CAP 对接。
6. **非 OS 沙箱**：trust-layer/受控 CLI 仍不强制 manifest `permissions`（但受 freeze 与 Critical 批准门覆盖）；不提供进程级隔离。

## 3. 未验证项

- 未测真实跨机组/远程操作者、网络 MCP、CAP/MCP 回调、Anaphase/Tuck 调用方密钥端到端（均不在本卡范围；只读仓未改）。
- 未做操作系统级审计（文件系统/进程跟踪）验证所有写路径；证据为主二进制 E2E、传输层单测与 core 单测。
- 未测硬件终端/真实人工交互，仅用 `/usr/bin/script -q -F /dev/null` 提供的本机 PTY；PTY 夹具要求短状态目录（Unix socket 路径长度限制），长路径环境未验证。
- 未测 Windows/非 Unix 平台；`operator_bridge` 依赖 Unix domain socket。
- 未做故障注入覆盖“状态文件损坏/只读”的 E2E；由审批单测 `fail_closed_on_corrupt_state` 覆盖解析损坏，磁盘满/权限拒绝仅源码路径审查（持久化失败回滚 fail-closed）。
- 未模拟真实恶意同账户攻击进行利用演示；上述第 2 节边界由源码审查确认，不是“已挡住”的结论。
