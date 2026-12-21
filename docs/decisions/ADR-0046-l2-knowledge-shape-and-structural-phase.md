# ADR-0046: L2 知识形状与结构相态（Accepted）

- **状态**: Accepted — Accountable 签署 2026-12-21（原话「同意!」）；实施按契约先行
- **日期**: 2026-12-21 (Asia/Shanghai)
- **签署**: Accountable（人类）于 2026-12-21 同意本 ADR；签署只授权先定契约/schema，不跳过实现前的测试门。
- **决策范围**: Helix-Mind L2 knowledge shape / 相态法；不修改现有 `phase_state` 枚举
- **关联**: `docs/VISION-COLLOID.md` §3–§5、`docs/VISION-DETAILS.md` §1–§2、
  `docs/PLAN-rightbrain-prefrontal-protocol.md`、2026-12-21 的 derivation-engine 外部参照原型
- **注意**: 外部参照原型 `runtime_fact = PENDING`；本轮不把其读数当仓内验收。
- **下一层契约**: `docs/spec/l2-claim-shape-v0.md`（DRAFT，待 Accountable 审）

## 问题

L2 目前有 `phase_state`/`concentration` 等字段，但没有定死“知识是什么形状、什么算一条证据、
谁能让一条 claim 变成可引用”。结果有三类危险：

1. 模型自证 / 来源声望 / 治理签字可以直接被读成事实；
2. 主题卡（Lodestone）的文字和 L2 claim 混成同一份事实；
3. “因为 A 所以 B”只有自然语言，没有可展开的推导链，无法定位哪一步放行错误。

## 决策

### D1：L2 的原子是 Claim；公式为主，解释为索引

一条 claim 以一个可检的命题为主体，字段至少包括：

```text
claim_id, version
gloss            一句人话，只负责索引；不是事实源
formal           canonical 机器可读形式（表达式 / 命题）
symbols          符号 -> 含义、量纲、单位；走同一份符号/量纲表
scope             适用域与边界条件（不是详情）
assumptions       模型假设
sources           SourceRecord 引用
slots             需要被证据覆盖的槽位（slot_id + 要求）
```

`gloss` 应短；展开背景、例子、历史走 SourceRecord/wiki 链接。
**scope / assumptions / symbols 不能塞进 wiki 详情**，它们是公式能否使用的边条件。
不是所有知识都适合形式化：不能形式化的 claim 标 `unformalized`，留在文字/液态，
不得获得“可检”或晶体待遇。

### D2：wiki 是来源，不是 L2 真理

外部来源冻结成 `SourceRecord`：

```text
permalink / oldid
fetched_at
content_hash
excerpt
source_class（primary / official / community / ...）
license / attribution
```

SourceRecord 是纸面晶体的**根证据**（root evidence），因此允许不使用“另一条晶体入边”来启动
递归。wiki 只在 claim 声明槽位而缺证据时按需抓取；不预拉、不镜像整库。
外部公开文本不自动等于 verified truth：来源等级和风险要求属于准入条件，不进入相态数值。

### D3：相态是结构的派生读面，不是独立可写字段

权威事实源是 claim versions、slot 定义、edge ledger 和 admission events。
`phase_state` / `concentration` / 覆盖数等只能从 ledger 确定性折叠 / 重建；
不能存在另一条直接改相态的写路径。当前枚举先保持：

```text
phase_state = Gas | Liquid | Crystal
```

不新增第四枚举。**胶体是 Liquid 上的结构标记，不是独立格子**；
下游使用许可另设派生读面（candidate / assumption_only / citable），不能只看 `phase_state`。

`Gas` 属于 perceive/input：不是 L2 claim 的公式输出；claim 的相态从 Liquid 开始计算。

### D4：相态由槽位覆盖数决定

每个 claim version 声明 slots，`N = |slots| >= 1`，slot 有稳定 `slot_id`。
`supported` 不是边条数，而是**被当前有效晶体边覆盖的不同槽位数**：

```text
supported == 0           -> Liquid
0 < supported < N        -> Liquid + colloid marker
supported == N           -> Crystal
```

同一槽多条边只计一次。一次证据“准入”必须走独立准入动作；`derive()` 只产
`admitted=false` 的候选，不写相态。

有效边至少满足：已准入、source 当前为晶体、scope/条件相容、可展开到源、未撤回、
不构成环、目标 slot 属于该 claim；重复源/重复边不得支撑不同槽位。
Paper / empirical 是 Crystal 的证据子类，不是不同相态；paper 的边同样可支撑。

N 与 slots 创建时声明；原地改 N / slots 必须开新 claim version，旧 null 保留；
新版本不自动继承旧边，旧边必须重新绑定/准入。

### D5：四种使用许可，而不是四枚标签

```text
Gas       感知/输入，不进 L2 claim
Liquid    候选/总结/假说：不能当依据引用
Colloid   带 assumptions 可试推：不能冒充引用
Crystal   可引用：仍须 scope/条件/版本匹配
```

许可必须在每次装配时被读取；如果相态算完只用于展示，即退化为标签。
使用胶体时若丢失 assumptions / retraction_condition，也属于错误（不能把它静默变成晶体）。

### D6：L2 当前库与主题卡

```text
L2 claim ledger   所有 claim、slot、edge、admission、撤回、版本（append-only）
L2 current        由 ledger 折叠出的当前 Liquid(有支持) / Crystal 消费面
Lodestone card    只读视图：引用 claim_id + 相态徽章 + supported/N；
                  不持有事实，不能改相态，也不是事实源
```

自然语言主题可保留为人类阅读面，但卡片编辑不是 L2 写入。

### D7：权限

- 右脑：可读 claim/徽章/snapshot；可召回、选择上下文、排程与优先级、提出变更候选；
  **不能补晶体边、不能改 N/slots、不能 commit 记忆、不能批准自己的提案**。
- 左脑：可产出证据、推导候选和模拟；不能自行把候选标成 admitted。
- 独立验证者 / Control Plane：只在完整校验后签发 admission event。
- 模型自证不产生证据；治理签字不能直接写相态，只能决定证据准入。

### D8：公式优先的最小形状

- 公式的 canonical 形式是机器可读主体；gloss 只是导航，wiki 只是来源；
- 符号/量纲/单位走单一表，禁止每 claim 私造同名冲突符号；
- 自然语言 -> formal 的翻译是可能出错的独立步骤，必须经独立准入；
- 推导内核（derivation checker）只作为后续实现：输入已声明 claim/槽位，输出
  candidate derivation edge + 证书；不在此 ADR 中实装。

## 拒绝的替代方案

- 以 `phase_state` 新增 `Colloid` 枚举：先与“胶体是液上标记”的既有裁定冲突；
- 以治理签字/来源声望直接决定相态：把轴偷渡回签字；
- 以 `supported/N` 阈值或概率升格：可信度冒充相态；
- 以边条数而非槽位覆盖数：重复边可造假支撑；
- 以主题卡/LLM 自证/日志语气当事实：第二事实源；
- 用全局固定阈值（如必须 3 条或 5 条）：魔法值；
- 将所有知识强制公式化或承诺通用物理推理：不可证伪/范围失控。

## 红线判据（后续实现必须能红）

- 相态读自可写缓存而不是 ledger ⇒ 红；
- 按边条数/重复源/不满足 scope/已撤回/不可展开的边来覆盖槽位 ⇒ 红；
- 右脑/左脑自己写 admitted、改 N、改相态 ⇒ 红；
- 未形式化的自然语言获得可引用/晶体许可 ⇒ 红；
- `supported/N` 参与升枚举或阈值决策 ⇒ 红；
- 主题卡编辑/撤回抹掉旧版本或成为第二事实源 ⇒ 红；
- 气体被当 L2 claim 或 claim 的公式输出被当 Gas ⇒ 红。

## 实现现状（2026-12-21 v0 pure core）

- `crates/helix-mind-core/src/l2_claim.rs`：claim/formal/AST、SymbolTable（alias+dimension）、
  certificate 验证（`check_derivation`）、append-only `ClaimLedger` + `phase()`。
- `cargo test -p helix-mind-core l2_claim`：5 passed（slot 覆盖/撤回/未形式化/证书/scope/量纲/算法错误具名）。
- 未接 SQLite / API / Anaphase；属纯函数参考实现，`runtime_fact` 仍以后续接入实测为准。

## 落地顺序

1. 本 ADR 先审 → Accountable 签署为 Accepted；
2. 再把 Claim / SourceRecord / slot / admission 的字段契约与 schema 写死；
3. 用少量热力学公式做样例，检查 gloss / 符号表 / scope 是否足够；
4. 然后建 derivation checker 与 ledger 折叠测试；
5. 未获签署前，不改 schema、不写代码、不下结论。
