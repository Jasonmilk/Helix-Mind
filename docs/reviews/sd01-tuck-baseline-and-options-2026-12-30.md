# SD-01 · Tuck 调用方身份：基线收据与方案选项（第 0 单）

- **日期**：2026-12-30
- **执行 owner**：db-agent
- **状态**：`FACT_AND_OPTIONS_PACKAGE` —— 只取证、建基线、列选项；**未改 Tuck 代码、未实现身份门、未改 SD-01 状态（仍 OPEN）**
- **范围**：只读 Tuck 源码/文档并运行 Tuck 自带自证命令；写入仅限本报告与 `docs/reviews/assets/sd01-tuck-baseline-2026-12-30/`，提交仅在 `helix-mind` 的 `rs` 分支（未 push）

---

## 验收摘要（一屏）

| 项 | 值 |
|---|---|
| 基线 HEAD（开工核对） | `Tuck` `rs@6a9fadd30f30b32d1cca9e862fc96855731883fd`（干净）；`helix-mind` `rs@76d4548`（干净） |
| 结束 HEAD | `Tuck` `6a9fadd`（不变，工作树干净）；`helix-mind` 基线 `76d4548` → 交付 commit `25d7b88`（本报告 + 证据目录 8 个文件）；其后仅有一个只回填本行 hash 的元数据提交（`git log -1` 可见） |
| 改动文件 | `helix-mind/docs/reviews/sd01-tuck-baseline-and-options-2026-12-30.md`；`helix-mind/docs/reviews/assets/sd01-tuck-baseline-2026-12-30/`（7 个文件：README、前/后快照、verify 原始输出、cargo test 原始日志、clippy 原始日志、expected-red 输出） |
| D1 基线收据 | **done** —— `bash tools/verify.sh`，cwd `Tuck`，**exit 0**，耗时 **21 s**（00:52:15→00:52:36 CST），输出 `TUCK-VERIFY: 全绿`；证据 `assets/sd01-tuck-baseline-2026-12-30/verify-run.txt`、`cargo-test-workspace-all-features.txt`、`clippy-all-features.txt` |
| D2 SD-01 证据表 | **done** —— 见 §2；关键事实全部带 `file:line` 或本次原始输出 |
| D3 选项单 | **done** —— 三案（A 双通道 / B 仅 JWT / C 调用方密钥表）+ 对比表 + **提案（标为提案，非选型）**，见 §3 |
| D4 报告与提交 | **done** —— 本文件 + 证据目录，已提交 `helix-mind rs`，未 push |
| 失败 / 失败项 | 无失败命令。**未验证**项见文末 §5（live 部署、Anaphase 端到端、默认 feature 测试、release/bench、凭据轮换） |
| Tuck 改动 | 跟踪工作树 **0 改动**、无提交。唯一写入：`verify.sh` 按其设计向 **gitignored** 的 `ledger/hits-2026.jsonl` 追加 1 行（37→38 行，内容见 `tuck-post-snapshot.txt`） |

**关键结论**

1. `/v1/security/gate` 是**请求准入判定**，不是**经认证的调用方身份门**：handler 只取 `State` + `Json<GateCheckIn>`，不取 `HeaderMap`，不调用 `authenticate`；`scope` 来自调用方 JSON 请求体（`Tuck/crates/tuck-gateway/src/lib.rs:171-180, 204, 210`）。
2. 这不是"没找到认证"：Tuck 有真实的 Bearer 认证（静态 key + JWT HS256，fail-closed，`identity.rs:23-54`），但只在三个 handler 使用：`gov.rs:83`、`audit_api.rs:30`、`audit_api.rs:114`；`router.rs:19-46` 无全局认证层。
3. **本次运行的原始测试输出就是反证**：`installed_gate_names_its_verdict_even_in_observe_mode` 在**无 `Authorization` 头**的情况下发送 `{"scope":"anaphase","tool":"allow_me"}` 并断言 `decision == "pass"`（`tests/security_gate_test.rs:131-145`），本次 verify 中它 ok（`cargo-test-workspace-all-features.txt`）。
4. 除 SD-01 已登记事实外，本次新确认三件影响选型的事实：
   - 服务态 gate 路由由 `mount_security_gate_with` 用**独立** `GatewayConfig{upstream, access, chain}` 装配（`lib.rs:375-397`），**拿不到 `AuthConfig`**（`api_key`/`jwt_secret` 只进了 `governance_router`，`main.rs:200-203, 254`）。
   - gate 的消费端 Anaphase 把 **2xx + `observe_only=true` 一律当 `Observed` 放行**，把**非 2xx 当 `HitlRequired` 拦截**（`anaphase-helix/src/adapters/security_gate.rs:91-101`）⇒ 未认证绝不能返回 `observe_only=true`。且 Anaphase 当前发 gate 请求**不带任何凭据头**（`security_gate.rs:129-139`）。
   - `identity` 模块编译受 `policy + redact` 双特性门控（`lib.rs:57-59`），而 gate 路由无条件编译（`lib.rs:157-167, 204`）；`access` 特性被设计为独立于内容检查（`tuck-gateway/Cargo.toml:16-17`）。

**需 Accountable 决策（不代签）**

1. 选哪一案：A（Bearer 双通道：JWT 带 scope + 静态 key 配映射 scope）／B（仅 JWT HS256，`scope` claim 即绑定）／C（每调用方密钥+scope 表）。§3.4 的"提案 B"只是提案。
2. 未认证与 scope 不匹配分别返回什么：`401`（Anaphase 会映射为 `HitlRequired`）还是 `200 + decision=reject + observe_only=false`（Anaphase 映射为 `Reject`）——两者都 fail-closed，但消费端语义与审计形态不同。
3. 是否接受"共享 HS256 密钥 = 信任根"（能签发任意 scope 的人即最高权限），以及 token 签发/轮换由谁负责。
4. 迁移是否接受两段式：Tuck 先发布带开关的认证能力 → Anaphase 适配器补凭据头与 scope 对齐（跨仓，另一单）→ 再打开强制开关。

---

## 0. 边界与基线核对

- 开工前核对：`Tuck` = `rs@6a9fadd`、`helix-mind` = `rs@76d4548`，两仓 `git status --porcelain` 为空，与交接单一致（原始记录见 `assets/sd01-tuck-baseline-2026-12-30/tuck-pre-snapshot.txt`）。
- 未改：Tuck 产品代码/测试/配置、README、SD 登记表、状态字段、其它仓；未实现或预实现身份门；未碰 live 服务、端口、数据库、用户会话、凭据/密钥；未 push。
- 未读：交接单所在目录的其它文件。
- 只读参考：`anaphase-helix/src/security.rs`、`src/adapters/security_gate.rs`、`src/pipeline/mod.rs`（仅用于 D3 兼容/迁移判断，未改、未跑其测试）。
- 运行环境：本机非登录 shell 的 `PATH` 无 cargo；运行前把 `/opt/homebrew/Cellar/rustup/1.29.4/bin` 前置（`rustc 1.98.1` / `cargo 1.98.1`，与 Tuck 账本 2026-12-17 行记录一致）。未安装任何东西。

---

## 1. D1 · Tuck 基线收据

### 1.1 原样命令、退出码、耗时

| 项 | 值 |
|---|---|
| 命令 | `bash tools/verify.sh` |
| 工作目录 | `/Users/jason/Developer/Jasonmilk/Tuck` |
| 环境 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH`；rustc 1.98.1、cargo 1.98.1、Python 3.14.7；macOS 15.8.3 / Apple M1 Max |
| 开始 | 2026-12-30 00:52:15 CST（`1798563135`） |
| 结束 | 2026-12-30 00:52:36 CST（`1798563156`） |
| **退出码** | **0** |
| **耗时** | **21 秒** |
| 结论行 | `TUCK-VERIFY: 全绿（已写入 ledger/hits-2026.jsonl）` |
| 原始日志 | `assets/sd01-tuck-baseline-2026-12-30/verify-run.txt`（含 stdout+stderr、前后 HEAD/status/exit_code/duration） |

`verify-run.txt` 正文（原样）：

```
  workspace tests (--all-features)   OK  (16 个测试组绿；0 条 KNOWN-LIVE 已具名)
      expected-red list is empty: every criterion has been fixed and de-listed
      KNOWN-LIVE: 0  (since 2026-10-30, stale after 2026-11-14)
  clippy (--all-features)            OK  （存量警告 4 条 —— 见 KNOWN_ISSUES 的债务行，不判红）
  每个 crate 各自 --all-features 可编译（K24） OK  （4 个 crate）
  gateway feature 真的把 tuck-gateway 拉进编译 OK  （tuck --features gateway）

TUCK-VERIFY: 全绿（已写入 ledger/hits-2026.jsonl）
```

### 1.2 基线状态（开始 → 结束）

| 项 | 开始 | 结束 |
|---|---|---|
| `git rev-parse HEAD` | `6a9fadd30f30b32d1cca9e862fc96855731883fd` | 同左（不变） |
| 分支 | `rs` | `rs` |
| `git status --porcelain` | 空 | 空 |
| `ledger/hits-2026.jsonl`（gitignored） | 37 行，sha256 `c60dc021…eee2c2` | 38 行，sha256 `d7a125d8…b312852`；追加的是本次 pass 行 |

追加行（原样，`tuck-post-snapshot.txt`）：

```json
{"ts":"2026-12-29T16:52:36Z","gate_id":"verify","task":"verify.sh","verdict":"pass","override":false,"source":"cli","event_id":"verify-1798563156-61079","kind":"scan","counts":{"test_groups_ok":16,"clippy_warnings":4},"env":{"rustc":"1.98.1 (48a229cea 2026-09-01)","cargo":"1.98.1","features":"all"},"note":"all green"}
```

> 说明：向该账本追加一行是 `tools/verify.sh:77-84` 的**内建行为**，文件被 `.gitignore` 的 `*.jsonl` 忽略，Git 工作树前后均为空。按"只读证据、不删不改 Tuck 文件"原则，未回滚该追加行。

### 1.3 该命令实际覆盖了什么（读完 `tools/verify.sh` 后逐项核对）

| 步 | 实际命令（源码位置） | 本次读数 | 覆盖边界 |
|---|---|---|---|
| 1 工作区测试 | `python3 tools/expected-red.py` → `cargo test --workspace --all-features --no-fail-fast`（`tools/expected-red.py:272-275`） | **16 个测试组全 ok；458 passed / 0 failed / 8 ignored**（16 组 = 13 个测试二进制 + 3 组 doc-test） | **不是 fail-fast**（`--no-fail-fast`）；但**只跑 `--all-features`**，不跑默认 feature/无 feature 组合。预期红名单为空（`tools/expected-red.list` 只有注释），故分类器判"无名单外失败"。8 个 ignored 全是 `tuck-core` 的 doc-test（`audit_store`、`catastrophic`、`file_store`、`hitl`、`hot_reload`、`injection`、`outbound`、`proxy`），本就 `ignored`，不是本次跳过 |
| 2 clippy | `cargo clippy --workspace --all-features`，只对 `^error` 判红（`verify.sh:30-37`） | 0 error；**4 条存量 warning**（`tuck-core` 1、`tuck-gateway` 2、`tuck` 1），不判红 | 警告不算通过也不算失败；`-D warnings` 不是门槛 |
| 3 单 crate 编译（K24） | 对 `cargo metadata` 列出的每个包跑 `cargo build -p <pkg> --all-features`（`verify.sh:44-58`） | 4 个 crate 全 OK（`tuck-core`、`tuck-audit`、`tuck-gateway`、`tuck`） | **只 build、不 test**；构建成功日志被覆盖为 `/tmp/tuck_crate_$$.log`，失败才会具名 |
| 4 gateway 特性 | `cargo build -p tuck --features gateway`（`verify.sh:65-72`） | OK | 只证明 `gateway` 特性拉入 `tuck-gateway` 并能编译；**不含 `access` 特性**，不跑测试 |
| 5 写账 | 追加 `ledger/hits-2026.jsonl`（`verify.sh:77-84`） | 追加 1 行 pass | 写账失败不影响裁决（本步成功） |

本次 16 组逐组读数（来自 `cargo-test-workspace-all-features.txt`）：

| 测试目标 | 结果 |
|---|---|
| `tuck` bin `src/main.rs` 单测 | 10 passed |
| `tuck_audit` lib 单测 | 11 passed |
| `tuck-audit` `tests/m6a_chain_model.rs` | 2 passed |
| `tuck_core` lib 单测 | 317 passed |
| `tuck-core` `tests/financial_hitl_acceptance.rs` | 3 passed |
| `tuck-core` `tests/financial_hitl_forensic.rs` | 11 passed |
| `tuck_gateway` lib 单测 | 54 passed |
| `tuck-gateway` `tests/access_gate_test.rs` | 8 passed |
| `tuck-gateway` `tests/access_test.rs` | 22 passed |
| `tuck-gateway` `tests/audit_query.rs` | 5 passed |
| `tuck-gateway` `tests/governance_test.rs` | 7 passed |
| `tuck-gateway` `tests/proxy.rs` | 4 passed |
| `tuck-gateway` `tests/security_gate_test.rs` | 4 passed |
| Doc-tests `tuck_audit` / `tuck_gateway` | 各 0 |
| Doc-tests `tuck_core` | 0 passed / **8 ignored** |

### 1.4 不能用这次运行下的结论

- **不是干净重建**：`target/` 已有 12 月 4 日产物，`Finished test profile ... in 0.67s`，全程 21 s；本次只证明"在现有缓存上全绿"，没验证 clean build。
- 未跑 `cargo bench`、未跑 release profile、未跑 `cargo test` 不带 `--all-features`、未跑单 crate 的 `cargo test -p`。
- 未启动任何 Tuck 进程、未访问端口、未验证 live 部署/Anaphase 端到端/HTTP 行为；D2 的行为证据来自**测试请求**（`tower::ServiceExt` / 内存路由）与源码，不是线上探针。

---

## 2. D2 · SD-01 现状证据表

> 读法：每条事实标 **性质** —— `[准入]` = scope→capability 准入判定；`[身份]` = 已认证调用方身份；`[装配]` = 路由/特性/配置装配；`[测试]` = 测试证据；`[缺口]` = 未找到/不存在。行号均对 `Tuck@6a9fadd`。

### 2.1 结论

**现状 = 无身份层的 scope 准入门**：调用方在请求体里自报 `scope` 与 `tool`，handler 直接拿这两个字段去查 `AccessTable::admit(scope, capability)`；请求头、Bearer 凭据、`AuthConfig`、`authenticate` 均不参与。Tuck 的静态 key / JWT 认证是真实且 fail-closed 的，但只接在 `/v1/chat/completions`、`/v1/audit`、`/v1/stats` 三个 handler 上，没有接到 `/v1/security/gate`，路由层也没有统一认证。

### 2.2 事实表

#### A. 挂载 / 路由 / 装配 `[装配]`

| # | 事实 | 证据（`Tuck/` 前缀省略） |
|---|---|---|
| A1 | 库内独立路由 `Gateway::router()` 挂了两条 POST：`/v1/chat/completions` 与 `/v1/security/gate`，只有 `with_state(Arc<Gateway>)`，无任何 layer/middleware | `crates/tuck-gateway/src/lib.rs:157-167`（gate 在 `:165`） |
| A2 | 生产二进制 `serve_gateway` 先建 `governance_router(..., auth)`（chat/audit/stats），再把 gate 路由 merge 到同一 router；需 `gateway` 特性才编译这段（`Cargo.toml` 的 `default = []`） | `crates/tuck/src/main.rs:124-126, 189-190, 254, 284-287`；`crates/tuck/Cargo.toml:13-26` |
| A3 | `gateway` 特性 = `tuck-gateway/{policy,redact,audit}`，**不含** `access`；`access` 是单独特性（`"tuck-gateway/access"`）。所以"生产装了准入表"需要 `gateway && access` 同时开，"生产挂了 gate 路由"只需 `gateway` | `crates/tuck/Cargo.toml:15-24`；`crates/tuck-gateway/Cargo.toml:10-20` |
| A4 | `serve_gateway` 里 `access_rules_path` 为空 ⇒ `access_table=None`（没装门）；非空则读 JSON 数组 `AccessRule` 编译，`observe_only` 取 `gw.access_observe_only` | `crates/tuck/src/main.rs:259-270` |
| A5 | 服务态 gate 路由由 `mount_security_gate_with(router, upstream, access, chain)` 组装，其 state 是**新建的** `Gateway::new(GatewayConfig{upstream, access, chain})` —— 这个 `GatewayConfig` **只有 upstream / access / chain 三个字段，没有 auth** | `crates/tuck-gateway/src/lib.rs:113-124, 375-397`（装配在 `:384-396`） |
| A6 | `AuthConfig{api_key, jwt_secret}` 在生产只来自 `TuckConfig.gateway.api_key / jwt_secret`，只传进 `governance_router`（即 Pipeline），**不传给 gate** | `crates/tuck/src/main.rs:200-203, 254`；`crates/tuck-gateway/src/state.rs:36-45` |
| A7 | 配置默认值：`access_rules_path` 默认空（没装门）；`access_observe_only` 默认 **true**（只观察不拦）；`api_key`/`jwt_secret` 默认空（⇒ `AuthConfig` 两个通道都为 `None`） | `crates/tuck-core/src/config.rs:373-377, 391-396, 491-493` |
| A8 | `mount_security_gate` / `mount_security_gate_with` 的调用方全仓只有 `crates/tuck/src/main.rs:285, 287` | `grep -rn mount_security_gate crates` 输出 |

#### B. `/v1/security/gate` handler 与请求体 `[准入]`

| # | 事实 | 证据 |
|---|---|---|
| B1 | 请求体 `GateCheckIn` 六个字段全部 `#[serde(default)]`、全部来自调用方 JSON：`scope`（:174）、`job_id`、`index`、`tool`、`args_json`、`identity_labels`（:179，类型是 `BTreeMap<String,String>`） | `crates/tuck-gateway/src/lib.rs:171-180` |
| B2 | handler 签名 `async fn security_gate(State(gw): State<Arc<Gateway>>, Json(check): Json<GateCheckIn>) -> Response`：**没有 `HeaderMap` 参数**，因此结构上读不到 `Authorization`；函数体内无 `authenticate` 调用 | `crates/tuck-gateway/src/lib.rs:204`；`grep -n HeaderMap lib.rs` 只在 `:27`（引入）、`:308`（chat handler）、`:327`（转发） |
| B3 | 判定调用是 `tuck.admit(&check.scope, &check.tool)`：scope 取请求体；第二个参数（capability）取请求体里的 `tool` 字符串**原样** —— 不是 `capability.rs` 的 `llm:egress` / `llm:invoke:<supplier>` / `llm:model:<m>` 词汇 | `crates/tuck-gateway/src/lib.rs:210`；`crates/tuck-gateway/src/capability.rs:28-59` |
| B4 | 没装表（含未编 `access` 特性）⇒ `decision="reject"`、`observe_only=false`、`reason` 具名 `gate=none`（ADR-0008 的 fail-closed；不把缺席当通过） | `crates/tuck-gateway/src/lib.rs:222, 242-256`；`docs/decisions/ADR-0008-no-gate-table-fails-closed.md` |
| B5 | 装了表 ⇒ `decision` 由 `effect` 派生（Allow→`pass`、Deny→`reject`），`observe_only` 原样透传配置值；`reason` 写 `gate=installed; effect=… rule=… observe_only=…` | `crates/tuck-gateway/src/lib.rs:215-223, 242-256, 294-303` |
| B6 | 响应形状 `GateResponseOut{decision, effect, observe_only, reason}`，HTTP 恒 `200`（除 JSON 解析失败由 axum 返回 4xx/422，未另判） | `crates/tuck-gateway/src/lib.rs:183-192, 303` |
| B7 | 每次判定若装了 `audit` 链则追加一行审计，payload 字段为 `source:"security_gate"`、`job_id`、`index`、`tool`、`args_len`、`labels`（仅计数）、`decision`、`effect`、`observe_only`、`reason`；写失败写入 `reason` 的 `audit=failed` | `crates/tuck-gateway/src/lib.rs:264-290`（payload 在 `:268-281`） |
| B8 | **审计行不含 `scope`，也不含任何经认证主体字段**（`scope` 只可能间接出现在 reason？——不出现：reason 模板只有 `why; tool= job= index= args_len= labels=; audit_note`） | `crates/tuck-gateway/src/lib.rs:216-221, 298-301` |

#### C. `AccessTable`（scope→capability 准入） `[准入]`

| # | 事实 | 证据 |
|---|---|---|
| C1 | `admit(scope, capability)`：精确字符串匹配 `r.scope == scope && r.capability == capability`；**deny 优先**于 allow（先扫到 deny 立即返回）；无匹配走 `default_action` | `crates/tuck-gateway/src/access.rs:133-147` |
| C2 | 默认 `default_action = Deny`、`observe_only = false` | `crates/tuck-gateway/src/access.rs:59-70` |
| C3 | `compile` 拒绝空 id/空 scope/空 capability/重复 id；任何结构问题硬错，不进入半配置状态 | `crates/tuck-gateway/src/access.rs:111-128` |
| C4 | `admit_request(scope: Option<&str>, target: &Target)`：无 scope 或纯空白 ⇒ **直接 Deny**（即使 `default_action=Allow`）；否则对 `required(target)` 逐个 `admit`，首个 Deny 胜出 | `crates/tuck-gateway/src/access.rs:173-199` |
| C5 | `Admission::allowed()` = `observe_only || effect == Allow` —— 观察态下"允许"恒为 true | `crates/tuck-gateway/src/access.rs:100-106` |
| C6 | `admit` 是纯函数（无时钟、无网络、无全局状态）；同 `(scope, capability, table)` 同结果 | `crates/tuck-gateway/src/access.rs:28-31, 130-147` |

#### D. 现有静态 key / JWT 认证 `[身份]`

| # | 事实 | 证据 |
|---|---|---|
| D1 | `authenticate(headers: &HeaderMap, auth: &AuthConfig) -> Result<Caller, ()>`（`pub(crate)`）：只认 `Authorization: Bearer <token>`，无头/非 Bearer 即 `Err` | `crates/tuck-gateway/src/identity.rs:23-30` |
| D2 | 通道 1 · JWT HS256：若配了 `jwt_secret`，用 `token::verify(token, secret, now)` 验签+过期；成功返回 `Caller{api_key_id: None, sub: Some(claims.sub), scope: Some(claims.scope)}` | `crates/tuck-gateway/src/identity.rs:32-44` |
| D3 | `token::verify`：三段式、**算法钉死 HS256**、HMAC 签名**常数时间比较**、`now >= exp` 即过期、无 secret 即 `NoSecret`；**不校验 `iss`** | `crates/tuck-gateway/src/token.rs:69-107`（算法钉死 `:78-83`、常数时间 `:86-89`、过期 `:94-97`） |
| D4 | JWT `Claims`：`iss, sub, scope, iat, exp`；`scope` 文档定位为"opaque label，never interpreted" | `crates/tuck-gateway/src/token.rs:7-9, 37-49` |
| D5 | 通道 2 · 静态 key：`token == key.as_str()` 相等即 `Caller{api_key_id: Some("system"), sub: None, scope: None}`；**scope 恒为 None**、比较不是常数时间（普通 `==`） | `crates/tuck-gateway/src/identity.rs:45-53` |
| D6 | `AuthConfig` 两个通道均为 `None`（或未配）⇒ 任何 token 都 `Err`（fail-closed） | `crates/tuck-gateway/src/identity.rs:45-53`；`crates/tuck-gateway/src/state.rs:36-40` |
| D7 | `authenticate` 全仓调用点**恰好三处**：`gov.rs:83`（`/v1/chat/completions` 的 `governed_chat`）、`audit_api.rs:30`（`/v1/audit`）、`audit_api.rs:114`（`/v1/stats`）；失败均返回 HTTP `401` | `grep -rn "authenticate(" crates` 输出；`crates/tuck-gateway/src/gov.rs:83-94`；`crates/tuck-gateway/src/audit_api.rs:30-41, 114-125` |
| D8 | `governed_chat` 在认证**之后**才用 `caller.scope.as_deref()` 调 `admit_request`；确认 Deny 且 `!verdict.allowed()` 时返回 `403 access_deny`；观察态只记录+通知不拦 | `crates/tuck-gateway/src/gov.rs:108-166`（`admit_request` 在 `:119-122`，`403` 在 `:152-164`） |
| D9 | 路由装配 `governance_router` 只登记 3 条路由并 `with_state(pipeline)`，**没有认证 layer/middleware**；每个 handler 各自调用 `authenticate` | `crates/tuck-gateway/src/router.rs:19-46` |
| D10 | `Caller` 三字段：`api_key_id` / `sub` / `scope`；审计侧 `caller_of` 把非空项写成 `api_key_id` / `sub` / `scope`（不落凭据） | `crates/tuck-gateway/src/state.rs:48-55`；`crates/tuck-gateway/src/ledger.rs:15-27` |
| D11 | `token::issue` 存在（HMAC 签发），但全仓仅测试代码调用（`token.rs` 单测 `:139-194`、`tests/audit_query.rs:60`）；**没有 CLI、HTTP 端点或二进制入口签发 token** | `grep -rn "token::issue\|issue(" crates`；`crates/tuck-gateway/src/token.rs:110-116` |
| D12 | `identity` 模块（含 `authenticate`）只在 `all(feature="policy", feature="redact")` 下编译；`state`（`AuthConfig`/`Caller`）同门控。而 gate 路由/handler 无特性门控 | `crates/tuck-gateway/src/lib.rs:51-59, 157-167, 204` |

#### E. 消费端事实（`anaphase-helix`，只读，用于兼容判断）

| # | 事实 | 证据 |
|---|---|---|
| E1 | Anaphase 的 gate 请求是 `POST <gate_url>`，头只有 `content-type: application/json`，**不带 Authorization** | `anaphase-helix/src/adapters/security_gate.rs:125-140` |
| E2 | `verdict_for(status, body)`：**非 2xx ⇒ `GateVerdict::HitlRequired`**（`permits()==false`，拦）；2xx 且 `observe_only=true` ⇒ **`Observed`**（`permits()==true`，放行）；2xx 且 `decision="reject"` ⇒ `Reject` | `anaphase-helix/src/adapters/security_gate.rs:91-101`；`anaphase-helix/src/security.rs:106-108` |
| E3 | 声明 scope 的来源：`PipelineConfig.caller_scope`，缺省 = `env!("CARGO_PKG_NAME")`（可被 codex JSON 的 `caller_scope` 覆盖），随每次 `GateCheck` 发送 | `anaphase-helix/src/pipeline/mod.rs:42, 73, 233` |
| E4 | `gate_url` 由 `tuck_endpoint` 派生 `{base}/v1/security/gate`（或显式 `gate_url` 覆盖） | `anaphase-helix/src/adapters/security_gate.rs:155-161` |

#### F. 相关测试（本次运行均为 ok） `[测试]`

| # | 测试 / 文件 | 覆盖的事实 | 证据 |
|---|---|---|---|
| F1 | `tests/security_gate_test.rs`（4 条）：`call()` 只发 `content-type` 头、**不发 Authorization** | ① `gate_endpoint_exists_and_answers_the_agreed_shape`：无表 ⇒ `decision=reject, observe_only=false`；② `gate_reason_names_whether_a_gate_is_installed`：`reason` 含 `gate=none`；③ `installed_gate_names_its_verdict_even_in_observe_mode`：装表（allow `scope=anaphase`，capability `allow_me`，`observe_only=true`）后，不带凭据、请求体 `{"scope":"anaphase","tool":"allow_me"}` ⇒ **`decision=="pass"`**（`:131-145`）；④ `every_verdict_leaves_a_row_in_the_audit_chain`：审计链前进 1 行且含 `security_gate` 与 `job_id` | `crates/tuck-gateway/tests/security_gate_test.rs:23-42, 44-59, 61-72, 79-146, 153-196` |
| F2 | `tests/access_test.rs`（22 条） | `AccessTable` 纯语义：allow/deny/deny 优先/默认 deny/空表拒一切/scope 隔离/observe_only/幂等/compile 拒绝/`admit_request` 无 scope 直接拒、observe 模式等 | `crates/tuck-gateway/tests/access_test.rs:27-288` |
| F3 | `tests/access_gate_test.rs`（8 条） | `governed_chat` 的准入接线：空表 403、无表弃权、先于检测、observe 不拦但仍上报、通知 sink。测试用静态 key `Bearer k`，并断言静态 key 调用方 `scope == None` | `crates/tuck-gateway/tests/access_gate_test.rs:23-38, 63-96, 154-164` |
| F4 | `tests/governance_test.rs`（7 条） | `/v1/chat/completions` 的 401（无头/错 key）与 `AuthConfig::default()` fail-closed —— **只打 chat，不打 gate** | `crates/tuck-gateway/tests/governance_test.rs:247-318` |
| F5 | `tests/audit_query.rs`（5 条） | JWT `scope` claim 进审计并可被 `/v1/audit` 查回；`/v1/audit` 需凭据；静态 key 仍可用（system 级） | `crates/tuck-gateway/tests/audit_query.rs:152-227` |
| F6 | `tuck-gateway` lib 单测 54 条 | 含 `token::tests::*`（valid/expired/wrong secret/algorithm confusion/deterministic issue 等） | `cargo-test-workspace-all-features.txt` 第 386-442 行 |
| F7 | **不存在的测试** `[缺口]` | 全仓没有：带 `Authorization` 调 `/v1/security/gate` 的测试；gate 拒绝未认证请求的测试；gate 上 body `scope` 与凭据 scope 不一致的测试 | `grep -rn "authorization" crates/tuck-gateway/tests/security_gate_test.rs` 无命中；`security_gate_test.rs` 全文已读 |

### 2.3 区分「scope 准入」与「已认证调用方身份」

| 维度 | 现状（`/v1/security/gate`） | 对照（`/v1/chat/completions` 等） |
|---|---|---|
| 谁在说话 | **不知道**；无凭据检查 | `authenticate` 认证后得到 `Caller`（`sub`/`api_key_id`） |
| `scope` 从哪来 | 请求体 JSON（`lib.rs:174`，`serde(default)`，缺省空串） | JWT `scope` claim（`identity.rs:41`）；静态 key 为 `None` |
| 判定依据 | `admit(scope, tool)` 查表（`lib.rs:210`） | `admit_request(caller.scope, Target{supplier, model})` 查表（`gov.rs:119-122`） |
| 观察态 | 表配置 `observe_only=true` 时 `decision` 照实报、`observe_only=true`，是否拦交给消费方 | 同语义，记录/通知但不 403 |
| 审计里记谁 | 只有 `job_id/index/tool/args_len/labels 计数/decision/effect/observe_only/reason`；**不记 scope、不记身份** | 记 `caller{api_key_id?, sub?, scope?}` + `scope` |
| 未认证时 | **照常给出准入裁决**（表允许就 `pass`） | `401 unauthorized` |

---

## 3. D3 · 选项单（2–3 案）

> 三案都是**提案材料**，最终方案由 Accountable 选，db-agent / lead 均不代签。

### 3.0 三案共有的约束与设计前提（由 §2 事实推出）

1. **已认证身份必须先于准入**：先认证、后判表；未认证不得触达 `AccessTable` 的 `pass`。
2. **认证失败绝不携带 `observe_only=true`**：Anaphase `verdict_for` 对 2xx+`observe_only=true` 直接 `Observed`（放行）（`security_gate.rs:91-101`）。认证/不匹配的拒绝必须是 **非 2xx** 或 **2xx 且 `decision=reject, observe_only=false`**。
3. **`scope` 必须取自认证结果，不取自请求体**；请求体 `scope` 只能作为"一致性声明"被校验（非空且不等 ⇒ 拒绝），或忽略。这样"自报 scope"不再产生授权。
4. **`gate=none` 现状（ADR-0008）保持不变**：没装表仍是 `reject + observe_only=false + gate=none`；认证层不改变它。
5. **实现缝（代码事实）**：
   - gate 的 state 是 `Gateway`，当下不持有 `AuthConfig`（`lib.rs:113-124, 384-395`）；需要把认证配置送进 gate state（或在 `mount_security_gate_with` 增参数/增 `GatewayConfig` 字段——所有现有测试字面量均带 `..Default::default()`，加字段不破坏它们：`tests/proxy.rs:46, 121`、`tests/security_gate_test.rs:24, 93, 164`）。
   - `identity::authenticate` 受 `all(policy, redact)` 门控（`lib.rs:57-59`），而 gate 路由在任何特性组合下都编译。要么把 `identity` 的编译门控调整为"access 或 policy+redact 任一"，要么在缺特性时**按未认证 fail-closed** 并具名。不能在缺特性时静默跳过认证。
   - 审计 payload 目前不含 `scope`/主体（`lib.rs:268-281`）；若加字段，只影响新行（不改旧行 hash），但需回归 `every_verdict_leaves_a_row_in_the_audit_chain` 并用既有字段集做断言。
   - 该门是 `POST /v1/security/gate`，请求体为 JSON（`Json<GateCheckIn>`）；若需读取 `HeaderMap`，handler 加提取器即可，不改客户端契约。

### 3.1 案 A · 复用现有 Bearer 双通道（JWT HS256 或静态 key）

| 项 | 内容 |
|---|---|
| **调用方如何认证** | `Authorization: Bearer <token>`。复用 `identity::authenticate`：① JWT HS256（`jwt_secret`）→ `Caller{sub, scope}`；② 静态 key（`api_key`）→ `Caller{api_key_id:"system", scope:None}`，因静态 key 无 scope，需新增一条配置把静态 key 映射到一个固定 scope（例如 `gateway.gate_static_scope`，默认空 ⇒ 静态 key 过不了 gate）。 |
| **scope 如何绑定到主体** | 认证成功得到主体：JWT = `(sub, claims.scope)`；静态 key = `("system", 配置的固定 scope)`。gate 用**主体 scope** 查 `AccessTable::admit`。请求体 `scope` 若为空 → 直接用主体 scope；若非空且 ≠ 主体 scope → 拒绝（`mismatch`）。 |
| **未认证 / 不匹配如何 fail-closed** | 无头、非 Bearer、签名错、过期、`jwt_secret` 未配且静态 key 不匹配、静态 key 无映射 scope ⇒ **401**（建议；不写 observe_only 语义、或写一条 `auth=missing/invalid` 审计行）。已认证但 body scope 不一致或表拒 ⇒ `200 + decision=reject + observe_only=false + reason` 具名 `identity_scope_mismatch` / 规则 id。表未装 ⇒ 现状 `gate=none reject`。 |
| **兼容 / 迁移 / 回退** | 现状 Anaphase 不带凭据（`security_gate.rs:129-139`），若直接强制认证，所有工具调用会被 Anaphase 映射成 `HitlRequired` 而全拦。需要**两段式**：Tuck 先加认证能力 + 配置开关（如 `gateway.gate_require_auth`，默认 false 保持现状，或默认 true 由 owner 定）→ Anaphase 适配器补 `Authorization` 头与 scope 对齐（跨仓另单）→ 再开强制。回退：关开关即回现状；Anaphase 侧回退同理。 |
| **回归测试矩阵** | R1 无头+装表（allow `anaphase/allow_me`）+ body scope=anaphase → 401/非 pass；R2 错 key/过期 JWT/错 secret/篡改 payload ⇒ 401；R3 有效 JWT(scope=anaphase, sub=X)+body scope=anaphase+表允许 ⇒ `pass`；R4 有效 JWT(scope=anaphase)+body scope=other ⇒ reject（mismatch 具名，且不查表成功）；R5 有效 JWT(scope=other)+表只允许 anaphase ⇒ reject；R6 有效 JWT+表 `observe_only=true`+默认 deny ⇒ `decision=reject, observe_only=true`（保持现状）；R7 无表：带/不带凭据都 `gate=none reject`；R8 静态 key：有映射 scope 查表、无映射 ⇒ 401；R9 认证失败行是否落审计、落哪些字段；R10 现有 F1-F5 全量；F1 的正向样本要改（补头或开开关保留旧行为）；R11 跨仓（另单）：Anaphase 收到 401 时 `HitlRequired`/blocked 且不调 Tentacle。 |
| **风险与未决** | ① 静态 key 比较非恒定时间（`identity.rs:47`），需改为常数时间比较；② 静态 key→scope 映射是新配置面（默认必须 fail-closed）；③ `identity` 模块特性门控需调整（§3.0-5）；④ 共享 `jwt_secret` 是唯一签发根，能签发任意 scope；无签发入口（D11）；⑤ `token::verify` 不校验 `iss`；⑥ 401 在 Anaphase 被记为 `HitlRequired` 而非 `Reject`（`security_gate.rs:91-93`），运维可读性较弱。 |

### 3.2 案 B · gate 仅接受 JWT HS256（`scope` claim 即身份绑定）〔提案偏向〕

| 项 | 内容 |
|---|---|
| **调用方如何认证** | 仅 `Authorization: Bearer <JWT HS256>`，复用 `token::verify`（算法钉死、常数时间验签、过期、无 secret 即拒）。静态 key 不上 gate（继续服务 `/v1/chat/completions`、`/v1/audit`、`/v1/stats`，不改变现状）。 |
| **scope 如何绑定到主体** | 直接取 `claims.scope`；主体 = `claims.sub`。请求体 `scope` 非空且 ≠ claim ⇒ 拒绝；空 ⇒ 用 claim。`admit(claims.scope, tool)`。`sub` 与 `scope` 入审计行（新字段）。 |
| **未认证 / 不匹配如何 fail-closed** | 无头/非 Bearer/坏签名/过期/alg 非 HS256/secret 未配 ⇒ **401**；已认证但 body scope 不一致 ⇒ `200 + reject + observe_only=false`（`identity_scope_mismatch`）；表拒 ⇒ 现状 `reject`（或观察态照实报）；表未装 ⇒ `gate=none reject`。 |
| **兼容 / 迁移 / 回退** | 与 A 同样两段式开关；Anaphase 侧：`gate` 请求加 `Authorization: Bearer <jwt>`，且 codex `caller_scope` 必须与 token `scope` 一致（`pipeline/mod.rs:42, 73, 233`）。需要有人**签发** JWT：`token::issue` 已实现但无生产入口（D11），实现单需补一个离线签发方式（CLI 或脚本，属实现范围，不在本单）。回退：关开关。 |
| **回归测试矩阵** | R1 无头+装表（allow `anaphase/allow_me`）+ body scope=anaphase ⇒ 401；R2 错 secret/篡改/过期/alg=HS512 或 none ⇒ 401（算法混淆已有单测 `token::tests::algorithm_confusion_rejected`）；R3 有效 JWT(scope=anaphase,sub=X)+body scope=anaphase ⇒ `pass`；R4 有效 JWT(scope=anaphase)+body scope=other ⇒ reject 具名；R5 有效 JWT(scope=other)+表只允许 anaphase ⇒ reject（用 claim 查表）；R6 有效 JWT+表 `observe_only=true` ⇒ 保持现状；R7 无表+有效 JWT ⇒ `gate=none reject`；R8 静态 key 打 gate ⇒ 401（或按开关关闭时走旧逻辑）；R9 审计行含 `sub`、`scope`、`decision`；R10 现有 F1-F5，F1 正向样本补 JWT；R11 跨仓（另单）：Anaphase 发头后 pass；未发头被拦且不调 Tentacle；R12 `gate_require_auth=false` 时旧行为逐字不变（开关的回归）。 |
| **风险与未决** | ① 共享 HS256 secret 仍是信任根：持有 secret 者可签发任意 `sub`/`scope`；如要按调用方隔离/吊销，需要"每调用方一 secret 或密钥 ID"（会把方案推向 C 的密钥环，但可后置）；② token 签发与轮换流程缺失（D11）；③ `iss` 未校验（可一并补）；④ 现网 Anaphase 不带凭据，未完成 Anaphase 改单前打开强制会全拦（须两段式）；⑤ 单点：`jwt_secret` 配了即启用 JWT 通道，需明确 `api_key` 与 `jwt_secret` 在 gate 上的边界，避免"配了 api_key 以为 gate 有认证"。 |

### 3.3 案 C · 调用方密钥表（每调用方一条：id + key + scope）

| 项 | 内容 |
|---|---|
| **调用方如何认证** | 新增配置表 `[[gateway.callers]]`（`id`、`key`（或 key 哈希）、`scope`），gate 用 `Authorization: Bearer <key>` 与表条目常数时间比较；命中 ⇒ 主体 `(id, scope)`。与 `AuthConfig{api_key,jwt_secret}` 并存，或把 `api_key` 升级为表（单源考虑见风险）。 |
| **scope 如何绑定到主体** | 直接取表条目的 `scope`；不看请求体 scope（或非空必须一致）。`admit(条目.scope, tool)`。 |
| **未认证 / 不匹配如何 fail-closed** | 无头/不匹配任一 key/表空/表未配 ⇒ **401**（绝不 observe_only）；body scope 不一致 ⇒ reject；表未装 ⇒ `gate=none reject`。 |
| **兼容 / 迁移 / 回退** | 不依赖 JWT 签发（无 HS256 共享密钥、无过期续签）；Anaphase 配一把 key + scope 对齐即可。回退：删表/关开关。 |
| **回归测试矩阵** | 与 B 同构的 R1-R12（把"JWT 校验"换成"密钥表校验"）：R2 加"错误 key / key 前缀匹配"（防 `starts_with` 类缺陷）；R8 改"不在表内的静态旧 key ⇒ 401"；R9 审计含 `caller_id`、`scope`。 |
| **风险与未决** | ① 新增第三套凭据概念（`api_key`、`jwt_secret`、`callers`）与"事实单源"冲突风险：要么把 `api_key` 归并为表的一行，要么明确 `callers` 只服务 gate、其它端点不复用——需 owner 裁决；② 密钥落 `config.toml` 的保管与轮换（无内置轮换工具）；③ 无过期机制，泄露即长期有效（需人工轮换）；④ 静态 key 比较需常数时间；⑤ 仍受 §3.0-5 的特性门控约束。 |

### 3.4 对比与提案（提案，不是选型）

| 维度 | A 双通道 | B 仅 JWT | C 调用方密钥表 |
|---|---|---|---|
| 复用现有代码 | 高（`authenticate` 直接复用） | 高（`token::verify` + `authenticate` 的 JWT 分支） | 低-中（新校验逻辑，但短） |
| scope 与主体的绑定强度 | 中（JWT 强；静态 key 靠固定映射） | 强（签名 claim 自带 sub+scope） | 中（服务端表定值，不依赖调用方声明） |
| 新增配置面 | 1 项（静态 key 映射 scope）+ 开关 | 0 新凭据字段（复用 `jwt_secret`）+ 开关 | 一张新表 + 开关 |
| 新增运维负担 | 低 | 中（token 签发/过期/续签） | 中（密钥分发/轮换） |
| 兼容缺口（Anaphase） | 需加头 + 静态 key 映射 | 需加头 + 签发 token + scope 对齐 | 需加头 + 配 key |
| 单源/解耦风险 | 低 | 低 | 中（与 `api_key` 并存两套 key 概念） |
| 签发/轮换未决项 | 同 B | token 无签发入口（D11） | 无轮换工具 |

**提案（供 Accountable 选择，不是签署）**：若目标是"最小新增面 + scope 密码学绑定到主体"，**案 B** 最贴合现状：`scope` 来自已签名 claim，`sub` 可归因，复用已有且被测试覆盖的 `token::verify`，不引入第三套凭据表。若 Accountable 更看重"零 token 运维"，**案 C** 更省事但需先裁决与 `api_key` 的单源归属。**案 A** 仅在必须让静态 key 直接过 gate 时才有必要。任何一案都必须保留 `gate=none` 的 fail-closed 现状，且未认证路径绝不能带 `observe_only=true`。

### 3.5 实现前必须由 Accountable 裁决的问题

1. 选 A / B / C（或"先 A 后 B"等组合），以及是否接受两段式迁移。
2. 未认证返回 `401` 还是 `200+reject`（会改变 Anaphase 侧 `HitlRequired` vs `Reject` 的可读性；两者都拦）。
3. 强制认证的开关默认值（`true` 立即收紧但需 Anaphase 先就绪；`false` 先发布能力再收紧）。
4. JWT 的签发与轮换责任方；是否同时补 `iss` 校验；共享 secret 是否可接受。
5. 审计行是否新增 `sub` / `scope` / `auth` 字段（会改变新行的 payload 形状，需兼容旧账本查询）。
6. 是否允许同步给 Anaphase 派"适配器带凭据"的跨仓单（本单不做）。

---

## 4. 复现命令（供 lead 抽样）

```bash
cd /Users/jason/Developer/Jasonmilk/Tuck
git rev-parse HEAD && git branch --show-current && git status --porcelain
export PATH="/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH"
bash tools/verify.sh; echo "exit=$?"

# D2 关键抽样
grep -n "HeaderMap\|authenticate\|admit(" crates/tuck-gateway/src/lib.rs | head
grep -rn "authenticate(" crates/tuck-gateway/src
sed -n '131,146p' crates/tuck-gateway/tests/security_gate_test.rs
sed -n '91,102p' ../anaphase-helix/src/adapters/security_gate.rs

# 证据提交（helix-mind）
cd ../helix-mind
git show --stat HEAD
```

---

## 5. 未验证与限制

- **未测 live**：未启动 Tuck 二进制、未向任何端口发请求；"生产已挂 gate"只由 `main.rs:284-287` 与构建特性推出，不是本次运行观测。
- **未读线上配置**：`access_rules_path` 指向的规则文件内容未读（避免触碰用户环境/凭据）；哪条 `scope→tool` 允许在生产生效，未验证。
- **未跑 Anaphase 测试**：§2.E 的消费端事实来自只读源码；未执行其测试。
- **构建非干净**：本次 verify 复用 `target/` 缓存（21 s）；clean build、默认 feature 测试、`cargo test -p` 单 crate 测试、release、bench 均未跑。
- **未做安全强度验证**：无渗透/定时侧信道实测；"静态 key 比较非常数时间"仅由源码 `identity.rs:47` 的 `==` 判读。
- **D2 的 `[缺口]` 仅限本次搜索范围**（`Tuck/crates` 与 `anaphase-helix/src`）；不证明别处（如未纳管的脚本、其它仓）一定没有。
- **SD-01 仍 OPEN**：本单不关闭它，关闭需要 Accountable 选型 + 实现 + 回归证据。