# 独立安全债务 · CallerVerify / 外部边界硬前置（2026-12-29）

- **状态**：`OPEN_SECURITY_DEBTS`（**SD-03 实施完成待 Accountable 对 C 边界/残余签收；SD-05 首版已 FIXED（Tentacle 侧；未部署/无 Anaphase-Tuck 调用方适配）**；**SD-01 已 FIXED（代码与回归已合入；opt-out 已撤除；未部署验证）**；**SD-02 已 FIXED（仅文档；规划中 crate 仍未建）**；**SD-04 已 FIXED（代码与回归已合入；未部署验证）**）；本表只登记状态与关闭证据，不是设计定案，也不是部署验收。SD-02 的关闭是 README 文档对齐，不是能力实现或安全验收。
- **来源**：Accountable 2026-12-29 指示，将
  [只读跨仓盘点](../reviews/anaphase-crossrepo-inventory-2026-12-29.md) 中的三条显著事实，
  独立记为安全债务，作为未来 **CallerVerify / 外部边界提案**的硬前置。
- **边界**：**不混入当前 Anaphase 清理**（不进入 D1=A、D2=A、K-033、main/解环讨论，也不改
  `anaphase-helix/ci/` 的 pit/waiver）；**本安全债务登记没有改** Tuck、helix-tentacle、FlowModus；
  Anaphase 的 D1/D2 清理是独立提交，不是本债务的一部分。
- **事实底座**（只读，2026-12-29）：Tuck `rs@7bcd861`、helix-tentacle `rs@afc3ebd`、FlowModus `rs@94d5f22`；
  三仓干净、**未跑其测试**。`NO_IMPLEMENTATION_FOUND` 表示在指定搜索范围未找到实现，不证明别处一定没有。
- **SD-02 关闭记录（2026-12-30）**：Tuck README 纯文档校正（`rs@6a9fadd`）后，SD-02 按关闭判据第一项签为 **FIXED（仅文档；规划中 crate 仍未建）**；SD-01、SD-03 未改，仍 **OPEN**。
- **SD-01 关闭记录（2026-12-30）**：Accountable 批准 **C 案 + B 变体迁移顺序**后，Anaphase 适配（`5f5c60d` + 行预算登记 `325246f`，合入 `anaphase-helix rs@325246f`）与 Tuck 默认强制认证（`c521b33` + lead 输出/文档修正 `427e0a1`，合入 `Tuck rs@427e0a1`）已由 lead 验收并合入；按关闭判据签为 **FIXED（代码与回归已合入；未部署验证）**。**后续第 3 单已撤除临时 opt-out**（db-agent `23e440a` + lead 修正 `7cf8942`，合入 `Tuck rs@7cf8942`）：配置字段/环境变量/运行分支/启动标记/新行 `opt_out_sunset` 已删除，历史 opt-out 行仍可查、仍计数。回归读数与证据见 [SD-01 实现验收报告](../reviews/sd01-implementation-acceptance-2026-12-30.md) 与 [第 3 单验收报告](../reviews/sd01-opt-out-removal-acceptance-2026-12-30.md)。未做 live/真实凭据/端到端部署验证；`token::verify` 的 `iss` 缺口另立 SD-04（见下表）。
- **SD-04 登记（2026-12-30）**：由 SD-01 决策报告 §4.4 另立的小债务，`token::verify` 不校验 `Claims.iss`；不属本次 SD-01 实现范围，也不属 CallerVerify 三前置，但同属 Tuck 认证边界。
- **SD-04 关闭记录（2026-12-30）**：db-agent 实现 `EXPECTED_ISSUER = "tuck"` 精确匹配与 `TokenError::WrongIssuer`（`b2389ce`），lead 验收并合入 `Tuck rs@b2389ce`；`token::verify` 的签名、过期、错误优先级与其它 claim 语义未变，缺失 issuer 仍被拒绝；单元测试与 `/v1/audit` HTTP 401 回归通过。关闭证据见 [SD-04 验收报告](../reviews/sd04-jwt-issuer-acceptance-2026-12-30.md)；未做 live/部署验证。
- **SD-03 Step 0 记录（2026-12-30）**：只读取证/选项报告已交付（db-agent `fa05956` + lead 证据空白清理 `2f66f75`，合入 `helix-mind rs@2f66f75`）；lead 独立复跑 `cargo test --workspace` 153 passed / exit 0，并抽查关键事实与报告一致。报告：[sd03-tentacle-permissions-baseline-and-options-2026-12-30.md](../reviews/sd03-tentacle-permissions-baseline-and-options-2026-12-30.md)，复核：[lead-verification](../reviews/sd03-step0-lead-verification-2026-12-30.md)。**SD-03 仍 OPEN；未实现、未选型；A/B/C 与 §6 的 9 问待 Accountable 裁决。**
- **SD-05 登记（2026-12-30）**：SD-03 Step 0 发现相邻 Critical 共识检查不完整——仅 `NoopConsensus` 恒批准、`--consensus` 参数未使用、HTTP `execute_tool` 有检查而 `execute_stream` 无、gRPC/MCP 库无 Critical 检查。是否并入 SD-03 修复由 Accountable 裁决；在关闭前不得把 Critical 共识写成有效拒绝路径。
- **SD-05 关闭记录（2026-12-30）**：db-agent 交付、lead 独立验收并合入 `helix-tentacle` **E0 `a944c55`** 与 **SD-05 `a344269`**；`ADR-0006`、`ADR-0007` Active（lead 验收）。关闭范围：Tentacle 侧首版 Critical 本机带外批准 / AllowedOnce / 持久 freeze、HTTP/gRPC 每调用方 key 认证（空表与无效凭据 fail-closed）、全传输与工具直调统一门；移除 `NoopConsensus`/`--consensus`。验证：全量 245 passed / 0 failed（27 套件）、`--features scraper` 32、`--all-features` 56、SD-05 真机 PTY E2E 8；F1–F5 红→绿。验收记录：[sd05-critical-approval-caller-auth-acceptance-2026-12-30.md](../reviews/sd05-critical-approval-caller-auth-acceptance-2026-12-30.md)。**边界**：首版人证是本地 OS 操作者控制台（同账户自动化/篡改、物理入侵不在威胁模型，非密码学人证）；HTTP/gRPC 仍明文（无 TLS），仅限本机/可信网络；账本仅进程内锁，不允许多实例共用状态目录；审批卡与审批账本保存完整规范化参数（0600，可能含敏感值）；不是 OS 沙箱，trust-layer 不强制 permissions；无 Anaphase/Tuck 调用方 key 适配、无网络 MCP/CAP；未部署验证。SD-05 签为 **FIXED（Tentacle 侧首版；未部署）**；客户端适配与默认切换另列。
- **SD-03 实施进展（2026-12-30，待 Accountable 签收）**：Accountable 已接受选项 C；[Security-1 验收](../reviews/security-1-permission-gate-acceptance-2026-12-30.md)（`helix-tentacle a47217a`）、[CLI-1 验收](../reviews/cli-1-controlled-cli-acceptance-2026-12-30.md)（`c37bbc8`，trust-layer）、[Security-2 验收](../reviews/security-2-capability-enforcement-acceptance-2026-12-30.md)（`6ea0028`）均已合入。`Permission` 的 `network` / `filesystem` / `execute` / `max_memory_mb` / `max_cpu_time_ms` 在受支持路径已有强制或具名拒绝；trust-layer/CLI 是 C **明确接受的例外**。**SD-03 已无 `Permission` 字段的实现缺口，但仍 OPEN**，只待 Accountable 签收以下 C 边界/残余：trust-layer/CLI 不受 permissions 强制；不提供 OS 级沙箱；不防恶意 manifest 自行声明全部权限；CPU/内存上限是进程内语义（非 OS 级隔离）；E0（链路本地/云元数据 IP 字面量无条件拒绝）已在 `a944c55` 完成。`requires_external_signer` / `allowed_signing_domains` 不在 SD-03 的 `Permission` 范围、未审计；如要纳入安全范围需另立债务条目。Accountable 签收后即可签 **FIXED（受支持路径；不宣称 OS 沙箱）**。

## 硬前置总则

在下列任一债务未关闭、且未被 Accountable 明确作为例外接受之前，**任何未来 CallerVerify / 外部边界提案不得把对应能力写成“已具备、已验证、已有门”**，也不得把本文的盘点当作设计或实施授权。

| ID | 范围 | 已核实事实 | 状态 | 关闭/解锁判据（至少） |
|---|---|---|---|---|
| **SD-01** | Tuck · 调用方身份 | 2026-12-29 基线（见[第 0 单报告](../reviews/sd01-tuck-baseline-and-options-2026-12-30.md)）：`/v1/security/gate` 按请求体 `scope` 查 `AccessTable::admit`，**不调用 `authenticate`**，Tuck 的认证只在 gov/audit/stats 使用；当时 `router.rs` 无全局认证层。**2026-12-30 已实现并合入**：gate 默认强制每调用方密钥表认证（[`gate_auth.rs`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/gate_auth.rs#L244)），有效 scope 只从 key 的 `allowed_scopes` 绑定；401/403/503 与 200 策略分层（[`lib.rs`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L295)）；审计新增身份/认证字段；Anaphase 适配见 [`security.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/security.rs) 与 [`security_gate.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/adapters/security_gate.rs)。**第 3 单已撤除临时 opt-out**（`Tuck rs@7cf8942`） | **FIXED（代码与回归已合入；opt-out 已撤除；未部署验证）** | 关闭证据：[SD-01 实现验收报告](../reviews/sd01-implementation-acceptance-2026-12-30.md)、[第 3 单验收报告](../reviews/sd01-opt-out-removal-acceptance-2026-12-30.md)；Accountable 批准 C + B 变体；测试与回归读数见报告；合并 `anaphase-helix rs@325246f`、`Tuck rs@427e0a1` / `rs@7cf8942`。**不宣称** live/部署已验证。`token::verify` 的 `iss` 缺口为 SD-04（仍 OPEN） |
| **SD-02** | Tuck · 安全声明的目录真实性 | 2026-12-29 事实：Tuck README 把 `tuck-policy/`、`tuck-credential/`、`tuck-proxy/` 列入 crate 图，实际 `Tuck/crates/` 只有 `tuck-core`、`tuck-audit`、`tuck-gateway`、`tuck`，且漏列 `tuck-gateway`。**2026-12-30 已按文档关闭判据修正**：[`README.md:75-88`](/Users/jason/Developer/Jasonmilk/Tuck/README.md#L75-L88) 与 [`README.zh-CN.md:86-99`](/Users/jason/Developer/Jasonmilk/Tuck/README.zh-CN.md#L86-L99) 已分列“当前 4 个 crate”和“规划中、尚未建立（3 个）”；Tuck commit `6a9fadd`。规划中 crate 仍未建；`tuck-core/src/injection.rs` 仍只是现有文件，不等于 `tuck-credential/` 已实现 | **FIXED（仅文档；规划中 crate 仍未建）** | README 已更新到当前目录（Tuck `6a9fadd`），关闭文档真实性债；**不关闭或实现任何规划中能力**。任何外部提案仍不得把 `tuck-policy` / `tuck-credential` / `tuck-proxy` 当成已存在或已验证的安全控制。**属于安全相关文档债（已关闭）** |
| **SD-03** | helix-tentacle · 权限执行 | 2026-12-29 基线：`permissions.network` / `filesystem` / `execute` 仅声明；只有 WASM 文件系统有强制点，network/execute 未找到强制点；`default_policy=deny_all` 等仅在文档。**2026-12-30 Step 0 证据（[报告](../reviews/sd03-tentacle-permissions-baseline-and-options-2026-12-30.md)）**：主二进制不依赖 tools/wasm/js/mcp，所有 manifest 走无权限检查的 `ProcessTool`；`network`/`execute`/资源上限无消费者，`PermissionDenied` 从未构造；fixtures 无 `permissions` 却调 python/curl；`targeted_scraper` 无网络白名单。 | **OPEN（实施完成；E0 已完成 `a944c55`；仅待 Accountable 对 C 边界/残余签收）** | C 已接受；`Permission` 的五个字段在受支持路径已有强制/具名拒绝（Security-1 `a47217a`、CLI-1 `c37bbc8`、Security-2 `6ea0028`）。**剩余只剩 owner 对 C 边界/残余签收，无 Permission 字段实现缺口**：见下方“SD-03 实施进展” |
| **SD-04** | Tuck · JWT `iss` 校验（关联小债务，2026-12-30 另立） | 2026-12-29 基线：`token::verify` 校验 HS256 签名与 `exp`，但不比较已有的 `Claims.iss`；gate 不使用 JWT，chat/audit/stats 的 JWT 通道依赖这条验签路径。**2026-12-30 已修复并合入**：`token.rs` 定义 `EXPECTED_ISSUER = "tuck"`，在签名/claims/`exp` 之后精确匹配 issuer，不匹配返回具名 `TokenError::WrongIssuer`（[`token.rs`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/token.rs#L102)）；缺失 `iss` 仍为 `BadJson` | **FIXED（代码与回归已合入；未部署验证）** | 关闭证据：[SD-04 验收报告](../reviews/sd04-jwt-issuer-acceptance-2026-12-30.md)；`Tuck rs@b2389ce`；`verify.sh` exit 0、`--lib` 57、`audit_query` 8。其它 claim/签名/时钟语义未变；未做 live/部署验证；是否并入正式 K 号由 owner 决定 |
| **SD-05** | helix-tentacle · Critical 共识拒绝（相邻发现，2026-12-30 另立） | SD-03 Step 0 发现：只有 `NoopConsensus` 且恒批准；`--consensus` 参数解析后未使用；stdio 检查恒过；HTTP `execute_tool` 有检查而 `execute_stream` 无；gRPC/MCP 库无 Critical 检查。 | **FIXED（Tentacle 侧首版；代码与回归已合入；未部署/无 Anaphase-Tuck 调用方适配；边界见关闭记录）** | 关闭证据见上条与 [SD-05 验收](../reviews/sd05-critical-approval-caller-auth-acceptance-2026-12-30.md)；`a944c55` + `a344269` |

### SD-01 的补充（2026-12-29 基线，不改变当时结论）

- Tuck 的生产二进制**已挂载** `/v1/security/gate`（[`crates/tuck/src/main.rs:285-287`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/src/main.rs#L285-L287)）；
  `gate=none` 时 fail-closed（[`lib.rs:222`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L222)），
  `access_observe_only` 在网关配置中默认 true（[`config.rs:394-396`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-core/src/config.rs#L394-L396)）。
  这些是**准入/观察语义**，不把 `scope` 变成经过认证的身份。
- Tuck 的 JWT HS256 / 静态 key 认证（`identity.rs`）本身是可借鉴基础；SD-01 指的是它**未接入这个 gate**，
  不是“Tuck 没有认证”。

> 2026-12-30 后续状态：上述“未认证的请求体 scope”路径已由默认强制密钥表认证替换；本节保留为 2026-12-29 的原始取证。

## 关系与不做

- 本表是 SD-01..SD-03 三条安全前置的**独立登记**，并附 SD-04/SD-05 关联安全债务；不取代 `register/KNOWN_ISSUES.md` 或 `DEBTS.md`；
  **未自行分配 K 号**（是否并入正式 K 号由 owner 决定）。
- 这三条不是 Anaphase 的 K-033（safety audit 不可用时两路径的终判），也与 D1=A（过期 waiver 可见化）、
  D2=A（两路径统一 fail-closed）无关；**不得把它们的修复算作 D1/D2，也不得用 D1/D2 的完成来宣称它们已解决**。
- 2026-12-29 原始登记轮只登记，未向 Tuck/Tentacle 派工、未改其源码、未设计 CallerVerify、未批准新 crate/新协议；后续实现/关闭以本表顶部记录与验收报告为准。
- 未来 CallerVerify / 外部边界提案必须逐条引用 SD-01..SD-03（触动 JWT 通道时引用 SD-04；触及 Critical 共识时引用 SD-05），并说明关闭证据或 owner 的例外裁决。
