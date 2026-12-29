# SD-01 · 调用方身份：A/B/C 决策对照与两仓最小契约（第 1 单）

> **实施附注（2026-12-30，lead 验收记录）**：Accountable 已批准 C 案与 B 变体迁移顺序；实现与验收见 [SD-01 实现验收报告](sd01-implementation-acceptance-2026-12-30.md)。三条 note 的最终口径：`decision` 只承载 200 行策略结果，401/403 行为空——这取代 §4.1 表中“401/403 行写 `unauthenticated`/`insufficient_scope`”的旧格；`sub`/`key_id` 在 401/403 行仍按表为 `null`。SD-01 状态见[安全债登记](../helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md)。

> **后续状态（2026-12-30，第 3 单）**：实施单曾包含的临时 opt-out 已撤除并合入 `Tuck rs@7cf8942`；新审计行不再写 `opt_out_sunset`，历史 opt-out 行仍可查、仍计数。§3 的 opt-out 过渡规则与 §4.1 的 `opt_out_sunset` 自此仅作为历史契约/旧行兼容口径。第 3 单验收见 [SD-01 第 3 单验收报告](sd01-opt-out-removal-acceptance-2026-12-30.md)；SD-04（`token::verify` 的 `iss`）随后由单独小单关闭（`Tuck rs@b2389ce`，见 [SD-04 验收报告](sd04-jwt-issuer-acceptance-2026-12-30.md)）。

- **日期**：2026-12-30
- **执行 owner**：db-agent
- **状态**：`DECISION_BRIEF_AND_CONTRACT` —— 只出对照与契约；**未改任何产品代码、测试、配置；未实现身份门；SD-01 状态未动（仍 OPEN）**
- **范围**：只写本文件，只在 `helix-mind` 的 `rs` 分支提交（未 push）
- **基线**：`Tuck rs@6a9fadd`、`helix-mind rs@cbc9fcb`、`anaphase-helix rs@b4dea4c`（三者开工时工作树干净，与交接单一致）

---

## 验收摘要（一屏）

| 项 | 值 |
|---|---|
| 基线 HEAD | Tuck `6a9fadd` / helix-mind `cbc9fcb` / anaphase-helix `b4dea4c`（均 `rs`，均干净） |
| 结果 commit | 交付 commit `e4a8818`（仅本文件）；其后仅有一个回填本行 hash 的元数据提交（`git log -1` 可见） |
| 推荐案（**提案**，待 Accountable 签） | **C（每调用方独立密钥表，仅单一固定调用方）**，并附 7 条实施前置条件（§1.5）；B2 作为未来多调用方/外部边界的演进终点 |
| D1 A/B/C（含 B1/B2）对照 | **done** —— §1 |
| D2 两仓最小契约 | **done** —— §2：401/403 语义、优先级、Anaphase `AuthFailure`/`GateUnavailable` 与 `HitlRequired` 分离、两仓施工单与测试矩阵 |
| D3 secure-by-default 迁移 | **done** —— §3：代码默认 `enforce=true`、opt-out 仅服务端且带日落日期与自动收口、迁移顺序、失败模式 |
| D4 审计字段与遗留债务 | **done** —— §4：字段 schema、不可信输入边界、旧行不改、`iss` 债务留痕 / B 案完整校验清单 |
| 未验证/限制 | §5（未跑任何代码/测试、未访问 live、未读私有配置；全部结论来自当前源码行号与第 0 单已验收证据） |

**需 Accountable 一次签清的事项**

1. **选案**：C（提案）／A／B1／B2 或组合路径。
2. **状态语义与优先级**（§2.1）：401（无凭证 `WWW-Authenticate: Bearer`；无效 `error="invalid_token"`）→ 403（`insufficient_scope`）→ 200+`decision`（`AccessTable` 策略 / `gate=none` / `observe_only`）；认证与 scope 失败永不再用 200。
3. **403 的边界**：只有"已认证主体无法承担所请求的 scope"走 403；`AccessTable` 对已绑定 scope 的 Allow/Deny 仍是 200+`decision`（保留 `observe_only`）。若 Accountable 想把"表默认拒绝"也算作 403，需另行改写，本契约不采用（理由见 §2.1 末）。
4. **C 的配置形态**：`[[gateway.gate_auth_keys]]`（`key_id`、`principal`、`key_sha256`、`allowed_scopes`），凭据格式 `<key_id>.<secret>`（secret 32 字节随机、只存 SHA-256）、`allowed_scopes` 多值时请求体 `scope` 只能在集合内**选择**、不得扩权；v1 建议每 key 单 scope。
5. **Anaphase 新结果枚举**：`AuthFailure{kind: Unauthenticated|InsufficientScope, reason}` 与 `GateUnavailable(reason)`（§2.4）；`HitlRequired` 只留给 `decision=="hitl_required"`；未知 decision / 解析失败 / 5xx / 超时全部 → `GateUnavailable`（仍 fail-closed）。
6. **迁移开关**：`gateway.gate_auth_enforce` 代码默认 `true`；opt-out 只能服务端显式 `false` 且必须同时给 `gate_auth_opt_out_sunset`（到期自动恢复强制，见 §3.1）；是否接受该开关为一次性例外并在下一单删除。
7. **迁移顺序**（§3.2）：A 顺序＝交接单原序（凭据→Tuck 发布默认强制→Anaphase 带凭据并处理 401/403→撤 opt-out）；B 变体＝Anaphase 先发头（旧 Tuck 忽略）→Tuck 默认强制，全程不需要 opt-out。选 A 还是 B 变体。
8. **审计新增字段**（§4.1）：`sub`、`key_id`、`auth_result`、`auth_reason`、`requested_scope`、`effective_scope`、`trace_id`、`http_status`；旧行不改；401 行 `sub`/`key_id` 为 `null`。
9. **遗留债务处置**：选 C 时另立小单补 `token::verify` 的 `iss` 校验（§4.4），不在实现单内顺带改。
10. **是否同步派 Anaphase 适配器单**（跨仓凭据注入与 401/403 处理），以及谁负责生成/轮换 `anaphase` 密钥。

---

## 0. 基线与边界

- 开工核对三仓 HEAD/分支/工作树与交接单完全一致（见上）。未重跑基线、未跑任何测试或二进制、未访问 live/端口/数据库/凭据、未读交接单目录其它文件。
- 所有事实以当前源码为准；行号：`Tuck/...` 对 `6a9fadd`，`anaphase-helix/...` 对 `b4dea4c`。第 0 单已验收的现状事实只引用不重述。

---

## 1. D1 · A/B/C 决策对照

### 1.1 备选案定义

| 案 | 一句话定义 |
|---|---|
| **A** | 复用现有静态 key（`gateway.api_key`），在配置里把它映射到一个固定 scope；gate 用 `Authorization: Bearer <api_key>`，用映射 scope 查 `AccessTable` |
| **B1** | JWT HS256，**Tuck 自签、Tuck 验签**（复用 `token::verify` + `jwt_secret`），`scope`/`sub` 来自 claim；无独立签发方 |
| **B2** | JWT，**独立签发方 + 非对称验签**（签发方持私钥，Tuck 只持公钥，按 `kid` 选钥），`scope`/`sub`/`iss`/`aud` 来自签名 claim |
| **C** | 每调用方独立密钥表：`key_id → principal → allowed_scopes`；只存不可逆哈希、常数时间比对；gate 从表派生主体与有效 scope |

### 1.2 对照总表

| 维度 | A 静态 key + 固定 scope | B1 Tuck 自签自验 JWT HS256 | B2 独立签发 / 非对称 JWT | C 每调用方密钥表 |
|---|---|---|---|---|
| 签发方 / 验签方 | 无签发；Tuck 直接比 `gateway.api_key`（`config.rs:373-377`） | **Tuck 签发 + Tuck 验签**（`token::issue` 现无生产入口，`token.rs:112-116`；`token::verify` 在 `token.rs:69-107`） | 独立签发方签，Tuck 持公钥验 | 无 token 签发：运维按调用方生成密钥，Tuck 持有其哈希并比对 |
| 密钥 custody | Tuck 配置与所有调用方各持同一明文 key；与 `/v1/chat/completions`、`/v1/audit`、`/v1/stats` 共用同一 key | 签发与验签进程持**同一** HS256 secret（= `jwt_secret`）；secret 副本可签发任意 token | 签发方独占私钥；Tuck 配置只有公钥（泄露不可伪造） | 调用方持自己的 secret；Tuck 配置只存 SHA-256 哈希（不可还原成可用凭据）；运维（能改配置者）是信任根 |
| **验签方能否自行签发任意 `sub`/`scope`** | 不适用（key 本身即凭据，读配置者可冒充任意调用方） | **能**。任何持 `jwt_secret` 者（Tuck 自身、能读/改 `config.toml` 的人）可签任意 `sub`/`scope`；`sub` 只是持钥者自述 | **不能**。Tuck 只有公钥，无法为任意 `sub`/`scope` 造签名 | **不能**。Tuck 只有哈希，无法伪造某调用方的凭据；但运维可为任意 principal 新增条目（服务端配置权=根信任，与所有案相同） |
| 调用方如何认证 | `Authorization: Bearer <api_key>` | `Authorization: Bearer <JWT>` | `Authorization: Bearer <JWT>`（含 `kid`） | `Authorization: Bearer <key_id>.<secret>` |
| scope 如何绑定主体 | 配置把 key 映射为固定 scope；无 principal（现有 `Caller` 静态 key 分支 scope 恒 `None`，`identity.rs:45-53`） | 取 `claims.scope`；主体 `claims.sub` | 取 `claims.scope`；主体 `claims.sub`；校验 `iss`/`aud` | 取表条目的 `allowed_scopes`（请求体 `scope` 只能在集合内选择，不得扩权）；主体 `principal` |
| 签发 / 轮换 / 吊销 | 无签发/过期；轮换 `api_key` 需重启且**同时打断 chat/audit**；吊销=改配置+重启 | 签发入口缺失；轮换 `jwt_secret` 使全部 token 失效且**同时打断 chat/audit**；无按 `sub` 吊销；靠 `exp` 自然过期 | 签发方负责签发/续签；轮换靠 `kid` 多公钥并存；吊销=移除公钥或 `exp`+denylist | 生成：CSPRNG 32 字节 → `<key_id>.<secret>`；轮换：同 `principal` 增加新 `key_id` 并行，切完删旧；吊销：删条目（或标 `revoked`）后重启；无过期（建议加可选 `not_after`） |
| 爆炸半径 | **最大**：泄露一件 = gate + chat + audit 读全失守 | **大**：secret 泄露可伪造任意主体；轮换波及 chat/audit | 私钥泄露=签发方级；单 token 泄露=该 token 到期前 | **最小**：单 key 泄露 = 该 principal 的 allowed_scopes；不影响其它调用方；配置泄露只暴露哈希 |
| 与 `api_key`/`jwt_secret` 事实单源 | 直接复用 `api_key` → 单源但把 admin 凭据扩成 gate 凭据（权限面变大） | 复用 `jwt_secret` → 单源，但 gate 身份与 chat/audit 绑定在同一 secret | 新增公钥配置，与 `api_key`/`jwt_secret` 无关（新增第三套凭据概念） | 新增 `gate_auth_keys`，与 `api_key`/`jwt_secret` **并存**（明确端点隔离：gate 只收密钥表，静态 key/JWT 打 gate 一律 401）；长期收敛见 §1.5 |
| 改码 / 配置 / 测试 / 迁移成本 | 低（HeaderMap + 映射配置 + 映射查表），但测试同样要重写 4 条 gate 测试 | **中高**：需新生产签发入口、`iss` 校验、gate state 拿 auth、配置、测试；Anaphase 需换取 token 流程 | **最高**：`token.rs` 只有 HS256；需 EdDSA/ES256 验签实现（`ed25519-dalek` 在 workspace 但 gateway 未接，`tuck/Cargo.toml:41`）、`kid`/`iss`/`aud` 校验、独立签发方组件 | **中低**：新增 gate 认证模块 + 配置 + 启动校验 + 测试；无需新依赖（`sha2`/`hmac`/`base64` 已在 `tuck-gateway/Cargo.toml:31-33`）；Anaphase 只需配一把 key |
| 外部 CallerVerify 前是否淘汰 | **大概率淘汰**：无 principal/key_id、无法按调用方吊销，任何真正的调用方身份机制都会替换它 | **较可能淘汰**：对称自签自验与"独立可验证"相悖，会被 B2 或密钥/断言取代 | **不淘汰**：与未来独立签发/验签同构，是最接近 CallerVerify 的本地验签底座 | **不淘汰**：`key_id → principal → allowed_scopes` 正是未来最小调用方模型；后续可把"哈希密钥"换成"签发方公钥+断言"而不改 `GateCheck` 契约 |

### 1.3 逐案要点

**A（静态 key + 固定 scope）—— 不选，理由具体如下**
- 凭据与 `api_key`（chat/audit 的 admin 级静态 key）是同一件，拿 gate 凭据就能调 `/v1/chat/completions`、读 `/v1/audit`（`router.rs:19-46`、`gov.rs:83`、`audit_api.rs:30,114`），违反最小权限。
- 现有静态 key 比对是普通 `==`（`identity.rs:47`，非常数时间），且静态 key 分支 `scope` 恒 `None`（`identity.rs:45-53`）；要上 gate 必须额外造"key→scope"映射，结果只是把"自报 scope"换成"配置写死 scope"，没有调用方身份、没有 `key_id`、没有吊销粒度。
- 轮换一件 key 同时打断 chat/audit；无过期。它省了几行代码，却把 SD-01 想收窄的爆炸半径放大。**A 可作 5 分钟本地 demo，不是可交付方案。**

**B1（Tuck 自签自验 HS256）—— 不选，需正面回答交接单三问**
- **谁签发**：只能是 Tuck 自己（`token::issue` 现仅测试调用，`token.rs:112-116`；无 CLI/HTTP 签发端），或运维用 Tuck 的 secret 离线签。无论哪种，签发边界未定义（谁有资格申请 token、有效期多久、如何交付），是实施前必须补的缺口。
- **谁持有密钥**：签发方与验签方持有同一份 `jwt_secret`（与 chat/audit JWT 共用，`main.rs:200-203`）。
- **验签方能否自行签发任意 sub/scope**：**能**。Tuck 既是验签方也是签发方，持 secret 者可造任意 `sub`/`scope`；`sub` 入审计只是"持 secret 者自述"，不是独立归因。这不是实现瑕疵，而是对称自签模型的本质。
- 其他缺口：`token::verify` 不校验 `iss`（`token.rs:69-98`）；轮换 `jwt_secret` 连带打断 chat/audit；无按调用方吊销。相对 C：为一个固定调用方引入 token 签发/过期/续签全链路，却换不到"验签方不能造假"的性质。

**B2（独立签发 / 非对称）—— 不选（当前），但记为演进终点**
- 唯一满足"Tuck 不能自行签发任意 sub/scope"的 JWT 方案；多调用方/跨组织时最干净。
- 代价：需要独立签发方（新组件/新进程或外部 IdP）与私钥 custody；Tuck 要新增非对称 JWT 验签（算法钉死、`kid` 选钥、`iss`/`aud`/`exp`/`nbf` 校验、拒 `jku/x5u`、token 长度上限），`token.rs` 现只有 HS256 手写实现（`token.rs:69-116`）。在只有单一本机调用方（Anaphase）的当下，这是为未来付全价。
- 若签发方暂由 Anaphase 侧/运维脚本充当，等于把信任根移到 Anaphase 宿主；若由 Tuck 充当，则退化成 B1。

**C（每调用方独立密钥表）—— 提案案，逐条对照最低安全要求**

| 最低安全要求 | 本契约如何满足 |
|---|---|
| 每调用方独立高熵密钥 | 每调用方（每 `key_id`）独立生成 32 字节 CSPRNG secret（base64url 43 字符）；凭据串 `<key_id>.<secret>`；禁止复用 `api_key`/人手字符串 |
| 只存不可逆哈希 | 配置只存 `key_sha256 = hex(SHA-256(secret))`；不存明文、不存可解密材料；防离线暴力靠 256-bit 熵（无需慢哈希/盐） |
| 常数时间比对 | 对 secret 做 SHA-256 后与 32 字节存储哈希用常数时间比较（复用/抽出 `token.rs:101-107` 的 `constant_time_eq` 定长版本）；未知 `key_id` 也执行一次伪比较，不早退泄漏存在性 |
| `key_id → principal → allowed_scopes` | 配置三元组；`key_id` 标识凭据版本（审计 `key_id`），`principal` 是稳定主体（审计 `sub`），`allowed_scopes` 是有效 scope 集合 |
| 密钥创建/轮换/吊销 | 创建：离线生成并写哈希；轮换：同 `principal` 双 `key_id` 并行后下线旧钥（不打断 chat/audit）；吊销：删条目/标 `revoked` 并重启（配置启动时加载一次，`main.rs:259-270`）；建议可选 `not_after` 到期拒用 |
| `scope` 不由请求体授权 | 有效 scope 只能取自 `allowed_scopes`；请求体 `scope` 只是不可信 `requested_scope`：为空取集合（单元素）；非空必须在集合内**选择**，否则 403 `insufficient_scope`；永不用它查表扩权 |
| 验签方不能签发 | Tuck 只持哈希，不能造出任意调用方凭据；运维配置权是根信任（与所有案相同） |

### 1.4 对 C 的对抗性审查（不因 lead 倾向而放宽）

1. **"自研认证轮子"风险**：确实新增一段凭据校验代码（解析 `<key_id>.<secret>`、哈希、常数时间比对、配置校验）。代码面须限死在一个小模块内，只用仓库已有 `sha2`/常数时间比较原语，不新增依赖、不发明加密算法；测试必须覆盖畸形输入、未知 `key_id`、过期、吊销、重复 `key_id`/重复哈希、弱格式哈希。
2. **一个 gateway 两套凭据概念**：C 与现有 `api_key`（静态）/`jwt_secret`（JWT，chat/audit 用）并存，若边界不写死会出现"配了 api_key 以为 gate 也有认证"或"静态 key 意外可过 gate"。契约硬规定：**gate 只认密钥表；`api_key`、`jwt_secret` 签发的 token 打 gate 一律 401**，并有测试 R8。长期若要单源，可另案把 chat/audit 也迁到 principal 模型（不在本单）。
3. **默认无过期**：泄露后有效至轮换。补偿：32 字节熵 + 单调用方 + 明确轮换演练；建议 v1 即支持可选 `not_after`（到期 401 `invalid_token`，`auth_reason=expired`），把它列为实施验收项。
4. **吊销/轮换需要重启**：配置启动时读一次且无热重载（`main.rs:259-270`）；单机本机部署可接受，但须在配置注释与运维说明写明"改配置后重启生效"，并测试"重启后旧 key 401"。
5. **运维配置即根信任**：能改 Tuck 配置的人可新增 principal。这与持有 `jwt_secret` 等价；C 不更差，但也不能宣称"运维无法冒充"。
6. **明文传输**：gate 目前是本机 HTTP（`http://127.0.0.1:<port>`，Anaphase `gate_url` 派生，`security_gate.rs:155-161`）。Bearer 在本机回环上可接受；若端点跨主机，必须 TLS——这是所有案（含 JWT）的共同前置，不属本单。
7. **配置文件别处仍有明文秘密**：`config.toml` 现有 `api_key`/`upstream_key` 是明文（`config.rs:373-377`、`config.rs:346-348`）；C 让 gate 凭据只以哈希出现，是改善而非彻底解决，原有明文秘密的债务不在本单。

### 1.5 提案与不选理由

**提案：C**（当前只有 Anaphase 这一固定调用方时）。理由：爆炸半径最小（单钥泄露只影响该 principal）、Tuck 不持可用凭据因而"验签方不能签发"、零新增依赖、不需要为单一调用方搭 token 签发/PKI；`key_id/principal/allowed_scopes` 模型可直接延伸到多调用方与未来 CallerVerify。
实施前置条件（缺一即不满足本提案）：① 每调用方独立 32 字节密钥、只存 SHA-256；② 常数时间比对；③ `allowed_scopes` 启动即校验、v1 每 key 单 scope（多值选择规则保留但默认拒绝歧义）；④ gate 只认密钥表（旧 `api_key`/JWT 打 gate 401）；⑤ 代码默认 `enforce=true`、缺配置启动失败；⑥ 审计字段齐全且不落任何凭据材料；⑦ 可选 `not_after` 过期字段纳入实现验收。
**不选 A**：凭据与 admin key 同物、无调用方可归因、非常数时间、爆炸半径最大。**不选 B1**：验签方可任意签发 `sub`/`scope`，缺生产签发入口与 `iss` 校验，为一个调用方造整套 token 生命周期不划算。**不选 B2（现在）**：唯一"验签方不能造假"的 JWT 路，但需要独立签发方与非对称验签新代码面，成本最高；当调用方 >1、跨主机/跨组织或 CallerVerify 落地时，从 C 的 `principal` 抽象升级到 B2 公钥验签不推翻 gate 契约。**复核触发条件**：出现第二个调用方、gate 端点跨主机、或需要无状态跨域委托时，重开本对照。

---

## 2. D2 · Tuck + Anaphase 两仓最小契约

> 本节以提案案 C 为主线写；A/B 的差异只在认证层（§1），§2 的状态语义、优先级、Anaphase 结果枚举与 5xx/超时映射对四案通用。

### 2.1 Tuck 侧状态语义与优先级（按序判定，不得跳层）

请求形状不变：`POST /v1/security/gate`，JSON `GateCheckIn{scope, job_id, index, tool, args_json, identity_labels}`（`Tuck/.../lib.rs:171-180`）。新增唯一输入要求：`Authorization: Bearer <credential>`。

| 序 | 层 | 条件 | HTTP | 响应头 / 体 | 审计 `auth_result` | 是否查 `AccessTable` | `observe_only` 是否生效 |
|---|---|---|---|---|---|---|---|
| 0 | 部署能力（兜底） | 构建/运行期无认证评估器（C 案应以编译伴随消除此组合；保留具名兜底） | **503** | `{"error":{"type":"gate_auth_unavailable","message":"…"}}` | `unavailable` | 否 | 否 |
| 1a | 认证 | 无 `Authorization`、非 Bearer、凭据为空 | **401** | `WWW-Authenticate: Bearer`；`{"error":{"type":"auth_missing","message":"missing bearer credential"}}` | `missing` | 否 | 否 |
| 1b | 认证 | 凭据畸形、未知 `key_id`、哈希不符、已吊销、已过期（B 案另含签名/`alg`/`iss`/`aud` 错） | **401** | `WWW-Authenticate: Bearer error="invalid_token", error_description="<短因>"`；`{"error":{"type":"invalid_token","message":"…"}}` | `invalid_token`（附 `auth_reason`） | 否 | 否 |
| 2 | scope 绑定 | 已认证；`requested_scope` 非空且 ∉ `allowed_scopes`；或 `requested_scope` 为空且 `allowed_scopes` 非单元素（0 个或 >1 个） | **403** | `WWW-Authenticate: Bearer error="insufficient_scope", scope="<空格分隔的 allowed_scopes>"`；`{"error":{"type":"insufficient_scope","message":"…"}}` | `insufficient_scope` | 否 | 否 |
| 3a | 表策略 | 已认证且 `effective_scope` 已绑定；表未装（`gate=none`，含未编 `access` 特性） | **200** | `GateResponseOut{decision:"reject", effect:"None", observe_only:false, reason:"gate=none — …"}`（现状不变，`lib.rs:222, 242-256`） | `ok` | 表不存在 | `false` |
| 3b | 表策略 | 同上；`admit(effective_scope, tool)` = Allow | **200** | `decision:"pass"` | `ok` | 是 | 不适用 |
| 3c | 表策略 | 同上；Deny（deny 规则或 `default_action`） | **200** | `decision:"reject"`，`observe_only` 透传表配置（true=只记录，Anaphase 记 `Observed`；false=拦） | `ok` | 是 | **是**（仅此层） |
| X | 过渡 opt-out（§3） | 服务端显式 `gate_auth_enforce=false` 且未到 `sunset` | 200（旧语义） | 现状响应，不要求凭据，`scope` 仍取请求体 | `opt_out` | 是 | 同现状 |

**边界说明（不能含混的三句话）**

- **401 只表示"没有建立身份"**，永不带 `observe_only`，永不查表；**403 只表示"身份已建立但主体不持有它请求承担的 scope"**，同样永不带 `observe_only`、不查表。
- **`AccessTable` 的 Allow/Deny 永远是 200 + `decision`**（含 `gate=none` 的 `reject`、`default_action=Deny` 的 `reject`、`observe_only=true` 的"照实报但只记录"）。不把表策略拒绝改写为 403：表判定带 `observe_only` 语义且是策略层事实，改成 403 会破坏 `Observed` 与现有 22 条 `access_test` 语义；403 只属于身份层的 scope 绑定。
- **`requested_scope`（请求体 `scope`）从不参与授权**；它只在两个地方被读：与 `allowed_scopes` 做成员判断（选择/拒绝），以及写进审计（限长清洗，§4.2）。

### 2.2 Anaphase 侧最小契约

`anaphase-helix/src/security.rs`（现 `GateVerdict` 五变体，`security.rs:82-109`）新增：

```rust
pub enum GateAuthFailureKind { Unauthenticated, InsufficientScope }
pub enum GateVerdict {
    Pass, Reject(String), HitlRequired(String), Observed(String), HardOverride,
    AuthFailure { kind: GateAuthFailureKind, reason: String }, // 401 / 403
    GateUnavailable(String),                                    // 5xx / 超时 / 传输 / 不可解析 / 未知 decision
}
```
`permits()` 仍只对 `Pass | HardOverride | Observed` 为真；新变体全部 false（fail-closed）。

`anaphase-helix/src/adapters/security_gate.rs` 的 `verdict_for(status, body)`（现 `:91-115`）与 `unreachable_verdict`（现 `:72-74`）映射表：

| Tuck 响应（状态 + 体） | Anaphase `GateVerdict` | `permits()` | 说明 |
|---|---|---|---|
| 200，`observe_only:true` | `Observed("decision\|effect\|reason")` | true | 现状保留（`:98`） |
| 200，`decision=pass` / `reject` / `hitl_required` / `hard_override` | `Pass` / `Reject(reason)` / `HitlRequired(reason)` / `HardOverride` | 见变体 | **`HitlRequired` 仅此一条来源**（显式 `hitl_required`） |
| 200，未知 `decision` 或 JSON 不可解析 | `GateUnavailable("security gate protocol error: …")` | false | 不再伪装成 `HitlRequired` |
| **401** | `AuthFailure{Unauthenticated, reason}` | false | `reason` 取响应体 `error.message`（截断）否则 `"HTTP 401"`；**不解析凭据** |
| **403** | `AuthFailure{InsufficientScope, reason}` | false | 同上 |
| 其它非 2xx（400/404/429/5xx…） | `GateUnavailable("security gate returned HTTP <status>")` | false | 基础设施/协议失败 |
| 传输错误 / 超时 / 请求序列化失败 | `GateUnavailable("security gate unreachable: …")` | false | 保留 `unreachable` 字样（现测试依赖，`security_gate_tests.rs:182-196`） |

`pipeline/mod.rs`（现 `:225-277`）：非放行分支按变体给具名阻塞原因并写既有 `LedgerRecord::blocked`（不新增账本字段）：`Reject`→`gate_reject: <reason>`；`HitlRequired`→`gate_hitl_required: <reason>`；`AuthFailure{Unauthenticated}`→`gate_auth_failed: <reason>`；`AuthFailure{InsufficientScope}`→`gate_insufficient_scope: <reason>`；`GateUnavailable`→`gate_unavailable: <reason>`；返回 `Err("blocked by security gate: …")` 保留前缀（现有测试断言该子串，`tests/security_gate.rs:119,196`）。

凭据传递（Anaphase 侧最小改）：`HttpSecurityGate` 持有可选 Bearer 凭据并写入请求头 `Authorization`；来源优先沿用现有 env 模式 `ANAPHASE_SECURITY_GATE_TOKEN`（与 `ANAPHASE_SECURITY_GATE_URL` 同处读取，`main.rs:1139-1148`）；如要加 `AnaphaseConfig` 字段需同步改 8 个文件的 15 处裸字面量（`src/health.rs`、`src/config.rs`、`src/model_routing.rs`、`src/governance_tests.rs`、`src/bind.rs`、`tests/pipeline_e2e.rs`、`tests/tentacle_live.rs`、`tests/mind_integration.rs`），列为可选项。凭据绝不入日志/事件/账本。

### 2.3 兼容性：不改协议/回包形状是否会破坏旧调用方

- **请求形状不变**（仍 `GateCheckIn` JSON）；但强制模式下**新增必需头** `Authorization`。按当前源码，gate 的已知调用方只有 Anaphase 的 `HttpSecurityGate`（不带任何头，`security_gate.rs:129-141`）。
- **200 回包形状不变**（`decision/effect/observe_only/reason` 四字段原义保留）；401/403/503 是新状态码，带标准 `WWW-Authenticate` 与 `{"error":{"type","message"}}` 错误体（与 `audit_api.rs:35,48` 既有错误信封同形）。
- **旧 Anaphase（`b4dea4c`）遇到 401/403**：`verdict_for` 把所有非 2xx 映为 `HitlRequired`（`:92-94`）→ 仍 **fail-closed 拦截**、不调 Tentacle，但类别被误标为"需人工"；不会静默放行，也不会被绕过。这是旧调用方唯一可接受的安全降级。
- **旧 Tuck gate 测试**必改（无头请求在新默认下得 401）：`tests/security_gate_test.rs` 4 条（`gate_endpoint_exists…`、`gate_reason_names…`、`installed_gate_names…`、`every_verdict_leaves_a_row…`，`:44-196`）。**必须保持绿色**：`tests/access_test.rs` 22 条、`tests/access_gate_test.rs` 8 条、`tests/governance_test.rs` 7 条、`tests/audit_query.rs` 5 条、`tests/proxy.rs` 4 条、`token.rs` 单测、`tuck-core`/`tuck-audit` 全部。Anaphase 必改：`security_gate_tests.rs:67-115` 两组"全映 HitlRequired"的断言；保留绿：`tests/security_gate.rs`（Mock gate 直接给 `Pass/Reject/HitlRequired`）、`tests/tuck_gate.rs`（dev-only 旧桥）、`security_gate_observe_tests.rs` 3 条。

### 2.4 两仓最小施工单（仅范围定义，本单不执行）

**Tuck（`Tuck/`）**

| # | 文件 / 符号 | 改动 | 依赖 |
|---|---|---|---|
| T1 | `crates/tuck-gateway/src/gate_auth.rs`（新模块） | C 案：`GateKey{key_id, principal, key_sha256, allowed_scopes, not_after?, revoked?}`、`compile()`（启动校验：id/principal/scope 字符集与长度、哈希 64 hex、重复 id/哈希拒绝、`allowed_scopes` 非空、v1 单 scope 规则）、`verify_bearer(header) -> AuthOutcome`（拆分、哈希、常数时间比较、未知 id 伪比较）、`bind_scope(principal, requested) -> Result<effective, InsufficientScope>`。**不放在 `policy+redact` 门控内**（现 `identity` 受该门控，`lib.rs:57-59`）；与 gate 路由同生共死 | — |
| T2 | `crates/tuck-gateway/src/lib.rs` | `GatewayConfig` 增 gate 认证配置字段（默认 `enforce=true`、空表）；`security_gate` handler 加 `HeaderMap`；按 §2.1 序判定，401/403 带 `WWW-Authenticate`；审计 payload 扩字段（§4）；`mount_security_gate_with` 传入该配置；`mount_security_gate` 默认空表+强制（库调用者不配凭据即 401，保持 fail-closed） | T1 |
| T3 | `crates/tuck-gateway/src/audit_api.rs` | `/v1/stats` 增加按 `auth_result` 的 gate 认证计数（含 `opt_out`），只读链、不改热路径 | T2 |
| T4 | `crates/tuck-core/src/config.rs` | `GatewayConfig` 增 `gate_auth_enforce`（`#[serde(default = "default_true")]`，仿 `:491-493`）、`gate_auth_opt_out_sunset: Option<String>`、`gate_auth_keys: Vec<GateKeyConfig>`；`validate()`（`:263-322`）校验结构：enforce=false 必须给未来日期的 sunset；enforce=true 且启用 gateway 时 `gate_auth_keys` 必须非空；密钥条目语义（字符集、64 hex、重复 id/哈希、`allowed_scopes` 非空与单值规则）由 T1 的 `compile()` 在启动时校验——`validate()` 与 `compile()` 任一失败即拒绝启动（tuck-core 不依赖 tuck-gateway，两层校验分工写死） | T1 |
| T5 | `crates/tuck/src/main.rs` | 装配 gate 认证配置传入 `mount_security_gate_with`（现 `:284-287`）；启动告警（enforce=false 时 `ERROR` 级固定标记 `GATE_AUTH_OPT_OUT` + sunset 日期）；运行期 opt-out 每请求 `WARN`；过 sunset 自动按 enforce 处理 | T2,T4 |
| T6 | `tests/security_gate_test.rs` + 新测试 | 重写 4 条旧测试（携带凭据）；新增 §2.5 矩阵 | T1-T5 |
| T7 | `config.example.toml` / README（实现单内） | 记录新配置、密钥生成与轮换步骤、凭据格式（只写方法不写真实密钥） | T4 |

**Anaphase（`anaphase-helix/`）**

| # | 文件 / 符号 | 改动 | 依赖 |
|---|---|---|---|
| A1 | `src/security.rs` | `GateVerdict` 增 `AuthFailure{kind, reason}`、`GateUnavailable(String)` + `GateAuthFailureKind`；`permits()` 不变义；测试补新变体 | — |
| A2 | `src/adapters/security_gate.rs` | `verdict_for` 新映射表（§2.2）；`unreachable_verdict` → `GateUnavailable` 保留 `unreachable` 字样；`HttpSecurityGate` 持可选 Bearer 并写入 `Authorization`；`GateTransport::post_json` 增凭据参数或等价 seam 供测试断言 | A1 |
| A3 | `src/main.rs`（`:1139-1148` 附近） | 读取 `ANAPHASE_SECURITY_GATE_TOKEN`（不落日志）注入 `HttpSecurityGate`；可选 `AnaphaseConfig` 字段（需改 15 处字面量，可后置） | A2 |
| A4 | `src/pipeline/mod.rs`（`:225-277`） | 非放行变体具名映射进 blocked 记录与 Err 文案（§2.2）；`HitlRequired` 仅来自显式 `hitl_required` | A1 |
| A5 | 测试 `src/adapters/security_gate_tests.rs`、`security_gate_observe_tests.rs`、`src/security.rs`、`tests/security_gate.rs` | 改旧断言 + 新增矩阵（§2.5） | A1-A4 |

**建议顺序与依赖**：Tuck：T1 → T4 → T2 → T5 → T3 → T6/T7。Anaphase：A1 → A2 → A3 → A4 → A5。跨仓：Anaphase 的 A1-A4 与 Tuck T1-T5 可并行；凭据生成和下发在 Tuck 上线前完成（§3.2）。

### 2.5 回归测试矩阵（最小集，两仓必写）

| # | 场景 | Tuck（`tuck-gateway`） | Anaphase（adapter/pipeline） |
|---|---|---|---|
| R1 | 无 `Authorization`，表已装（allow `anaphase/allow_me`），体 `scope=anaphase` | **401**，`WWW-Authenticate: Bearer`，体 `type=auth_missing`；审计行 `auth_result=missing`、`sub=null`、`key_id=null`；不查表 | 401 → `AuthFailure{Unauthenticated}`，`!permits`，blocked 记录，不调 Tentacle |
| R2 | 坏 key：未知 `key_id` / 错 secret / 畸形（无 `.`）/ 吊销 / 过期（`not_after`） | 401，`error="invalid_token"`，`auth_reason` 区分 `unknown_key_id`/`bad_secret`/`malformed`/`revoked`/`expired` | → `AuthFailure{Unauthenticated}`（不是 `HitlRequired`） |
| R3 | 旧凭据误用：`gateway.api_key` 静态 key 或 `jwt_secret` 签的 JWT 打 gate | 401 `invalid_token`（C 案：gate 只认密钥表） | 同上 |
| R4 | 有效凭据 + 体 `scope = allowed` + 表 allow | **200 `decision=pass`**（回归正向样本；原 `installed_gate_names…` 改写） | → `Pass`，调用到达 Tentacle |
| R5 | 有效凭据 + 体 `scope` 为集合外值 / 集合多值而体空 | **403**，`insufficient_scope`，`scope="…"`；不查表；审计 `requested_scope` 保留（限长） | → `AuthFailure{InsufficientScope}`，blocked |
| R6 | 有效凭据 + 体 `scope` 为空 + 单元素 allowed | 200，用 allowed 唯一值查表，`effective_scope` 写入审计 | → 按表结果 `Pass/Reject` |
| R7 | 观察态：`observe_only=true`，deny | 200 `reject`+`observe_only=true` | → `Observed`（permits）。**反例**：401/403 即使响应体被伪造 `observe_only:true` 也不得成 `Observed`（状态码优先） |
| R8 | 表未装：有效凭据 vs 无凭据 | 无凭据 → 401（认证先于表）；有效凭据 → 200 `gate=none reject` | 前者 `AuthFailure`，后者 `Reject`（`!permits`） |
| R9 | 审计：每次 401/403/200 都有 1 行；payload 含新字段、**不含**任何凭据串/secret/哈希；旧格式行仍可查 | 新测试 + `audit_query` 回归 | — |
| R10 | 5xx / 404 / 超时 / 不可解析 / 未知 decision | （服务端不产生 404/5xx：由既有路由缺失/故障模拟） | 全 → `GateUnavailable`，`!permits`，blocked 记录，不调 Tentacle；不再有 `HitlRequired` |
| R11 | 显式 `hitl_required` | — | 仅此 → `HitlRequired`（旧测试保持绿） |
| R12 | opt-out 过渡：显式 `gate_auth_enforce=false` + 未来 sunset | 无凭据仍 200 旧语义；审计 `auth_result=opt_out`；启动 ERROR 标记；`/v1/stats` 计数增加 | 旧路径 `Pass/Reject` 正常；处理逻辑不变 |
| R13 | opt-out 失效：缺 sunset / sunset 已过 / 请求头试图关认证 | 启动校验拒绝或运行中自动 enforce（过 sunset）；任何请求头都不能关认证（401） | — |
| R14 | 配置非法：重复 `key_id`、重复哈希、非 64 hex、空 `allowed_scopes`、非法字符/超长 | `validate()` 返回 `Validation` 错误，启动失败；告警具名 | — |
| R15 | 编译组合：`tuck-gateway` 无 feature / `--features access` / `--all-features`；`tuck --features gateway` | 均能编译且 gate 认证代码同在（无"路由在、认证代码不在"组合）；`cargo build -p tuck-gateway --no-default-features` 必绿 | — |
| R16 | 凭据传递（Anaphase） | — | `the_check_is_what_gets_sent` 增断言：配置 token 时发送 `Authorization: Bearer …`；无 token 时不发头；token 不进日志 |

---

## 3. D3 · Secure-by-default 迁移

### 3.1 默认与 opt-out 规则（写死在契约里）

1. **代码默认 `gateway.gate_auth_enforce = true`**（`#[serde(default = "default_true")]`，仿 `config.rs:491-493`）。没有任何"默认 `false`"的代码路径；库调用 `mount_security_gate*` 未配密钥表时默认也是强制 → 401。
2. **opt-out 只能是服务端显式配置**：`gate_auth_enforce = false` 且**必须**同时配 `gate_auth_opt_out_sunset = "YYYY-MM-DDThh:mm:ssZ"`（须晚于启动时刻）。任何请求头/查询参数/请求体都不能关认证，也不存在"请求方自报 opt-out"。
3. **醒目标记与可监控计数**：启动时 `ERROR` 日志含固定串 `GATE_AUTH_OPT_OUT enabled until <sunset>`；每个 opt-out 请求 `WARN` 含 `trace_id`/`job_id`；每行审计 `auth_result="opt_out"`（不落凭据）；`/v1/stats` 暴露按 `auth_result` 的计数（含 `opt_out`），可从防篡改链计数与告警。
4. **自动收口与移除节点**：运行中每请求检查 sunset，到期当刻起即使配置仍 `false` 也按 `enforce=true` 处理并 `ERROR` 一次（fail-closed 自恢复）；启动时 sunset 已过/非法则 `validate()` 直接报错拒绝启动（不允许静默常开）。**移除节点**：Anaphase 带凭据并正确处理 401/403 验收通过后的下一单删除 `gate_auth_enforce=false` 分支、`gate_auth_opt_out_sunset` 字段与全部 `opt_out` 代码路径（一次性开关，不作为长期模式）。`/v1/stats` 中 `opt_out` 计数 >0 应触发运维告警。

### 3.2 安全迁移顺序

**A 顺序（交接单原序，允许窗口期 opt-out）**
1. **凭据先备好**：运维离线生成 Anaphase 的 `<key_id>.<secret>`（32 字节 CSPRNG），把 `key_id/principal=anaphase/key_sha256/allowed_scopes=["anaphase"]` 写入 Tuck 配置；把凭据串下发到 Anaphase 宿主的 `ANAPHASE_SECURITY_GATE_TOKEN`（不进日志/不进仓库）；确认 Anaphase codex 的 `caller_scope` 与 `allowed_scopes` 一致（现缺省为 crate 名 `anaphase`，`pipeline/mod.rs:42,73`）。
2. **Tuck 发布默认强制**：新二进制上线即 `enforce=true`；此时旧 Anaphase 不带凭据 → gate 一律 401 → 旧 Anaphase 映成 `HitlRequired` 拦截全部工具调用（**fail-closed、可见故障，不静默放行**）。
3. **Anaphase 带凭据并正确处理 401/403**：`ANAPHASE_SECURITY_GATE_TOKEN` 生效，适配器发 `Authorization`，新枚举区分 `AuthFailure`/`GateUnavailable`/`HitlRequired`。若步骤 2→3 不能瞬时完成，运维**只能**在 Tuck 服务端显式设 `gate_auth_enforce=false` + 未来 sunset 作为窗口期例外（§3.1 全部告警/计数生效），到期自动回到强制。
4. **撤掉 opt-out**：确认 Anaphase 验收、`/v1/stats` 的 `opt_out` 归零、401/403 零异常后，下一单删除 opt-out 代码与配置字段。

**B 变体（更短窗口，推荐；由 Accountable 选）**
1. 凭据备好（同 A-1）；2. **先发 Anaphase** 带凭据头发送 + 新结果处理（旧 Tuck 忽略未知 `Authorization` 头，仍按现状 200 工作）；3. 再发 Tuck 默认强制——上线瞬间 Anaphase 已带凭据，无 401 窗口，**不需要 opt-out**；4. 若仍需窗口例外，同 A-3 规则。

**Anaphase 未完成前如何避免静默重开 SD-01**：默认强制 → 未完成前调用只会被 401/403 拦住（可见、可计数、fail-closed）；opt-out 不是"关掉 SD-01"，而是带到期时间、启动 ERROR、逐请求 WARN、审计计数、`opt_out` 告警与下一单删除义务的显式例外；到期自动恢复强制。不存在 "改回默认不认证" 的代码路径。

### 3.3 失败模式（全部具名 fail-closed）

| 失败模式 | 行为 | 具名/证据 | 是否可能静默放行 |
|---|---|---|---|
| 缺配置：`enforce=true` 且 `gate_auth_keys` 为空/非法 | 启动 `validate()` 报错拒绝启动（gateway 不服务） | `ConfigError::Validation("gate_auth_keys …")`；R14 | 否 |
| 缺配置：`enforce=false` 无 sunset / sunset 过期 | 启动拒绝或运行期自动强制 | R13、§3.1 | 否 |
| 旧密钥（legacy `api_key` 或旧 `key_id` 被删） | 401 `invalid_token`（`unknown_key_id`/`bad_secret`） | R2/R3 | 否 |
| 错签发方（仅 B 案） | `iss` 不匹配 → 401 `invalid_token`，`auth_reason=wrong_issuer` | B 校验清单 §4.4 | 否 |
| scope 不匹配 / 请求体自报更大 scope | 403 `insufficient_scope`；不查表 | R5 | 否 |
| 准入表未装 | 认证通过后 200 `gate=none reject`；未认证先 401 | R8、ADR-0008 | 否 |
| 构建无认证能力组合 | C 案让 gate 认证模块与 gate 路由编译伴随（不再受 `policy+redact` 门控）→ 组合不存在；若仍出现则 503 `gate_auth_unavailable` | R15、§2.1 序 0 | 否 |
| 表/审计装配失败 | 保持现有 fail-closed 语义不变（不属本契约改动） | 第 0 单 §2 B4/B7 | 否 |
| 到期边界瞬间（sunset/`not_after`） | 按已到期处理（拒绝/强制） | §3.1 | 否 |

---

## 4. D4 · 审计字段与遗留债务

### 4.1 `security_gate` 审计 payload 新增字段（只影响新行；`lib.rs:268-281` 现有字段保留）

| 字段 | 类型 | 何时写 | 内容与边界 |
|---|---|---|---|
| `http_status` | u16 | 每行 | 200 / 401 / 403 / 503 |
| `auth_result` | 枚举串 | 每行 | `ok` · `missing` · `invalid_token` · `insufficient_scope` · `opt_out` · `unavailable`（与响应 `error.type`/状态一一对应） |
| `auth_reason` | 串或 null | 401/503 | 细因：`unknown_key_id`·`bad_secret`·`malformed`·`revoked`·`expired`·`wrong_issuer`·`bad_alg`·`no_keys_configured`·`auth_not_compiled`（C 案常用的前几种） |
| `sub` | 串或 null | 认证成功后；401/403 为 `null` | 主体（C 案 = `principal`；B = `claims.sub`）。**无主体时绝不编造**（不写 `"system"`/`"anonymous"`） |
| `key_id` | 串或 null | 认证成功后；401/403 为 `null` | 凭据标识（C 案 = 条目 `key_id`；B2 = `kid`）。不是秘密，不入任何密钥片段 |
| `requested_scope` | 串或 null | 每行 | 请求体 `scope` 清洗后的值（§4.2）；不可信输入，只审计/检测 |
| `effective_scope` | 串或 null | 认证且 scope 绑定成功（200 行） | 实际用于 `admit` 的 scope；401/403 为 `null` |
| `trace_id` | 串 | 每行 | `"{job_id}#{index}"`（与 Anaphase ADR-0003 一致）；`job_id/index` 原字段保留 |
| `request_id` | 串 | 每行 | 服务端请求关联 id（若实现生成；无则等于 `trace_id`，不强制两套） |
| `decision` | 串 | 200 行保持 `pass`/`reject`；401/403 行写 `unauthenticated`/`insufficient_scope` | 与 HTTP `error.type` 同名（一物一名）；401/403 行 `effect=null`、`observe_only` 不写或 `null` |
| `opt_out_sunset` | 串或 null | `auth_result=opt_out` 行 | 该次例外声明的日落时间 |

**严禁**：任何原始密钥、Bearer 串、token、secret、`Authorization` 头原值、`key_sha256`、甚至凭据前缀/后四位，一律不入审计/日志/事件/Err 文案。凭据比对只发生在内存。

### 4.2 不可信输入边界

`requested_scope`、`job_id`、`index`、`tool`、`identity_labels` 全视为不可信：`requested_scope` 先按字节截断到 **≤128 字节**（UTF-8 边界截断），去除控制字符（保留 `[A-Za-z0-9._:/-]`，其它替换为 `?`），超长/含非法字符另记 `requested_scope_truncated=true`；`auth_reason` 等枚举由服务端生成，不回显客户端任意字符串。`requested_scope` 永不进入 `admit` 参数——`admit` 只接收绑定后的 `effective_scope`（测试 R5：请求体 `scope=other` 时表不被查询，且 `effective_scope=null`）。

### 4.3 兼容与回归要求

- **旧行不改写**：审计链 append-only；新字段只出现在新行；不重算、不迁移旧行（旧行哈希链原样）。`every_verdict_leaves_a_row_in_the_audit_chain`（`tests/security_gate_test.rs:153-196`）需保留对旧字段（`source=="security_gate"`、`job_id`、`decision`）的断言并新增新字段断言。
- **读者兼容**：`/v1/audit` 原样返回 payload；`/v1/stats` 对缺字段行按"无该字段"处理（`get()` 默认），不 panic；测试需带一条**旧格式 fixture 行**证明查询与统计仍工作。
- **回归测试**：R9 + 401 行无主体/无秘密断言 + 超长 `requested_scope`（如 10 KB）截断断言 + 新 schema 字段齐全断言 + 旧 fixture 兼容断言。

### 4.4 遗留债务

- **若选 C**：`token::verify`（`Tuck/crates/tuck-gateway/src/token.rs:69-98`）**不校验 `iss`**，而 `Claims.iss` 已存在（`token.rs:34`）。gate 不依赖它，但 `/v1/chat/completions`、`/v1/audit`、`/v1/stats` 的 JWT 通道仍依赖 → **债务留痕**：建议另立小单（加 `iss` 精确匹配 + 测试，不动其它 claim 语义），不在本实现单顺带改。
- **若选 B（B1/B2）**，验签必须满足完整校验清单：① 算法钉死单一允许值（B2 如 EdDSA/ES256，拒绝 `none`、拒绝 HS/RS 混用、拒绝 token 头声明之外的算法）；② 签名常数时间验证；③ `exp` 必填且强制，允许时钟偏移 ≤60 s；`nbf` 若存在则校验；④ `iss` 精确匹配预期签发方（必填）；⑤ `aud` 必填且包含 gate 受众标识；⑥ `sub` 非空、≤128 字符；`scope` 单值、字符集与长度受限；⑦ token 总长 ≤8 KB；⑧ B2 必带 `kid`、按 `kid` 从本地受信公钥集合选钥，未知 `kid` 拒绝，禁止 `jku`/`x5u`/`jwk` 内嵌钥与远端拉钥；⑨ 不提供 token 的重放缓存（靠短 `exp` 限制窗口）；⑩ 轮换/吊销=公钥集合增删 + 短 `exp`。

---

## 5. 未验证 / 限制 / 风险 / 不属于本单

- **未运行任何代码/测试**：本单是纯源码级契约与对照；所有行号已对当前 HEAD 抽样，但未编译验证提案中的类型/签名（如 `GateTransport::post_json` 签名改动属于实现设计，非已编译事实）。
- **未验证/未读取**：live Tuck/Anaphase 进程与端口、实际部署的 `config.toml`/`access_rules.json`、Anaphase 真实运行时是否已用 env 配 `tuck_endpoint`/gate、是否存在除 `anaphase-helix` 外的其它 gate 调用方。
- **限制**：本报告未改 SD-01 状态、未改上一单报告/证据、未动 README；审计字段与告警名是契约建议，实施单可微调命名但不得削弱语义（401/403、默认强制、不落凭据、旧行不改）。
- **风险**：(1) 强制模式上线而 Anaphase 未带凭据 → 工具调用被 401 拦（安全但业务中断，需按 §3.2 排期/例外）；(2) C 的第二套凭据概念若不做端点隔离测试易与 `api_key` 混淆（R3 必须守）；(3) 配置改动需重启才生效的轮换/吊销延迟；(4) 本机 HTTP 明文 Bearer 仅回环可接受，跨主机须 TLS（所有案）。
- **不属于本单**：改任何产品代码/测试/配置、实现身份门、改 SD 状态、CallerVerify 新协议、P3/`main` 拆分/`ci144 ↔ run_cycle`、新增 crate/依赖、修 `token::verify` 的 `iss` 债务（另立小单）、修既有测试或无关债务、重跑基线。
