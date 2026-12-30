# Security-2 验收：受支持路径的网络 / 文件系统 / 资源能力强制（2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（仅 Security-2 能力子集；**不是 OS 沙箱，trust-layer 不变，SD-03 未全部关闭，SD-05 仍 OPEN，默认仍为 legacy**）
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **交付与合入**：`helix-tentacle rs@6ea0028`（基线 `c37bbc8`；17 files，+3242 / −200；未 push）
- **ADR**：`ADR-0005` 已由 lead 验收并转 **Active**；ADR-0002/0003/0004 原文未改
- **范围核对**：仅 `helix-tentacle`；修改 14 个 tracked 文件，新增 `network.rs`、Security-2 E2E、ADR-0005；五只读仓干净。
- **依据**：[Security-2 目标卡](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-security-2-capability-enforcement-2026-12-30.md)、[安全与 CLI 架构指引](/Users/jason/Developer/Jasonmilk/临时资料存放/helix-security-and-cli-architecture-guide-2026-12-30.md)、ADR-0002/0003/0004。

## 独立验收（轻量硬红线抽验）

1. **全量测试（需诚实记录首次波动）**：lead 首次独立 `cargo test --workspace` 在当前工作树上因**既有 CLI-1 E2E 的耗时阈值**失败（`controlled_cli_e2e.rs:347`：`elapsed < 4s`，实测 4.06s；失败用例是 `sleep 5`/800ms 超时测试，工具确实在 4.06s 返回、未拖到 5s）。该测试立即单独重跑通过，随后全量复跑 **exit 0，25 套件，222 passed / 0 failed**；db-agent 的基线首次运行也记录了同一失败。结论：**不是 Security-2 权限回归，也不是假绿**，属于既有测试对机器负载敏感的测试债；未删弱或跳过断言。
2. **Scraper 特性测试**：lead 复跑 `cargo test -p tentacle-tools --features scraper` → **exit 0，32 passed**；Security-2 主二进制 E2E 3 项、Security-1 E2E 4 项在全量复跑中均通过。
3. **网络强制**：`NetworkPolicy` 是 `permissions.network` 语法/匹配单一来源（`crates/tentacle-core/src/network.rs:40`、`:97`、`:157`）；`PermissionGate::authorize_native_http` 要求非空合法 allowlist，空/非法/额外能力声明均在出网前拒绝（`permission.rs:149`）。受控客户端 `.no_proxy()`、自定义 DNS resolver（解析前复核 host、解析后过滤并只返回允许地址）、逐跳同源重定向上限 5 跳（`tentacle-http/src/lib.rs:64`、`:119`）；`targeted_scraper` 每次执行重建策略客户端，先校验全部初始 URL，再经 `get_checked` 出网（`targeted_scraper.rs:68`、`:243`）。抽查测试确认被拒目标/listener 无连接，跨源 redirect 不触达第二目标。
4. **WASM 文件系统**：`prepare_preopen` 强制绝对路径、无 `..`、canonicalize、拒绝不存在/非目录/symlink 根（`tentacle-wasm/src/lib.rs:179`）；真实 WAT `path_open` 正反例覆盖 `..`、绝对路径、指向外部/悬空的 symlink，只读/未泄露外部内容。非 WASM `filesystem` 仍拒绝。
5. **资源上限与 unary/stream 一致**：WASM 用 `StoreLimits` 的 `memory_size` + `memories(1)` + limiter、byte 标志映射具名内存超限，epoch deadline 映射 CPU/超时（`tentacle-wasm/src/lib.rs:416` 起、`:465`）；JS 每任务 `set_memory_limit` + 10ms 定时取消 + QuickJS interrupt（`tentacle-js/src/lib.rs:212`、`:509`）。失败后同一 sandbox/worker 可复用；stdio/HTTP 及 HTTP unary/stream 错误具名一致，HTTP stream 非权限错误为 500 JSON 保留正文（`tentacle-transport-http/src/lib.rs:233` 附近）。trust-layer 对资源声明仍不强制。
6. **故障注入证据**：F1–F7（9 次注入）日志齐全，注入红→恢复→绿。发现 `network.rs` 当前哈希（`ea2def0…`）不等于摘要记录的 F3 前哈希（`f9af6c…`）；时间线显示 F3 后执行了 rustfmt，摘要未刷新。**lead 在当前最终源码上独立重放同一 F3 注入**：仅将地址过滤改为全允许 → 对应 DNS/私网过滤测试 **exit 101**；恢复后 SHA 与当前文件一致；再次测试 **exit 0**。该证据缺口已由独立复验关闭（其余注入文件哈希与摘要一致）。

## 非阻断边界与备注

- **不是 OS 沙箱**：仍为进程内 WASM/JS 强制与 NativeHttp 客户端策略。`max_cpu_time_ms` 是运行时 deadline/epoch 封顶执行时长，**不是 OS 级 CPU 记账**；JS 为协变中断；已披露。
- **WASM `max_memory_mb` 的边界**：当前实现限制的是 wasmtime Store 的线性内存（`memory_size`、`memories(1)`）；`StoreLimits` 默认不单独限制 `table_elements`，也未做 OS RSS 上限。因此应表述为“WASM 线性内存上限”，不能理解为整个宿主进程的硬内存上限。此点为本验收补充记录。
- **网络 allowlist 粒度**：host/IP 级，不含端口或路径；同源 redirect 是刻意收紧。普通 hostname 仅公网地址、私有/loopback 仅显式 IP 字面量或 `localhost` 主机条目；系统 DNS 仍是信任起点（无 DoH/DNSSEC）。仅本地回环/合成数据验证，未做真实公网 DNS/站点端到端，gRPC/MCP 资源错误未单列 E2E；仅 macOS 验证。
- **API 注意**：`IdentityHttpClient::new()`/`with_identity_labels()` 以及策略客户端的公开 `.get()` 等未经 `get_checked` 的 builder 仍可用于库调用（当前唯一受支持 NativeHttp 路径 `targeted_scraper` 不使用它们）；未来新增出网代码必须走受控客户端，最好后续收紧公开 API。非当前可达路径，不构成本单阻断。
- **代码小观察**：`ExecutionSurface::NativeHttp.layer_label()` 当前返回 `named-reject`（无生产调用，不影响策略；`PermissionReceipt.boundary` 正确标注 native-http）。留待清理。
- 风格项：新增文件 rustfmt clean、`git diff --check` 通过；既有修改文件有基线格式漂移，未全仓格式化。

## 结论与下一步

Security-2 验收通过并合入 `helix-tentacle rs@6ea0028`，ADR-0005 为 Active。`targeted_scraper` 只有在非空合法 network allowlist 时才可出网；WASM preopen 与 WASM/JS 声明资源上限有真实强制点；未闭环字段继续具名拒绝，trust-layer 边界保持。

SD-03 仍未全部关闭（不含 OS 级隔离），SD-05（Critical 共识/调用方认证）仍 OPEN。下一步按安全路线为 **SD-05 与默认切换前的集成封口**；其中 SD-05 的审批通道/调用方认证信任根需要 Accountable/lead 先明确，再发短目标卡。默认仍为 legacy，旧内核未归档。

- 证据与独立复跑归档：[Security-2 报告、红队自查、故障注入与原始日志](assets/security-2-2026-12-30/)（含 lead 首次全量失败日志、全量重跑、scraper 特性测试、F3 独立重放日志；未含真实凭据/配置）。
