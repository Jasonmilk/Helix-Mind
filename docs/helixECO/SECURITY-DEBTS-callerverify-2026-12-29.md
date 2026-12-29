# 独立安全债务 · CallerVerify / 外部边界硬前置（2026-12-29）

- **状态**：`OPEN_SECURITY_DEBTS`（**SD-01、SD-03 仍 OPEN**；**SD-02 已 FIXED（仅文档；规划中 crate 仍未建）**）；只登记与取证，不是设计定案、不是验收。SD-02 的关闭是 README 文档对齐，不是能力实现或安全验收。
- **来源**：Accountable 2026-12-29 指示，将
  [只读跨仓盘点](../reviews/anaphase-crossrepo-inventory-2026-12-29.md) 中的三条显著事实，
  独立记为安全债务，作为未来 **CallerVerify / 外部边界提案**的硬前置。
- **边界**：**不混入当前 Anaphase 清理**（不进入 D1=A、D2=A、K-033、main/解环讨论，也不改
  `anaphase-helix/ci/` 的 pit/waiver）；**本安全债务登记没有改** Tuck、helix-tentacle、FlowModus；
  Anaphase 的 D1/D2 清理是独立提交，不是本债务的一部分。
- **事实底座**（只读，2026-12-29）：Tuck `rs@7bcd861`、helix-tentacle `rs@afc3ebd`、FlowModus `rs@94d5f22`；
  三仓干净、**未跑其测试**。`NO_IMPLEMENTATION_FOUND` 表示在指定搜索范围未找到实现，不证明别处一定没有。
- **SD-02 关闭记录（2026-12-30）**：Tuck README 纯文档校正（`rs@6a9fadd`）后，SD-02 按关闭判据第一项签为 **FIXED（仅文档；规划中 crate 仍未建）**；SD-01、SD-03 未改，仍 **OPEN**。

## 硬前置总则

在下列任一债务未关闭、且未被 Accountable 明确作为例外接受之前，**任何未来 CallerVerify / 外部边界提案不得把对应能力写成“已具备、已验证、已有门”**，也不得把本文的盘点当作设计或实施授权。

| ID | 范围 | 已核实事实 | 状态 | 关闭/解锁判据（至少） |
|---|---|---|---|---|
| **SD-01** | Tuck · 调用方身份 | [`/v1/security/gate`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L204) 的请求体 `GateCheckIn` 由调用方 JSON 提供 `scope`（[`lib.rs:172-180`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L172-L180)）；handler 按 `check.scope` 查 [`AccessTable::admit`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/access.rs#L133)，**不调用 `authenticate`**；Tuck 的认证 [`identity.rs:23`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/identity.rs#L23) 只在 [`gov.rs:83`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/gov.rs#L83)、[`audit_api.rs:30`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/audit_api.rs#L30)、[`:114`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/audit_api.rs#L114) 使用；[`router.rs:19-46`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/router.rs#L19-L46) 无全局认证层 | **OPEN** | 有 owner 批准的调用方身份方案；证明 `/v1/security/gate` 的请求与经认证身份绑定（未认证/不匹配被拒）；相关测试与回归证据入档。**当前不得把它当作外部 caller 身份门** |
| **SD-02** | Tuck · 安全声明的目录真实性 | 2026-12-29 事实：Tuck README 把 `tuck-policy/`、`tuck-credential/`、`tuck-proxy/` 列入 crate 图，实际 `Tuck/crates/` 只有 `tuck-core`、`tuck-audit`、`tuck-gateway`、`tuck`，且漏列 `tuck-gateway`。**2026-12-30 已按文档关闭判据修正**：[`README.md:75-88`](/Users/jason/Developer/Jasonmilk/Tuck/README.md#L75-L88) 与 [`README.zh-CN.md:86-99`](/Users/jason/Developer/Jasonmilk/Tuck/README.zh-CN.md#L86-L99) 已分列“当前 4 个 crate”和“规划中、尚未建立（3 个）”；Tuck commit `6a9fadd`。规划中 crate 仍未建；`tuck-core/src/injection.rs` 仍只是现有文件，不等于 `tuck-credential/` 已实现 | **FIXED（仅文档；规划中 crate 仍未建）** | README 已更新到当前目录（Tuck `6a9fadd`），关闭文档真实性债；**不关闭或实现任何规划中能力**。任何外部提案仍不得把 `tuck-policy` / `tuck-credential` / `tuck-proxy` 当成已存在或已验证的安全控制。**属于安全相关文档债（已关闭）** |
| **SD-03** | helix-tentacle · 权限执行 | [`manifest.rs:91-104`](/Users/jason/Developer/Jasonmilk/helix-tentacle/crates/tentacle-core/src/manifest.rs#L91-L104) 声明 `permissions.network` / `filesystem` / `execute`；本次只在 [`tentacle-wasm/src/lib.rs:246-247`](/Users/jason/Developer/Jasonmilk/helix-tentacle/crates/tentacle-wasm/src/lib.rs#L246-L247) 找到 **WASM 文件系统**的执行点；`network` / `execute` 未找到强制执行点；`docs/spec/safety.md:70-73` 的 `default_policy=deny_all`、`allowed_network_domains`、`allow_file_write` 等键也只在文档命中 | **OPEN**（`NO_IMPLEMENTATION_FOUND`，范围限定） | 为 `network` / `execute` 权限提供可核的强制执行点、拒绝路径与测试，或由 owner 明确裁定边界不依赖 Tentacle 的权限声明。**在关闭前不得声称 manifest 权限已约束出站/执行** |

### SD-01 的补充（不改变结论）

- Tuck 的生产二进制**已挂载** `/v1/security/gate`（[`crates/tuck/src/main.rs:285-287`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/src/main.rs#L285-L287)）；
  `gate=none` 时 fail-closed（[`lib.rs:222`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L222)），
  `access_observe_only` 在网关配置中默认 true（[`config.rs:394-396`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-core/src/config.rs#L394-L396)）。
  这些是**准入/观察语义**，不把 `scope` 变成经过认证的身份。
- Tuck 的 JWT HS256 / 静态 key 认证（`identity.rs`）本身是可借鉴基础；SD-01 指的是它**未接入这个 gate**，
  不是“Tuck 没有认证”。

## 关系与不做

- 本表是这三条安全前置的**独立登记**，不取代 `register/KNOWN_ISSUES.md` 或 `DEBTS.md`；
  **未自行分配 K 号**（是否并入正式 K 号由 owner 决定）。
- 这三条不是 Anaphase 的 K-033（safety audit 不可用时两路径的终判），也与 D1=A（过期 waiver 可见化）、
  D2=A（两路径统一 fail-closed）无关；**不得把它们的修复算作 D1/D2，也不得用 D1/D2 的完成来宣称它们已解决**。
- 本轮只登记；未向 Tuck/Tentacle 派工、未改其源码、未设计 CallerVerify、未批准新 crate/新协议。
- 未来 CallerVerify / 外部边界提案必须逐条引用 SD-01..SD-03，并说明关闭证据或 owner 的例外裁决。
