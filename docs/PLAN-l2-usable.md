# PLAN — L2 知识 “可用” 纵向切片（工程完成，待用户验收）

> 2026-12-21；依据 ADR-0046 / claim-shape v0 / formal grammar v0。用户已授权一并推进；不再逐项等签字。
> 目标不是“存了一堆 claim”，而是：Helix 能查到、带许可读进上下文、能用证书验证一句“因为 A 所以 B”，
> UI 能展开来源/作者/证明，撤回能让它掉级。

## 当前状态

- 已做：纯 Rust `l2_claim`（AST、量纲、alias、证书校验、ledger phase）
- 已做：Claim 名称/别名、必填门与 null 政策、渐进披露规则
- 已做：署名与 HonorStamp（Ed25519、角色、L0→公钥目录、旧作者保留；`l2_claim` 8 tests）
- 已做：P3 持久化核心（`ClaimEventStore`、hash chain、replay）；storage 2 tests
- 已做：P4a 只读 `ClaimCard` 投影 + 按 name/aliases/formal token 的确定性搜索；默认只回 Citable
- 已做：P3 接进 StorageEngine 启动；P4 只读 gRPC `L2ClaimList`/`L2ClaimGet`（签名 sidecar 信任目录）
- 已做：Anaphase Citable L2 claim 注入（GrpcMindAdapter → MemoryRetrieval → reasoning prompt；355 lib + 18 integration tests）
- 已做：P5 推导验证核心 + `proof_chain`；Anaphase 将 chain 通过既有 TextMessageContent 流写到聊天正文（非专用 widget）
- 已做：Anaphase `verify_derivation` builtin → L2VerifyDerivation RPC；355 lib + 19 integration 
- 已做：真实中文维基 oldid=88221924 SourceRecord → 已签名 claim → Citable 搜索/Get 端到端测试；fixture 见 `docs/spec/l2-wiki-source-fixture.md`
- 已做：verifier 签名 Admission core（AdmitSigned/admit_signed、edge cid 绑定、签名目录）
- 已做：L2AdmitDerivation RPC（verifier 签名＋重验证书＋持久化）；`edge_candidate_json`
- 已做：withdraw 事件签名（WithdrawSigned / withdraw_signed）
- 待用户验收：真实 LLM 全链路；后续增强：独立 proof 卡/专用 widget、语言标签与 claim_kind

## 工作流（按顺序，不双写事实源）

### P1 — 形状与必填门（本阶段）
- [x] `name`/`aliases` 加入 ClaimVersion；主行按渐进披露
- [x] 缺必填 / 空字符串 / null 不得入账；无 claim_id/gloss 回退
- [x] 测试：无名字、空 scope、无撤回条件、JSON 缺 name 都红
- [x] 已补：语言标签（zh/en）与 `claim_kind`（law/model/definition/observation/derived）
- 出口：`cargo test -p helix-mind-core l2_claim` 全绿（当前 12）

### P2 — 署名与 HONOR（core done）
- [x] 复用 HonorStamp，加 `contributor_role`：ORIGINATOR / REGISTRAR / FORMALIZER / CONTRIBUTOR
- [x] 人类 originator 留名；Helix 建档/形式化/搬运也署名
- [x] L0 hash 认身份；Ed25519 验签；content_cid + 域分离；SignerDirectory L0→public key
- [x] 无有效签名不入账；新版本不得抹掉旧作者
- [x] admission verifier 签名（AdmitSigned，role=verifier，L0/名字→公钥目录）；人类稳定账户 id 仍是后续迁移
- 出口：`l2_claim` 12 tests 全绿

### P3 — 持久化（core done）
- [x] `claim_events(seq, prev_hash, event_hash, event_json)`；append-only；hash chain `sha256(prev_hash + "\n" + event_json)`
- [x] `ClaimLedger::replay` 重放并重新验签；不存 phase/coverage；不修改 `Node.phase_state`
- [x] 测试：重开同 phase；重复 admit 不改 phase；篡改 event_json → `CLAIM_EVENT_CHAIN_BROKEN`
- [x] 接进 StorageEngine/启动路径：`StorageEngine.claims` 打开同一 sqlite 文件并初始化 `claim_events`
- [x] admission 事件签名（AdmitSigned）+ withdraw 事件签名（WithdrawSigned）
- 出口：storage `18 + 22` tests 全绿（本轮）

### P4 — 只读 API + 注入
- [x] core 只读投影 `ClaimCard`；`ClaimLedger::search_cards` 搜索 name/aliases/gloss/scope/formula token
- [x] 默认仅返回 `Citable`；候选/胶体需显式 `include_non_citable=true`；无命中返回 `[]`
- [x] Mind gRPC：L2ClaimList / L2ClaimGet（新方法，非破坏）；`*.claim_signers.json` 提供 SignerDirectory，读时重验签
- [x] Anaphase：默认只拉 Citable（L2ClaimList include_non_citable=false）；带 name/aliases/formal/scope/use_class/originator；未接入胶体
- [x] Anaphase prompt 注入带 use_class/scope；source/详情不注入，按需追溯
- 出口：API + Anaphase 注入路径已通（Citable/预算/渐进披露）；真实 LLM 全链路待用户验收

### P5 — 推导工具与 UI
- [x] core `verify_derivation(premises, target, certificate)` → GREEN/RED + used + 具名 reason
- [x] 只读 gRPC `L2VerifyDerivation`；始终 `admitted=false`；不写 edge/phase；前提须 Crystal、slot covered
- [x] 符号表存入 ledger（Symbol events）；证书校验读同一符号表
- [x] Anaphase `verify_derivation` builtin（read-only；green → admitted=false；未写 edge/phase）
- [x] verifier 签名的 Admission 后计入 slot（core admit_signed + L2AdmitDerivation RPC）
- [x] `proof_chain` 人读链文本 + 静态渐进披露验收预览 `docs/ui/l2-proof-chain.html`
- [x] Anaphase 在 verify_derivation 后把 Mind `proof_chain` 作为 TextMessageContent 发入既有聊天流（带 `admitted=false` 标签）；无专用 widget
- 出口：C1+C3→Q=ΔU+PΔV 判绿；撤回 C3 后 target 掉级且不可引用

### P6 — 端到端验收
- [x] 从 wiki 冻结 SourceRecord（oldid=88221924 / content_hash / excerpt / source_class=community-secondary）
- [x] 该 SourceRecord 支撑一个签名 claim，Citable 搜索 + Get 可见
- [x] 端到端：verify green → 显式独立 admit → target Crystal（可检索）→ withdraw 前提 → target Liquid（不再 Citable）
- [x] UI：Cellrix 独立可折叠 Proof 块（复用 TextMessageContent 的 l2-proof# 消息）；另有静态预览
- [x] 签名 Admission RPC `L2AdmitDerivation` + withdraw 签名 `WithdrawSigned`
2. 建 C1/C3；重启仍在；出现于相关对话
3. “因为 A 所以 B” 展开可核验证书
4. withdraw 一条前提 ⇒ 下游客体回到 Liquid；不可冒充引用
5. 缺 name/作者/签名/scope ⇒ 不能入账；不能显示为合法知识

## 不做

- 不预灌 wiki、不把主题卡当事实源、不让右脑补边/改相态；
- 不把 `supported/N` 当概率阈值；不新增 Colloid 枚举；
- v2 协议在用户验收本切片后另行开始。
