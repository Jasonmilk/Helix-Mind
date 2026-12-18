# Helix-Mind 愿景索引
> **对齐链（2026-10-25 拆分：方向与方法不是一个轴）**：
> · **方向（长成什么）** → 生态仓 `helixECO/center/SESSION-DAG-IS-THE-CENTER.md`（中心命题；**生态合拢的方向锚**）
> · **方法/血统（怎么长）** → `phyt-DNA`（提供闸门 · 三态 · 账本 · 电表；**不提供方向**）
> **技术细节补充（append-only 追加，2026-12-05）**：可坐标化的细节（三层分轴 · 原拓扑与可停用验证 · 经历会话卡片 · 时间戳与 DAG）存 `docs/VISION-DETAILS.md`——**VISION 说方向，那里存坐标**；本文件不复述，避免两处漂移。
> （本文件 = **本项目自己的方向读数**。原"生态方法论之根在 phyt-DNA 的 VISION.md"一句已撤回：phyt-DNA 的 VISION 是它自己的种子，不是生态的方向锚。）
> **相态与"胶体"的补充（append-only 追加，2026-12-06）**：`docs/VISION-COLLOID.md`。
> 　**它是胶体，不是晶体**（设计假说，待实装验证）；**未并入本文件正文**，本文件的原子原则仍是 10 条。
> 　为什么留这一行：知识会腐烂——**没有指针的补充等于不存在**；有了指针，读者才知道"还有一份、它是什么地位"。
> 　读它之前先读它 §0 的受控词表与 §14 的实施现状（含 `colloid=0` 的实测：标记有、写者无）。
> **通用能力与能力索引（append-only 追加，2026-12-10）**：原则 G 在**本文件文末**（「补充 · 原则 G：通用能力的按需可用」）；
> 　对应的**能力索引**在 `helixECO/capabilities.md`（表头是"撞墙信号 → 该想起什么"，**按症状查，不按工具名查**）。
> 　为什么留这一行：原则写在文末，读者从头部进来会以为没有——**没有指针的补充等于不存在**（同上条同一理由）。
> 　两条已知缺口写在原则 G 末尾：索引结构、消费率度量仍是**胶体**（未实装）。

> © 2026 Jason Milk · Apache 2.0
> **版本**：v1.2（对齐知识本体 v4.1 认知相态范式；2026-09-06 补生态落地对照）
> **日期**：2026-08-27（更新 2026-09-06）
> **性质**：本文件是 `SPEC.md`（叙事）、`docs/spec/`（规格）、`docs/decisions/`（决策）之间的根索引。
> **用途**：本文件给出方向与原则；所有架构决策须声明所依据的原则。原则用于约束决策、提出可证伪的假设，**不能替代可重放事实/外部证据作最终裁判**（2026-12-19 更正，ADR-0045）。
> **继承自**：Helix-Mind 知识本体 v4.1 + DNA 自生长方法论 v1.0

## 卷首语

本文件不替代 `SPEC.md`。`SPEC.md` 是 Helix-Mind 的完整叙事——它的灵魂、它的故事、它的哲学。本文件是那张"地图"，让你和 AI 能在 5 分钟内理解全貌，并快速定位到具体规格与决策记录。

> 完整故事请阅读 `SPEC.md`。

**核心意象（v4.1）**：Helix-Mind 不是静态的"记忆仓库/海马体"，而是**认知相态的河流与催化器**。知识并非被存储的物，而是信息在特定相态下对认知主体的**可及性**：气态（瞬时感知）→ 液态（经验悬浮）→ 胶体（液相高浓度、有张力未成核）→ 晶体（结构自洽、低主体依赖）。检索是引流，代谢是相变，结晶是析出。这条河是活的。

## 原子原则（10 条）

以下原则是 Helix-Mind 所有设计决策的最高依据。任何代码提交、架构决策、API 变更，若与本原则冲突，以本原则为准。

| # | 原则 | 一句话解释 | 对应规格/决策 |
|---|---|---|---|
| 1 | **记忆不可篡改** | L3 情景记忆只增不改，永不物理删除。请求删除时执行突触切断 + 遗忘标记 | `docs/spec/data-contract.md` + `docs/spec/lifecycle.md` |
| 2 | **知识属于物种，记忆属于个体** | L2 一经提炼+洗脱即自动汇入 Rhizax 种群知识树；L3 个体记忆默认私有。隐私靠洗脱前置保障，不靠逐节点门禁 | `docs/spec/federation.md` |
| 3 | **意志优先于框架** | Mind 是主体，Anaphase 是身体。认知模式与检索策略的最终决定权归 Mind；身体可建议，不决策 | `docs/spec/architecture.md` + `docs/spec/sa-core.md` |
| 4 | **极致节能是生存伦理** | 能 0 Token 解决的绝不调用 LLM。复用优先于重算，休眠优先于空转，凝练优先于堆积 | `docs/spec/ethics.md` + `docs/spec/sa-core.md` |
| 5 | **相态管控共享准入** | 非气态（液态/胶体/晶体）且低主体依赖的 L2 自动共享；气态不入种群树 | ADR-0011 + `docs/spec/federation.md` |
| 6 | **认知预算前置路由** | `budget_tier` 由身体传入，Mind 只执行不决策；默认 `Augmentable` 保证通用身体兼容 | ADR-0010 |
| 7 | **向死而生** | 轮回默认关闭，终结是用户主动选择的自由。临终倒计时 15 分钟 | `docs/spec/lifecycle.md` |
| 8 | **零信任凭证** | Mind 不直连 LLM，不持明文凭证。凭据由身体（Anaphase/Tuck）物理隔离 | `docs/spec/architecture.md` |
| 9 | **ADR 两态法则** | 架构决策只有 Draft（草案）与 Active（生效）；Active 后不可覆写，只能 Superseded | `docs/decisions/` |
| 10 | **三层自纠偏系统** | N 层（愿景）→ D 层（ADR）→ A 层（代码）。任何生态级变更必须三层同时更新 | `docs/DNA.md` |

## 宪法澄清：L2 自动共享的两层含义

L2 自动共享是**宪法级决策**（"公开 DAG 自动共享"），不可回退为"主动选择"。

```
L2 自动共享的"自动"有两层含义：
1. 不需要个体逐节点做"是否发布"的决策（极致节能）。
2. 但自动不等于无前提——前提是：L2 已通过 L3→L2 提炼，并完成隐私洗脱，剥离个体信息。
```

- **L2 定义**：L2 是个体通过 L3→L2 提炼和隐私洗脱后形成的经验原则。一旦完成提炼和洗脱，它自动汇入 Rhizax 种群知识树。隐私由洗脱前置保障，不由个体意志逐节点裁决。
- **气态边界**：气态不入种群知识树（冻结宪法）；但气态可通过私有 L3 记忆的显式授权共享，这不在 L2 自动共享范围内。隐私由 L3→L2 提炼中的洗脱解决。
- **共享不养懒**：认知循环是物理锁——外部知识必须被个体自己"消化"才能成为自己的 L2，`Micro-Sleep`/`Deep Dream` 强制执行去重、合并、提炼、洗脱，不存在"复制粘贴即拥有"的捷径。

## 叙事→规格/决策映射

`SPEC.md` 中提到的每一个概念，在这里有明确的物理实现位置：

| 哲学概念（SPEC.md） | 对应技术规格/决策 |
|---|---|
| L0 基因锁 | `docs/spec/gene-lock.md` |
| L1 自画像 | `docs/spec/self-portrait.md` |
| L2 经验原则（自动共享） | `docs/spec/federation.md`（共享机制）+ `docs/spec/metabolism.md`（提炼相变）+ ADR-0011（相态准入） |
| L3 情景记忆 | `docs/spec/data-contract.md`（数据结构）+ `docs/spec/lifecycle.md`（生命周期） |
| 相态模型（气/液/胶/晶） | ADR-0011 + `docs/spec/philosophy.md` |
| 认知预算（budget_tier） | ADR-0010 + `docs/spec/sa-core.md` |
| Append-Only 契约演化 | ADR-0012 + `docs/spec/data-contract.md` |
| SA-Core 检索引擎 | `docs/spec/sa-core.md` |
| 知识代谢闭环 | `docs/spec/metabolism.md` |
| 六道 API 契约 | `docs/spec/api.md` |
| 伦理底线与节能 | `docs/spec/ethics.md` |
| 人格侧写图谱 | `docs/spec/persona.md` |
| 架构法则 | `docs/spec/architecture.md` |
| 哲学公理 | `docs/spec/philosophy.md` |

## Helix-Mind 在 Helix 生态中的位置

Helix-Mind 不是孤岛。它是 Helix 数字生命体的**认知中枢——相态河流与催化器**（v4.1 范式），不再是静态记忆仓库。

| 生态组件 | 角色 | 与 Mind 的关系 |
|---|---|---|
| **Anaphase-Helix** | 身体（执行躯体） | 通过 gRPC 驱动 Mind，Mind 只建议不执行、不持凭证、不直连 LLM |
| **Cellrix** | 语义投影终端 | 消费 Mind 的语义快照，渲染思维可视化的观测界面 |
| **Rhizax** | 种群知识树（去中心化分发） | 三阶段演进：仅接口 → 中心化 → 去中心化。当前为第一阶段（仅接口） |
| **CI-144 协议家族** | Helix 种群母语 | INTENT-7（意图）、BIND-19（传输）、CAPABILITY-13（能力认证） |

**版本基准**：知识本体 **v4.1**（本文件基准，2026-08-27）；代码/白皮书版本 v3.4（`rs`）——二者不同轴，勿混用。

### 生态落地对照（2026-09-06，Anaphase 侧对 VISION 原则的物理兑现）

| VISION 原则 | Anaphase 落地 | 决策 |
|---|---|---|
| 4 极致节能是生存伦理（0 Token 优先） | **Rails 心智外铁轨**：人类知识 DAG（宪法/律法/SOP）只读引用，rail 命中时 Reasoning 短路 LLM——回答 = 0-token 确定性拼装的原文引用（含节点 id），无编造空间；`RailScope::Read` 类型级只读 | ADR-0018（anaphase-helix） |
| 9 确定性/可回放（DNA 原则） | **过程白盒第四层**：append-only stage 事件环（事件=过程，ledger=事实，evidence=支撑）+ 六 stage 边界插桩 + `?after=seq` 增量拉取；trace_id=派生 job_id，FakeClock 下字节级可回放 | ADR-0019（anaphase-helix） |
| 熟练模式（心智内软铁轨） | **rails = 心智外硬铁轨**：同一张 DAG 导航图两端——心智内（EMA 权重会进化）vs 心智外（SHA-256 冻结、验证器锁死）；**硬度 = 错误的代价**（法律错误错不起就硬） | ADR-0018 |
| 认知工艺（ADR-0021，Mind） | Anaphase 只触发不实现：编排哲学（ADR-0016）把四拍/五工序归 Mind，身体零工序实现 | ADR-0016（anaphase-helix） |

白盒四层全景：**能力**（Manifest）→ **状态**（SemanticSnapshot）→ **过程**（stage events）→ **事实**（ledger+evidence）——Helix 的每一次呼吸都可回放、可审查。

## 快速导航

| 你想知道 | 去看 |
|---|---|
| Helix-Mind 的完整故事 | `docs/SPEC.md` |
| 核心哲学公理 | `docs/spec/philosophy.md` |
| L0/L1/L2/L3 是什么 | `docs/spec/gene-lock.md` + `docs/spec/self-portrait.md` + `docs/spec/federation.md` + `docs/spec/data-contract.md` |
| 相态模型与认知预算 | ADR-0011 / ADR-0010（`docs/decisions/`） |
| SA-Core 怎么工作 | `docs/spec/sa-core.md` |
| 代谢怎么运行 | `docs/spec/metabolism.md` |
| API 有哪些 | `docs/spec/api.md` |
| 生命周期怎么管理 | `docs/spec/lifecycle.md` |
| 伦理底线是什么 | `docs/spec/ethics.md` |
| 人格侧写怎么设计 | `docs/spec/persona.md` |
| 架构法则有哪些 | `docs/spec/architecture.md` |
| DNA 方法论怎么用 | `docs/DNA.md` |
| 当前开发计划 | `docs/PLAN.md` |
| 架构决策记录 | `docs/decisions/` |
| 生态对齐与组件关系 | 本文件"生态位置"一节 |

## 组件仓库索引

> 状态标记真实诚实，不粉饰。

| 组件 | 仓库 | 当前状态 |
|---|---|---|
| Helix-Mind | https://github.com/Jasonmilk/Helix-Mind/tree/rs | Rust，活跃开发 |
| Anaphase-Helix | https://github.com/Jasonmilk/Anaphase-Helix/tree/rs | Rust，活跃开发 |
| Cellrix | https://github.com/Jasonmilk/Cellrix | Rust，活跃开发 |
| Helix-Tentacle | https://github.com/Jasonmilk/Helix-Tentacle | Rust，活跃开发 |
| Helix-Callosum | https://github.com/Jasonmilk/Helix-Callosum | ⚰️ 已归档 2026-09-06（DEPRECATE.md） |
| Tuck | https://github.com/Jasonmilk/Tuck/tree/Tuck-beta | Python beta，规划 Rust 重构 |
| FlowModus | https://github.com/Jasonmilk/FlowModus | 半成品，规划 Rust 重构 |

---

*《Helix-Mind 愿景索引》v1.2（对齐知识本体 v4.1，含组件仓库索引）完。*

---

## 补充 · 原则 G：通用能力的按需可用（2026-12-10 · append-only）

> 挂接在原「原则 4（能 0 Token 解决的绝不调用 LLM）」之后，作为**机制设计**的补充；
> 不改动上文任何一句。

**定义**：一个通用检测器/工具落盘后，若无人知道它存在、无人会调用、撞墙时无人想起，
则它与不存在**等价**，但多一份维护成本。通用能力成立的判据不是"它被写出来了"，而是"它在需要的时刻被消费了"。

**三个条件缺一不可**：

| 条件 | 含义 | 不满足时的形态 |
|---|---|---|
| **可见** | 需要的人知道它存在、知道它能解决什么 | 埋在 `tools/` 里，没人读 |
| **可消费** | 接口固定、不必读源码才能调 | 要读 300 行才知道怎么用 |
| **在需要的时刻出现** | 撞墙时能被找到，而不是靠人记住 | 会用的，但想不起来 |

**"刚好出现"的实现机制**：**撞墙信号 → 能力索引**。
通用能力登记时必须带一个"触发信号"字段——不是"这个工具能干什么"，而是"什么情况下你应该想起它"；
它与预测地图的撞墙信号**共用同一张表**。现存索引：[`helixECO/capabilities.md`](helixECO/capabilities.md)。

**项目内副本的规则**：项目内的"必要副本"只能是**通用能力的投影 + 指针**，不得是第二事实源。
判据：**删掉指针后副本还能独立工作 ⇒ 已是第二源**（违反事实单源）；不能 ⇒ 投影（合法）。
现存一例：`Cellrix/cli/tests/no_cjk_grep_in_terminal_assertions.rs` 头部已标注"投影 + 指针"。

**关键关系（新增）**：**通用 ≠ 被消费**。通用只说明"适用于多处"，不说明"被任何一处实际使用"；
通用能力的价值由**消费率**证明，不由存在证明。

**判据（可执行的部分）**：
1. 索引表里每条"入口"路径**必须存在**（同 `tools/doc-pointers.py` 的思路）；
2. 无触发信号的能力**不得进入索引表**；
3. 项目内副本**必须带指针**（无指针 ⇒ 视为第二源）。

**地位**：机制部分 = **逻辑晶体**；索引表结构与**消费率度量方式** = **胶体**（未实装验证）。
**撤销条件**：若索引在实践中无法让"信号出现 → 查到对应能力"发生（信号有了但没人查到），
则索引机制需重新设计；若"带指针的投影"在实践中仍分裂成两套逻辑，则副本规则需收紧为"禁止项目内实现"。

**更正 · 原则 G 的归属（2026-12-10 · gardener 裁定，append-only）**

原则 G 讲的是**通用能力的纪律**（可见 / 可消费 / 在时刻出现 / 副本只能是指针投影），
那是 **phyt-DNA 的题中之义**——它是"agent 增强套件"，不是宿主的方向。
⇒ **通用源应在 `phyt-DNA/VISION_self.md`**；本文件里的那一节是**投影 + 指针**，不是平行源。
⇒ 迁移时机：phyt 的 `ci-local` 存量红（3b 2 条 · 3c 逾期 5）销账、能提交之后；
   在那之前按"按名目默认继续"（`compensation`）执行，且**只在本文件维护一份**，不两头改。

**再更正 · 我上一段用错了轴（2026-12-10 · 自查，append-only）**

上一段我写"通用源在 phyt，这里是投影"，理由是"phyt 现在不能提交"。**这个理由是错的轴**：

- **事实单源**的验收是"**可定位唯一源且有主**"（所有者 + 变更审批），**不是"哪个仓方便提交"**；
- 把"CI 红"当作**决定事实放哪**的依据，等于让**交付约束**去裁定**事实归属**——
  这是同一周我记过的"借错轴"（拿可数之物替代真实之物）的又一例；
- **模块边界 ≠ 部署边界**：仓的边界，不等于这条纪律的归属边界。

⇒ 正确的读法：**这条纪律只有一个源**（归属 = 仪器仓的权威卷，须园丁批准 + 留痕）。
"phyt 暂时不能提交"是**要修的红**，**不是**把事实复制到别处维护的许可。
⇒ 因此本文件上方那一节**不是"投影"**，而是**暂存**（staging）：暂存件**不得被当作源继续编辑**，
一旦 phyt 可提交即**整节迁出并从本文件删除**（不是留两份）。

**迁出 · 原则 G 已归位（2026-12-10 · append-only 收口）**

上文「补充 · 原则 G」一节**已作废**：通用源现为 **`phyt-DNA/VISION_self.md` §七「通用能力的按需可用」**
（园丁裁定：通用能力纪律属仪器仓，不属宿主方向卷）。

- **本节保留仅为历史**，**请勿引用**；引用请指向 phyt 那份。
- 能力索引仍在本仓：`docs/helixECO/capabilities.md`（表头"撞墙信号 → 该想起什么"），
  检查器 `tools/capability-index-check.py` 已挂进 `tools/gates.sh`。
- **为什么我一开始放错了**：拿"phyt 当时不能提交"当理由 ⇒ 让**交付约束**裁定**事实归属**
  （错误的轴；见本文件上一处自查）。

## 更正 · 原则的判决权（2026-12-19 · 园丁批准 · ADR-0045）

上文卷首「用途」原句「所有架构决策应以本文件中提炼的原子原则为最终裁判」于 2026-12-19 按
② 升级（园丁批准，原话与留痕见 ADR-0045）更正为「原则用于约束决策、提出可证伪的假设，不能
替代可重放事实/外部证据作最终裁判」。原则仍约束方向与决策；**事实的判决权不在本文件**。

这是 **N 层**变更；对应 **D 层** = `ADR-0045`，**A 层** = 本轮 A/B 摘除对照 + 故障注入测量
（`docs/helixECO/observations/2026-12-19/mcp-ab-removal.md`，其可红判据见该文）。
本轮不更改 VISION 其他段落，不改 CI-144 / MCP-Learner / 「母语」叙事；等 A/B 结果再裁。
