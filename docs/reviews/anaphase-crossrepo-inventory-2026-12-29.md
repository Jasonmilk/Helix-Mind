# Anaphase 相邻三仓只读盘点 · Tuck / helix-tentacle / FlowModus（2026-12-29）

> **后续状态（2026-12-30）**：SD-02 已按 Tuck README 纯文档校正关闭为 `FIXED（仅文档；规划中 crate 仍未建）`；**SD-01** 已按 C 案实现并合入（`anaphase-helix rs@325246f`、`Tuck rs@427e0a1`）关闭为 `FIXED（代码与回归已合入；未部署验证）`，见 [SD-01 实现验收报告](sd01-implementation-acceptance-2026-12-30.md)；**SD-03 仍 OPEN**。状态以[独立安全债务登记](../helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md)为准。以下保留 2026-12-29 的只读盘点原文。

- **状态**：`READ_ONLY_INVENTORY`；不是 CallerVerify 设计、不是施工令、不是验收。
- **授权**：Accountable 2026-12-29「同意! 执行!」——三块只读拼图之一（另两块：`cargo test` 基线、变化共现）。
- **范围**：`/Users/jason/Developer/Jasonmilk` 下 `Tuck/`、`helix-tentacle/`（实际目录名，不是 `Tentacle/`）、
  `FlowModus/`；三仓均 `rs` 分支、**干净**、HEAD 见下。只读源码/文档，**未改任何文件、未跑三仓测试、未联网**。
- **读法**：区分「README/规范声称」与「本次在源码找到的实现」。`NO_IMPLEMENTATION_FOUND` 只表示
  **在指定搜索范围没找到**，不证明别处一定没有；没有运行验证的地方明确标出。

## 0. 结论先行

**以本次只读证据看，三仓里没有现成的「跨 Agent 双向身份握手」；可复用的入站凭据认证只有 Tuck 的
JWT／静态 key（按 handler 接入，未接入 `/v1/security/gate`），不足以直接当作 CallerVerify。**
更准确地说：

1. **Tuck** 有真实的凭据认证（静态 key / JWT HS256，fail-closed），值得作为未来基础；
   但 **`/v1/security/gate` 不是外部 caller 身份门**：它按请求体里的 `scope` 查
   scope→capability 准入表，handler 不调用 `authenticate`，路由也没有全局认证层。
2. **helix-tentacle** 是通用工具执行引擎；manifest 里有 `permissions.network/filesystem/execute`，
   但本次只找到 **WASM 文件系统**权限在执行点被强制；docs 里的 `default_policy=deny_all` /
   `allowed_network_domains` 等**只在文档出现**。没有找到 sense/act 分离、调用方身份或双向握手；
   `ConsensusMode` 是工具级确认钩子，不是身份握手。
3. **FlowModus** 是纯路由/度量层，不是网关；Anaphase 现在只 consume 它的 contract；没有找到
   caller auth 或握手面，不承担信任边界。
4. 所以：不能把「Tuck 守出站 / Tentacle 读写分离 / CallerVerify 已有」写成现状。**本轮不设计
   CallerVerify、不改任何仓。**
5. 其中「Tuck gate 无调用方认证」「Tuck README 的目录/能力声明过期」「Tentacle `network`/`execute`
   权限未见强制执行」三条，已在 **§7** 登记为独立安全债务 SD-01..03，是未来 CallerVerify / 外部边界提案的硬前置。

## 1. 三仓基线

| 仓 | 分支 | HEAD | 工作区 | 说明 |
|---|---|---|---|---|
| `Tuck` | `rs` | `7bcd861` | 干净 | 安全门/凭据注入/审计；README 提到的一些 crate 与现目录不符（见 §2.3） |
| `helix-tentacle` | `rs` | `afc3ebd` | 干净 | 实际目录名；通用工具执行引擎 |
| `FlowModus` | `rs` | `94d5f22` | 干净 | 纯路由/度量；不是网关 |

复现 HEAD/状态：

```bash
for r in Tuck helix-tentacle FlowModus; do
  echo "--$r"; git -C "$r" rev-parse --abbrev-ref HEAD; git -C "$r" rev-parse --short HEAD
  git -C "$r" status --short
done
```

## 2. Tuck

### 2.1 身份认证（有真实现，但不是全局门）

- [`identity.rs:23`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/identity.rs#L23)
  `authenticate(headers, auth) -> Result<Caller, ()>`：Bearer 凭据，静态 API key 与 JWT HS256 两路，
  无凭据/不匹配即拒（fail-closed）。
- 调用点只在 **三个** handler：
  [`gov.rs:83`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/gov.rs#L83)（governed chat）、
  [`audit_api.rs:30`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/audit_api.rs#L30)、
  [`audit_api.rs:114`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/audit_api.rs#L114)（audit 查询/统计）。
- [`router.rs:19-46`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/router.rs#L19-L46)
  的 `governance_router` 只登记路由并 `with_state`，**没有 auth layer/middleware**；
  `governed_chat`/audit handler 各自在函数内 authenticate。

### 2.2 `/v1/security/gate`：准入表，不是调用方身份核验

- 路由：[`lib.rs:165`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L165)
  `POST /v1/security/gate`；handler [`lib.rs:204`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L204)；
  装配入口 [`mount_security_gate_with`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L375-L394)。
- 请求体 `GateCheckIn` 在 [`lib.rs:172-180`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L172-L180)：
  `scope`、`tool` 等字段都来自调用方 JSON（`#[serde(default)]`）；`scope` 并未从已认证 `Caller` 强制取出。
- handler 用 [`access.rs:133`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/access.rs#L133)
  `AccessTable::admit(scope, capability)` 做 **scope→capability 准入**；默认动作是 deny
  （[`access.rs:58-76`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/access.rs#L58-L76)）。
- 未装配准入表时返回 `gate=none` 并 fail-closed（[`lib.rs:222`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/lib.rs#L222)）。
- 生产装配已挂上该路由：[`crates/tuck/src/main.rs:285-287`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/src/main.rs#L285-L287)
  在 `access` feature 下调用 `mount_security_gate_with`，否则调用 `mount_security_gate`。
  也就是说旧记录里的“gate 只在 tests 里挂载 / 交付物 404”在当前 `7bcd861` 已不是现状；但“挂载”不等于“有认证”，
  本节的身份结论仍针对 handler 自身。
- `access_rules_path` 为空 ⇒ 没装门（不是空表）；`access_observe_only` 在网关配置中**默认 true**
  （[`config.rs:394-396`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-core/src/config.rs#L394-L396)，
  [`main.rs:266`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/src/main.rs#L266)），即装了表默认只观察、
  不改变放行。
- **判定**：gate 依赖的 `scope` 是调用方给出的声明，不是服务端认证出的身份；handler 没有
  `authenticate`，router 也没有全局认证。因此它是 **请求准入判定**，不能描述为「已验证外部 caller 身份」。
  这不否定 `identity.rs` 的价值：JWT/静态 key 的认证路径可作为未来基础，但**尚未接到这个 gate 上**。

### 2.3 其他事实与文档偏差

- 出站凭据注入文件 [`tuck-core/src/injection.rs`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-core/src/injection.rs)
  存在；`identity_label` 是**凭证标签**，不是调用方身份（见 Tuck 的 spec 文档）。
- **README 过期**：[`README.md:78-79`](/Users/jason/Developer/Jasonmilk/Tuck/README.md#L78-L79)
  列出 `tuck-policy/`、`tuck-credential/`，但当前 `Tuck/crates/` 只有
  `tuck`、`tuck-audit`、`tuck-core`、`tuck-gateway`；这两个目录 **MISSING**。不要拿 README 的 crate map
  当现状。
- README 说 HITL execution gate 等能力，本次未验证其实现现状，尤其 `tuck-policy` 不存在；**不作为已验证事实**。

## 3. helix-tentacle

### 3.1 定位与权限声明

- README：独立、自描述（Manifest）的多传输通用工具执行引擎；Manifest SHA-256 绑定、WASM/JS/command
  沙箱、审计脱敏、`ConsensusMode`。
- 权限结构 [`manifest.rs:91-104`](/Users/jason/Developer/Jasonmilk/helix-tentacle/crates/tentacle-core/src/manifest.rs#L91-L104)：
  `permissions.network: Vec<String>`、`filesystem: Vec<String>`、`execute: bool`，另有内存/CPU 上限字段。
- 实际执行点：本次只找到 **WASM 文件系统**：
  [`tentacle-wasm/src/lib.rs:246-247`](/Users/jason/Developer/Jasonmilk/helix-tentacle/crates/tentacle-wasm/src/lib.rs#L246-L247)
  按 `manifest.permissions.filesystem` 配置 preopen 目录。
- `network` / `execute` 权限：在 `crates/` 里**未找到强制点**（`NO_IMPLEMENTATION_FOUND`，搜索范围见 §5）；
  不能声称它们在运行时被强制。

### 3.2 文档中的安全策略引擎未在代码找到

- [`docs/spec/safety.md:67-74`](/Users/jason/Developer/Jasonmilk/helix-tentacle/docs/spec/safety.md#L67-L74)
  声称 `[security] default_policy = "deny_all"`、`allowed_network_domains = [...]`、
  `allow_file_write = false`、`require_consensus_for = ["critical"]`。
- 全仓搜索这四个键，**只命中该文档的 70-73 行**；`crates/` 没有对应结构/实现命中。
  ⇒ 记为「文档声明，本次未找到实现」，不是已生效策略。
- 同理，safety.md 关于「出网强制 `X-Identity-Label`」「明文凭证永不出现在 Tentacle」的描述属于规范声称，
  本次未做运行/内存验证，也**没有**当成已证事实。

### 3.3 共识模式不是调用方身份握手

- [`consensus.rs:5-15`](/Users/jason/Developer/Jasonmilk/helix-tentacle/crates/tentacle-core/src/consensus.rs#L5-L15)：
  `ConsensusMode { Standalone, Helix, Mcp }`，默认 `Standalone`。
- [`consensus.rs:56-64`](/Users/jason/Developer/Jasonmilk/helix-tentacle/crates/tentacle-core/src/consensus.rs#L56-L64)：
  `ConsensusHook::request_approval(tool_name, params) -> Approval`；[`NoopConsensus`](/Users/jason/Developer/Jasonmilk/helix-tentacle/crates/tentacle-core/src/consensus.rs#L66-L71)
  直接批准。
- 它是**工具层 critical 操作的确认/审批钩子**（safety.md 说 Standalone 终端确认、Helix gRPC CAP、MCP 回调），
  不是 caller 身份认证，也不是两个 Agent/服务间的双向握手。各模式的实际 bridge 本次未验证。

### 3.4 没有找到的分离/身份面

- 在本次搜索范围内没有找到 sense/act 工具分离、调用方身份字段、双向握手；
  单一通用引擎混合所有工具（README 自述「serves all callers equally」）。
- 结论仅限本次只读盘点：**不能据此说 Tentacle 能承担 CallerVerify 或读写分离**。

## 4. FlowModus

- README 自述 **not a gateway, proxy, or admin console**（[`README.md:30`](/Users/jason/Developer/Jasonmilk/FlowModus/README.md#L30)），
  是 weights-and-measures 层；`POST /api/route` 是纯决策，不调用供应商、不写 usage/状态/读 key
  （[`README.md:75`](/Users/jason/Developer/Jasonmilk/FlowModus/README.md#L75)、[`:124`](/Users/jason/Developer/Jasonmilk/FlowModus/README.md#L124)）。
- HTTP 面：[`serve_cmd.rs:107`](/Users/jason/Developer/Jasonmilk/FlowModus/flowmodus-rs/src/serve_cmd.rs#L107)
  `GET /api/contract`、[`serve_cmd.rs:112`](/Users/jason/Developer/Jasonmilk/FlowModus/flowmodus-rs/src/serve_cmd.rs#L112)
  `POST /api/route`；契约/路由分别见 `src/contract.rs`、`src/route.rs`。
- Anaphase 当前接线：[`src/model_routing.rs:380`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/model_routing.rs#L380)、
  [`436`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/model_routing.rs#L436) 读 `flowmodus_contract_endpoint`；
  [`src/main.rs:1011`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/main.rs#L1011) 用该端点取 context window。
- 旧 gRPC 转发面已退役：[`src/main.rs:999-1001`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/main.rs#L999-L1001)
  明确写适配器/配置键/health/proto 一并移除，旧 `flowmodus_endpoint` 只做退役提示。
- 本次在 README 与接口契约中**未发现** caller auth / handshake；没有运行验证。FlowModus 不承担信任边界。

## 5. 证据索引与复现命令

```bash
cd /Users/jason/Developer/Jasonmilk

# Tuck：认证与 gate
rg -n 'authenticate\(' Tuck/crates/tuck-gateway/src
rg -n 'security/gate|fn security_gate|struct GateCheckIn|mount_security_gate' Tuck/crates/tuck-gateway/src/lib.rs
rg -n 'route\(' Tuck/crates/tuck-gateway/src/router.rs

# Tuck：README 与现目录
ls Tuck/crates
rg -n 'tuck-policy|tuck-credential' Tuck/README.md

# Tentacle：权限/策略/共识
rg -n 'pub network|pub filesystem|pub execute' helix-tentacle/crates/tentacle-core/src/manifest.rs
rg -n 'permissions\.filesystem' helix-tentacle/crates
rg -n 'allowed_network_domains|default_policy|allow_file_write|require_consensus_for' helix-tentacle
sed -n '1,90p' helix-tentacle/crates/tentacle-core/src/consensus.rs

# FlowModus 与 Anaphase 接线
rg -n 'api/contract|api/route' FlowModus/flowmodus-rs/src/serve_cmd.rs
rg -n 'flowmodus_contract_endpoint' anaphase-helix/src/model_routing.rs anaphase-helix/src/main.rs
sed -n '994,1015p' anaphase-helix/src/main.rs
```

**局限**：未跑三仓测试；未做 HTTP/运行时验证；只搜索了上述范围。三仓文档有与目录/实现不一致处（Tuck README
crate 表、Tentacle security policy 文档），已在正文标明。**本轮没有任何代码或配置改动。**

## 6. 对 CallerVerify 的边界提醒（不设计）

- 现有可复用事实：Tuck 有 per-handler 的 JWT/静态 key 认证（[`identity.rs`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/identity.rs)）；
  Tuck gate 有 scope→capability 准入表与 fail-closed 语义；Tentacle 有 manifest 与沙箱执行框架；
  FlowModus 有纯路由契约。
- 仍然缺的事实：外部来客如何证明身份、由谁验证、入站/出站信任边界在哪、sense/act 如何分离、
  Tentacle network/execute 权限是否/如何强制、与 Anaphase 的接缝。
- **不要在没有任何架构 ADR 与 Accountable 签字前，把这些写成已实现，更不要开始 CallerVerify 工作。**

## 7. 独立安全债务登记（2026-12-29）

以下三条已从本盘点**独立登记**为安全债务（SD-01..SD-03），**不混入当前 Anaphase 清理**
（不进入 D1=A / D2=A / K-033 / main / 解环），而是未来 **CallerVerify / 外部边界提案的硬前置**：

- **SD-01**：Tuck `/v1/security/gate` 按请求体 `scope` 查准入表，不是经认证的 caller 身份门；
- **SD-02**：Tuck README 的 `tuck-policy/`、`tuck-credential/` 目录不在当前 `crates/`，安全能力声明与现状不符；
- **SD-03**：helix-tentacle 的 `permissions.network` / `execute` 未找到强制执行点（仅找到 WASM 文件系统），
  safety 文档中的策略键只在文档命中。

登记、证据行号、关闭判据与限制：
[独立安全债务 · CallerVerify / 外部边界硬前置](../helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md)。
