# L2 Claim / Source / Slot / Admission 契约 v0（Accepted）

> 状态：**Accepted — Accountable 签署 2026-12-21（原话「同意!」）**。下一步只写 formal grammar；不改现有 schema。
> 依据：ADR-0046（2026-12-21 Accepted）。
> 目标：先固定“知识长什么样”，再让确定性长上去。

## 0. 一句话

```
Claim = gloss（一句人话） + formal（主载荷） + symbols + scope + assumptions
        + sources + slots
```

公式是主载荷；gloss 是导航；wiki 详情只是 SourceRecord；所有下游使用许可由
ledger 的**当前有效证据结构**派生，不由 prose、声望或签字直接写成。

## 1. 对象

### SourceRecord（外部证据源）

```text
source_id
url
permanent_ref      oldid / revision / permalink（有则必填）
fetched_at
content_hash
excerpt            实际使用的段落/式子（不是整页拷贝）
source_class       primary | official | secondary | community | ...
license / attribution   （有则记）
```

- SourceRecord 是不可变的外部快照引用；页面改了写新记录，不覆盖旧记录。
- wiki 只在使用时抓取；不预拉、不镜像整个 wiki。
- SourceRecord 可以充当 root evidence（纸面晶体的基例），不要求再以“另一条晶体入边”启动。
- "公开可查"不是 "已核准"；来源等级/风险要求属于 slot 准入条件，不属于相态数值。

### SymbolDef（符号/量纲表）

```text
symbol            如 P / V / T
meaning           如 压强 / 体积 / 热力学温度
dimension         如 (M, L, T, Theta, N, I) = (1,-1,-2,0,0,0)
unit              SI 或受控单位，如 Pa / m^3 / K
registry_version
```

- 全库共享一个符号/量纲表版本；一个 claim 只能引用，不能在本 claim 内隐式重定义。
- 未登记符号 -> 具名 `SYMBOL_UNKNOWN`；不做最近似匹配。
- 量纲向量按二进制口径；数值换算/常数单位是独立问题，不混进向量。

### ClaimVersion（知识原子）

```text
claim_id           稳定身份，不随版本改
version            >= 1，append-only 版本
name               短名称（主显示名，必填，如「理想气体状态方程」）
aliases            [别名 ...]（检索/显示用，可为空；如「理想气体定律」「PV=nRT」）
language           必填（如 zh / en）
claim_kind         必填枚举：law | model | definition | observation | derived
gloss              一句话说明（可短；非事实源）
formal             { grammar_id, expression } 机器可读 canonical 形式
symbols            [symbol_id ...]（引用 SymbolDef）
scope              [scope_id ...]  适用域/条件，不属于 wiki 详情
assumptions        [assumption_id/proposition ...]
sources            [source_id ...]
authors            [HonorStamp ...] >= 1 ORIGINATOR + >= 1 REGISTRAR（签名有效）
slots              [SlotDef ...]  N = |slots| >= 1
retraction_condition  这条 claim 何时应撤回
supersedes         optional: 上一版本/被替代claim_id
```

- `gloss` 必须短而可检索；**不得把 scope/assumptions 藏进 gloss 或 wiki**。
- `formal` 是主载荷；`gloss` 不能当验证依据。
- 自然语言 -> formal 是一次翻译，必须作为一个独立提案走准入；不能由同一模型自证。
- 不能形式化的 claim 仍可在文字层存在，但标 `unformalized`，不给可检/可引用地位。
- #版本：改 formal/scope/assumptions/slots/N → 新 `version`；旧版与旧证据保留。
  新版本**不自动继承**旧 edge；旧 edge 必须按新 slot/scope 重新绑定并重新准入。

### 署名与验签（v0 / P2）

- `authors` 复用 `HonorStamp`，加必填 `contributor_role`（`originator / registrar / formalizer / contributor`）与 `public_key`（Ed25519，hex 或 `ed25519:` + hex）。
- 每条 L2 claim 至少：1 个 `ORIGINATOR`、1 个 `REGISTRAR`，且全部作者签名有效；`human` 的 `l0_hash` 必须为 null，`helix` 必须有非空 `l0_hash`。
- **人类 originator 留名**；Helix 建档/形式化/搬运记在对应角色。verifier 不放进 authors，仍记在 AdmissionEvent。
- 签名覆盖：`content_cid = sha256("helix-l2-claim-v1\0" || canonical_json(claim 的签名/`original_cid` 清空视图))`；signature 对 `"helix-l2-claim-signature-v1\0" || content_cid` 做 Ed25519。作者元数据（姓名/角色/类型/l0_hash/public_key）也在 content_cid 中，改一字节即失效。
- `HonorStamp.original_cid` 必须等于该 content_cid；签名与 `public_key` 必须能验证；不信任“自证的公钥”：由 `SignerDirectory` 绑定 Helix `l0_hash→public_key`（人类 v0 先以注册名字→public_key）。
- 新版本 `supersedes` 不得移除旧版本任何已签名作者；否则 `SUPERSEDED_AUTHOR_REMOVED`。
- 缺作者 → `REQUIRED_FIELD_EMPTY: authors`；缺角色/签名/公钥、冒名、key 不匹配、篡改内容、缺 originator/registrar 都具名拒绝。
- 实现：`crates/helix-mind-core/src/l2_claim.rs` 的 `validate_required`、`validate_authorship`、`SignerDirectory`、`ClaimLedger::add_claim`。

### 展示与搜索：渐进披露

- 搜索默认主行：**name · aliases · formal**，加一个不可省的 `use_class` 徽章（候选 / 仅带假设 / 可引用）；
- 主行旁必须带一行 scope 摘要；**scope、使用许可不是“详情”**，不能藏进折叠，否则名称+公式会被拿到不该用的范围里；
- 点击/展开再看：gloss、符号/量纲、assumptions、slots、supported/N、authors/HonorStamp、来源、历史版本、推导证书；
- 追溯源头：source URL / oldid / fetched_at / content_hash / excerpt；默认不展开全文；
- 搜索索引只收 name、aliases、formal 的符号/关键词、scope 标签；不把长 excerpt 当搜索正文；
- 人类贡献的 originator 署名应能在一级展开看见，不能被折叠成无名的 source 链接。

### 必填、空值与 `null`

- 必填标量字段缺失 / `null` / 只含空白 ⇒ **记录无效**，具名原因 `REQUIRED_FIELD_EMPTY` 或 `REQUIRED_FIELD_MISSING`；不得进入 ledger，不得成为可引用知识。
- **不用 `claim_id`、`gloss`、文件名或模型生成的名字回填 `name`**。找不到就是缺失，不是可展示的合法名字。
- `null` 只表示**可选字段确实无值**（如人类署名无 `l0_hash` 时为 null）；不是“必填项没给”的占位符。
- 集合字段仍须显式存在：`aliases` 可为 `[]`（别名本来可能没有）；`assumptions` 可为 `[]` 但必须明确是“无假设”；`scope`、`slots` 至少各一个，不能用空集表示“通用”。
- 搜索无匹配 ⇒ 返回空结果 / `null` 结果，不是一条“名为 null 的 claim”。
- 当前 v0 强制：非空 `claim_id/name/language/gloss/scope/slots`、合法 `claim_kind`、每 slot 有 id 和 requirement 且不重复、非空 `retraction_condition`、有效署名。

### Verifier 签名的 Withdraw（P5）
- `ClaimEvent::WithdrawSigned { edge_id, reason, verifier: HonorStamp }`；verifier role、L0/pubkey 目录同准入。
- 签名消息 = `"helix-l2-withdraw-v1\0" || edge_candidate_cid || 0 || reason || 0 || canonical_json(verifier 清空 signature/original_cid)`；`verifier.original_cid` 必须是该 edge cid。
- `withdraw_signed` 验证后写事件；`replay` 重验；`edge_is_withdrawn` 同时认无签名旧 Withdraw 与 WithdrawSigned。
- 无签名 Withdraw 仍是遗留/测试路径；签名撤回覆盖核心语义。

### Verifier 签名的 Admission v0（P5）
- `ClaimEvent::AdmitSigned { edge_id, verifier: HonorStamp }`；verifier 的 `contributor_role = verifier`，不占用 originator/registrar。
- `edge_candidate_cid = sha256("helix-l2-edge-v1\0" || canonical_json(EdgeCandidate))`。
- 签名消息 = `"helix-l2-admission-v1\0" || edge_candidate_cid || 0 || canonical_json(verifier 清空 signature/original_cid)`；`verifier.original_cid` 必须等于 edge_cid。
- `SignerDirectory.verify_admission` 验证签名、角色、类型、l0_hash（Helix必须有，Human无）以及“l0_hash/名字 → 公钥”的注册绑定。
- `ClaimLedger::admit_signed(edge_id, verifier)` 验证通过才写事件、才可能计入 covered slot；`replay` 同样重新验证。
- `ClaimEvent::Admit` 旧的无签名字段只保留给旧测试/遗留数据；正式准入应使用 `AdmitSigned`。

### 签名准入 RPC（P5）
- `L2VerifyDerivation` green 结果还带 `edge_candidate_json`：确定性 `EdgeCandidate`（edge_id/source_ref 由 target/slot/version/证书哈希生成）。
- `L2AdmitDerivation(edge_candidate_json, certificate_json, verifier_json)`：重新验证证书、当前 target version、edge id 未存在；再调用 `admit_signed` 验签；成功后才持久化 Edge + AdmitSigned 并返回 target_phase。
- `verifier_json` 是 `HonorStamp` JSON（role=verifier）。签名必须绑定 `edge_candidate_cid`；伪造/缺失/注册不匹配均拒。
- 这是目前唯一写 L2 claim ledger 的 gRPC；不提供作者改边/改相态。

### 推导验证 v0（P5 core）

- ledger 事件增 `Symbol(SymbolDef)`；`symbol_table()` 从事件重建；符号/量纲是唯一来源，不在请求里临时猜。
- RPC `L2VerifyDerivation`：输入 premises（claim_id/version/slot_id）、target_claim_id/target_slot_id、certificate_json。输出 `verdict=green|red`、`reason`、`used_premise_indices`、`used_premises`、`target_version`、`derivation_json`、`admitted=false`、**`proof_chain`**（人读链文本：来源名称/公式/系数/target）。GUI 静态验收预览：`docs/ui/l2-proof-chain.html`（预览，不是 Cellrix 集成）。
- 前提必须：当前版本一致、phase=Crystal、所引 slot covered；target 当前版本存在且 slot 存在；证书校验 `Σ q_i p_i = f`，保持 scope/量纲/别名语义。
- **只读**：不写 edge、不写相态；green 只是候选。错误 reason 具名（PREMISE_NOT_CRYSTAL / STALE_PREMISE_VERSION / TARGET_SLOT_NOT_FOUND / NO_DERIVATION 等）。

### 只读 gRPC v0（P4b）

- `HelixMind` 新增只读 `L2ClaimList(L2ClaimListRequest) → L2ClaimListResult`、`L2ClaimGet(L2ClaimGetRequest) → L2ClaimGetResult`。
- `L2ClaimSummary` 含 `name/aliases/formal_json/scope/assumptions/source_ids/phase/use_class/supported/total/originators/registrars/content_cid`。
- 默认 `include_non_citable=false`，只返回 `Citable`；`L2ClaimList.total` 为截断前命中数；`L2ClaimGet` 未命中为 `found=false`。
- 读时从 `<sqlite_stem>.claim_signers.json` 载入 `SignerDirectory`（缺失=空目录，读签名 claim 会 fail-closed）；随后 `load_ledger` 重新验链并重验签，不由 API 直接信任缓存 phase。
- 实现：`crates/helix-mind-api/src/claim_api.rs`、`server.rs`；`StorageEngine.claims` 持有同一 sqlite 文件的 `ClaimEventStore`。

### 只读投影 v0（P4a）

- `ClaimCard` 不是新事实源：`claim_id/version/name/aliases/gloss/formal/scope/assumptions/phase/use_class/supported/total/originators/registrars/content_cid`，全部由 ledger 折叠。
- `ClaimLedger::search_cards(query, include_non_citable, limit)`：查 name、aliases、gloss、scope、formal token；默认仅 `Citable`；候选/胶体需显式开启；无命中返回空列表。
- `claim_card(claim_id)` 返回该 card；`get_claim(claim_id)` 只给最新 ClaimVersion 只读引用，不暴露可写 phase。

### 持久化 v0（P3）

- 事件表 `claim_events(seq INTEGER PK, prev_hash TEXT, event_hash TEXT, event_json TEXT)`；表里没有 phase / supported / concentration 列。
- `event_hash = sha256(prev_hash + "\n" + event_json)`；第一条的 prev 为固定 `CLAIM_CHAIN_GENESIS`。任何旧 event_json 被改 → `CLAIM_EVENT_CHAIN_BROKEN`。
- 加载流程：验证 hash chain → 反序列化 `ClaimEvent` → `ClaimLedger::replay(events, SignerDirectory)` 重新验证每条 claim 的签名/角色/旧作者链 → 由 ledger 折叠 phase。
- SignerDirectory 不写进 claim_events；加载时必须由调用方提供可信目录（身份信任不在事件表里自证）。
- 当前实现：`crates/helix-mind-storage/src/l2_claim_store.rs`，`ClaimEventStore::{open,append,load_events,load_ledger}`。尚未接入 StorageEngine 启动/API。

### SlotDef

```text
slot_id            在本 claim 内稳定，重版本后不可复用为不同要求
requirement        该槽位需要的证据类型/来源等级/条件
```

- `N >= 1`；slot_id 唯一。
- N、slot_id 与 requirement 在该 claim version 创建时声明；变更 -> 新版本。
- `supported` = 被当前有效晶体边覆盖的**不同 slot_id 数**；同槽多条边只算一次。

### EvidenceEdge（唯一“支撑”真本）

```text
edge_id
target_claim_id + target_version
target_slot_id
source_kind        source_record | derivation | empirical
source_ref         对应的 source_id / derivation_id / L3 evidence id
scope_check        evidence scope ⊇ claim scope？ + 原始判定细节
admission_event_id
valid_from
withdrawn_at       optional（append-only撤回事件）
certificate        derivation 的证明证书/源约束回指；无则 null
```

有效边必须有具名准入事件。只允许 `admitted` 事件之后才被折叠；`admitted` 不由调用者
自己在 edge 上写 true 来生效。

有效边判据（缺一不成立）：

1. 有独立准入事件；
2. source 当前是 Crystal，且版本/内容仍有效；
3. scope/条件覆盖 claim 的 scope；
4. 引用可展开到 SourceRecord / L3 evidence；
5. 未撤回；
6. 不构成环（claim 版本图 / derivation 图）；
7. target_slot_id 属于该 claim 的 slots；
8. 同 slot 多源不重复计数；同一来源不得重复冒充多个槽位；
9. 证据类（source / derivation / empirical）符合该 slot 的 requirement。

Paper / empirical 是 Crystal 的证据子类，不是两个 phase。

### AdmissionEvent

```text
event_id, at
target: claim_id/version/slot 或 edge_id
candidate_refs: source/derivation candidate ids
verdict: admitted | rejected
reason / criteria_version
actor/authority: verifier / Control Plane / Accountable（按风险等级）
```

- 权威记录不可删；结果由 append-only 事件流重建。
- 治理签字不能直接写 `phase_state`；它只能决定一个证据候选是否获得准入。
- 右脑/左脑模型自身不能签发 admission；左脑产出 evidence/推导候选，独立验证者/Human 准入。

### DerivationRecord（推导候选）

```text
derivation_id
premises           [(claim_id, version, slot_id)...]（必须来自当前晶体）
target             (claim_id, version, slot_id)
grammar_id         algebra-v0 / ...
rule_id            rule set
certificate        证明/模型/证书，必须可展开
verdict            green | red | unsupported
reason             具名原因
admitted           false（直到 AdmissionEvent）
```

- 这里只记录候选；`derive()` 不写相态。
- 多项式代数以外（不等式、微分、分段、数值近似等）→ `unsupported` / `NONPOLYNOMIAL_SCOPE`；
  不能硬塞进 v0 判绿。
- 自证（target = 某前提本身、循环前提、重复源）必须被拒；至少两个独立晶体源才算推导。

### TopicCardView（视图）

```text
card_id, title, sections
sections[].claim_refs   每项带 claim_id/version/当前相态徽章/supported/N
```

- 只渲染 claim，不持有另一份事实；编辑卡片不改 claim、slot、edge。
- 当前相态徽章必须由 ledger 折叠；卡片文本不能把它“说明”成晶体。

## 2. 相态与许可（只读派生）

```text
Gas        pre-claim 感知/输入，不是 L2 claim
Liquid     0 个槽位被覆盖；或 unformalized
Colloid    Liquid ∧ 0 < supported < N ∧ 假设集/撤回条件/锚点为当前版本必需
Crystal    supported == N；paper 或 empirical 证据子类
```

- 实现里的 `phase_state` 暂保持 `Gas | Liquid | Crystal`；胶体 = Liquid 上的浓度标记 **不是第四个枚举**。
- 下游 `use_class` 必须另算：`candidate | assumption_only | citable`。
- `Crystal` 可引用仍须 scope/条件/版本匹配；`assumption_only` 使用时必须把 assumptions /
  retraction condition 带进上下文 envelope，丢失它们 ⇒ 红。
- 不使用 `supported/N` 作为概率或阈值；只展示为槽位完成度。
- 当前 L2 消费面 = 有支持、三件齐的 colloid + crystal；Gas / 无支持候选不进当前库。

## 3. 单源与重建

- 唯一写入事实源：claim versions + slot 定义 + source records + evidence edges +
  admission/withdraw events。其他（phase_state / concentration / 当前库 / 徽章）都是可重建投影。
- 投影必须可重放：同 history + 同 grammar/symbol registry 版本 ⇒ 同结果（逐字）。
- 任何手工可改的缓存 phase/coverage 字段 ⇒ 红；不能有与 ledger 并列的第二事实源。

## 4. 未决（实施前必须定）

- formal grammar v0 的语法与 canonical 序列化（要求至少：标量等式、量纲、变量/别名）；
- `assumption_id` / assumption proposition 是引用 claim 还是独立文字对象；
- admission authority 与风险分级（谁可以 paper 准入、谁可以 empirical 准入）；
- SourceRecord 的存储位置与授权；wiki/网页的 source_class 表由谁签；
- claim 与现有 Node/edge 表的映射与迁移（本 v0 不改现有冻结 schema）。

## 5. 下一步（签署后）

1. 用 3–5 条热力学/机械学公式做样例，检查 gloss 是否够短、符号/scope 是否足够；
2. 写 formal grammar v0（仅代数+量纲）：见 `docs/spec/l2-formal-grammar-v0.md`（DRAFT）；
3. 写纯函数 ledger fold / valid-edge / slot coverage 测试；
4. 再做 derivation checker；错误/假绿优先用反例覆盖。
