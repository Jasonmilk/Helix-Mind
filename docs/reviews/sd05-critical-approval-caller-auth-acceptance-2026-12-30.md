# SD-05 验收：Critical 人类带外批准、调用方认证与停止态（2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（**SD-05 Tentacle 侧首版**；未做 Anaphase/Tuck 调用方适配与默认切换；SD-03 仍待 Accountable 对 C 边界/残余签收）
- **后续（2026-12-30）**：Accountable 已按选项 C 签收 SD-03，见 [SD-03 签收记录](sd03-closure-2026-12-30.md)；本记录中关于 SD-03 待签收的表述保留为当时状态。
- **后续（2026-12-30，客户端适配）**：Anaphase 的 Tentacle caller-key 客户端适配已验收合入 `anaphase-helix 48e3e0b`，见 [default-switch-1 验收](default-switch-1-caller-key-adapter-acceptance-2026-12-30.md)；Tuck 无 Tentacle 网络客户端，无需改动；仍默认 legacy、未部署。
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **合入**：`helix-tentacle` **E0 `a944c55`**（2 files，+149 / −10）+ **SD-05 `a344269`**（32 files，+6502 / −310），基线 `6ea0028`；未 push。五只读仓干净。
- **ADR**：`ADR-0006`、`ADR-0007` 为 **Active**，lead 已补“lead 验收通过”并接受其内容。
- **范围核对**：仅 `helix-tentacle`；E0 与 SD-05 分两个 commit；新增 7 个 Rust 文件、SD-05 E2E 与两个 ADR；无越界仓。DB-agent 交付时把两 ADR 预先标为 Active（流程上应先 Draft 再由 lead 转 Active）；内容本轮验收通过，保留 Active，作为流程偏差记录，不构成安全阻断。

## 独立验收

1. **测试（lead 独立复跑）**：`cargo test --workspace` → **exit 0，27 套件，245 passed / 0 failed / 0 ignored**；`tentacle-tools --features scraper` → **32 passed**；`--all-features` → **56 passed**。E0-only 在基线 + E0 文件上复跑 `tentacle-core network::tests` → **6 passed**。
2. **E2E**：独立全量中包含 SD-05 `sd05_critical_approval_e2e.rs` **8 passed**（真实主二进制、真实本机 PTY、stdio/HTTP/gRPC、重启/过期/freeze/认证矩阵）；既有 SD-05 前的 E2E 与跨传输测试全部迁移到调用方认证并通过；核查 diff 未删/未改弱安全断言。
3. **审批是唯一闸门**：统一顺序在 `permission.rs:454` 起为 `freeze → 权限门 → Critical 批准 → 执行`，覆盖 stdio/HTTP（含 stream）/gRPC（含 stream）/MCP 与工具内直调兜底（`security.rs:144`/`:184`，所有会执行的 production Tool 实现均有 guard；具名拒绝占位工具本身无副作用）。生产 `NoopConsensus` 已移除，`--consensus` 任一值启动期 `exit(1)`；没有网络批准 API，HTTP `POST /v1/freeze` 为 404。
4. **AllowedOnce**：核心在 `approval.rs:640` 创建/去重待批、`:757` 锁内验证并先持久化 `Consumed` 再放行。绑定工具 + 已认证 caller（channel/principal/key_id）+ 规范化参数指纹 + 请求 ID + 期限；换参、换 caller、伪造/过期/重放、重启旧句柄均拒绝；并发抢用恰一次；TTL、待批队列与单 caller 上限生效；句柄高熵且账本仅存 SHA-256；状态损坏/持久化失败 fail-closed。
5. **操作者根与停止态**：唯一批准/冻结入口为状态目录内 0600 Unix socket + 仅真实 TTY 的 `tentacle-operator`（非 TTY `exit(2)`）；审批卡由真实工具/调用方/规范化参数确定性生成，无模型摘要、无调用方批准字段。`freeze` 为持久停止态，撤销 Pending/Approved、阻断所有新执行（含 trust-layer/CLI），只能由操作者终端解除；不强杀运行中工具。
6. **调用方认证**：HTTP/gRPC 网络入口统一认证中间件/metadata；空密钥表、缺失/错误/撤销/过期密钥、scope 不足在处理器/副作用前拒绝；只存 secret 的 SHA-256、常数时间比对、principal/scope 服务端绑定、可选 `not_after`；与操作者批准根分离。密钥 secret 未进日志/响应（抽查与红队证据）。
7. **E0 / 阻断复核**：显式 IP 字面量的链路本地/云元数据地址被编译/URL/DNS 三层无条件拒绝，loopback/RFC1918/其它 ULA 仍可按显式 IP 规则使用。核对故障注入 F1–F5（Critical 门、单次消费、freeze、HTTP 认证、重启失效）红→绿日志；lead 未重复注入，以上独立全量测试与代码抽查为补证。

## 非阻断边界与备注

- **人类验证强度**：首版“人证”是本地 OS 操作者控制台；`tty`/`pid` 为客户端自报。同账户本机自动化可伪造 hello 或篡改状态目录；物理入侵不在威胁模型内。它是“带外操作者通道”，不是密码学人体证明；CIBA/TOTP/Passkey/远程审批未实现。
- **传输加密**：HTTP/gRPC 仍为明文监听；调用方 bearer key 提供认证但不提供链路机密性。只应在本机回环/可信网络使用；对不可信网络暴露前需外层 TLS/mTLS，当前未实现、未做跨机验证。
- **单实例假设**：审批账本只用进程内互斥锁，没有跨进程文件锁；`operator.sock` 启动时会替换同名旧 socket。不要用同一 `--security-state-dir` 同时运行多个 tentacle；此场景未支持/未测试。
- **状态目录与数据**：目录尝试 0700、socket/文件创建为 0600，但启动时 chmod 失败被忽略；部署应确认实际权限。审批卡和 `approvals.json` 保存完整规范化参数（可能含敏感值，未加密，仅本机 0600）；上游凭据应继续走 identity label，不应放进工具参数。
- **信任模型**：不是 OS 沙箱；trust-layer/受控 CLI 仍不强制 `permissions`（但受 freeze 与 Critical 审批覆盖）；stdio/MCP stdio 为本机父进程信任；当前无网络 MCP/CAP。未覆盖 Windows/非 Unix、磁盘满/只读 E2E、真实远程操作者。
- **后续集成**：现有 Anaphase/Tuck 网络客户端未携带每调用方 key；SD-05 合入后未适配的未认证 HTTP/gRPC 调用会 fail-closed。客户端适配与 MCP 网络入口必须在默认切换封口前完成。
- 既有的 `controlled_cli_e2e.rs:347` 耗时断言仍时间敏感，本轮全量首次即通过；属测试债，不属本单安全失败。

## 结论与下一步

SD-05 Tentacle 首版的统一 Critical 人工批准、AllowedOnce、持久 freeze、HTTP/gRPC 每调用方认证与错误映射均验收通过；E0 独立合入。**SD-05 已在安全总账签为 FIXED（Tentacle 侧首版，未部署/未做客户端适配）**。

**SD-03 仍保持 OPEN，待 Accountable 明确签收 C 边界/残余**（trust-layer、无 OS 沙箱、恶意 manifest 自声明不防、runtime 限制语义）。E0 已完成，`Permission` 字段无剩余实现；签收后才可签 FIXED，不宣称 OS 沙箱。

下一步按路线为 **默认切换封口**：先补 Anaphase/Tuck 的调用方 key 适配与真实 E2E，再处理 `up`/工具目录、真实审计/模型、非空 Mind 记忆、governance/SIGTERM；`ADR-0057` Active 与 Cellrix `period_id` 已在先前完成，不在待办。默认 runtime 仍为 legacy，旧内核未归档。

- 验收证据归档：[SD-05 报告、红队、故障注入与 lead 独立复跑](assets/sd-05-2026-12-30/)（含真实 PTY E2E 日志、245 测试记录、E0-only 6 测试及两个特性测试日志；未含真实凭据）。
