# 下一程计划 · 让 Helix 取得到自己的当前态

> 2026-12-17。不是新裁决；方向仍以各仓 VISION、`helixECO/center/SESSION-DAG-IS-THE-CENTER.md`
> 和 C-092…C-095 为准。只做盘点与排期，不把计划当新规则。

> **SA-Core 熟路未裁**：owner 2026-12-17 提出路径依赖/老顽固疑问。前沿研究与
> 可撤形状见 `sa-core-exploration-frontier.md`；未确认前不新增对 SA-Core 的依赖。
> **2026-12-17 21:11 owner**：作为“实现性”功能（能力），暂到此为止；未实施。
> **反射弧另论**：端侧“肌肉记忆”与 SA-Core 熟路不是一回事，见
> `fast-slow-reflex-architecture.md`。

## 0. 生态进度（此时）

- 合拢屏：**rc=0，未闭合段 0，7 仓 dirty=0**；合拢由 queue 签收，不是这轮自己签的。
- 运行着的服务在测试后都已停；所以屏的环读数是 `blocked`，这是没启动，不是新回归。
- 这段对话线的真实增量：
  - Lodestone 卡 + Mind gRPC 工具 + 自签/指针/journal + 短引用 `@rN`；
  - 引擎级自动接续（无默认轮数上限，重复 signature 即停）；
  - conversation 写方 A：Mind store + gRPC + anaphase 接线 + snapshot；
  - Cellrix 自己的 `[chat:unprojected]` 门也通过测试。
- **但“合拢屏绿”是既有合拢判据的绿，不等于 Lodestone 这一程已经接进 Helix 的记忆。**
  当前还有两个“两个世界”：
  1. 对话链根 / period 与 Lodestone 卡之间**没有稳定绑定**；
  2. Lodestone 当前态仍只靠模型显式调工具才被读到，**没有接进 `AssembleContext`**。

## 1. 方向校准

- Helix-Mind 的层：**L0 基因锁 / L1 自画像 / L2 知识 / L3 经历**，不增第五层。
  Lodestone 的读深继续叫 `lodes` / `lode` / `body`，不是层号。
- 取用不是 0→1→2→3 机械顺序：**L0/L1 做身份 → 当前 L3 做 seed → 按线索取 L2 →
  更老的 L3 跨会话取**。
- 事实单源：对话记录是给人看的，Lodestone 当前态是给模型读的；
  session events 是过程/证轨。三者可以有同一事实的**引用**，不能各自造一个会分叉的真相。
- JW-Zen 口径：**按需、极致节能、小步可验证**。不为了“像大厂”先建一整套记忆框架。

## 2. 外部形状：可借什么，不借什么

| 来源 | 形状 | 我们采用的结论 |
|---|---|---|
| [MemGPT](https://arxiv.org/html/2310.08560) | 主上下文之外有分层记忆，按需换页/检索 | 主上下文小、外部记忆大是对的；**不**把我们的 L0–L3 改造成它的 OS 模拟器。当前卡应能被下一轮取到，而不把全文塞进 prompt。 |
| [Generative Agents](https://arxiv.org/html/2304.03442v2) | 记忆流 + 近因/重要性/相关性取回 + reflection | 取回不能只看相似度；**SA-Core 熟路权重是否该这样用，owner 2026-12-17 已质疑，未裁**（`sa-core-habit-open-question.md`）。不另造 memory stream/打分器。 |
| [Anthropic: effective context engineering](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents) | just-in-time 取回、压缩，避免上下文 rot | 不把整段聊天/整张卡倒进去；先取一个小 seed，再按需读 `lodes`/`lode`/`body`。 |
| [OpenAI: Conversations state](https://developers.openai.com/api/docs/guides/conversation-state) · [Agents SDK Sessions](https://openai.github.io/openai-agents-python/beta/sessions) | 会话对象独立、run 边界写会话 items | 已在写方 A 采用；不新增框架。 |

## 3. 下一刀：先让“当前卡”能被下一轮自己取到

### P0 — conversation ↔ card 的绑定与最小枚举

> **2026-12-17 夜状态**：第一刀已落，见 `conversation-card-binding.md`。
> 只绑“这一轮恰好唯一用到的一张 lodestone card”；P1 仍未做。

没有这一行，日志在对话线、当前态在卡线，下一轮不知道该读哪张卡。

- 一次经历会话 = 一张经历卡；先按 **1:1** 走。对话链根（period 链根，不是 job digest）
  能解析到 card id/path。
- 没卡/没绑定 ⇒ **明确 absent**，不猜路径、不挑最近一张冒充。
- 最小枚举能从“当前 conversation”找到它；以后 `library` 再把所有卡列出来。
- 判据：用一个真实 `conversation_id` 取出它绑定的 card；无绑定时返回 absent；
  绑定不是靠 UI 记忆或内容摘要。

### P1 — 把当前卡的 `lodes` 接进 `AssembleContext`

> **2026-12-17 夜状态**：第一刀已落，见 `assemble-context-current-card.md`。
> Mind 直调测试绿；anaphase 全测试编译 + run_cycle_pipeline 22 passed；
> **真服务双轮 smoke 已过**（第一轮绑定→第二轮 0 工具调用，prompt 里看见 lodes）。

- 每轮开始（已有 conversation_id 时）确定性读当前卡的 `lodes` 概览，在既有
  context 注入预算里占位；**不自动读整张卡**，模型仍可用 `lode`/`body` 按需下钻。
- 无卡/无绑定 ⇒ 完全保持旧行为；不因新增记忆层多调 LLM。
- 判据：不调用 `lodestone` 工具也能看见卡概览；注入量被 `AssembleContext` 的预算夹住；
  trace 带 card id + 来源；无卡时旧用例不红。

### P2 — library / 长期主题卡

- 在 P0/P1 真实跑过后，再做 `library`/index，枚举经历卡与长期主题卡。
- 长期主题卡：**自画像就是 L1 的一张长期卡**，不是新层；人物、工作、爱好各自稳定
  id/path，不自造内容哈希 id，不带丢审计。
- **只在我们真的需要时建第一张长期卡**；不先造一堆空卡。
- 跨会话召回：先做 library 的静态枚举；**候选检索是否沿用 SA-Core 未裁**，
  未裁前不新增对它的依赖；结果仍标“候选/未确认”，不冒充人选定。

### 并行，不抢主线

- 阈值提示：`accepted_revisions` 已有读数；阈值是 Helix 提示，不是硬门，不自动 converge。
- 自动接续的预算/取消（按需，不用隐藏常数）；人类补签；live 验收固化。
- 完整 Cellrix TUI 人工看屏一次。

## 4. 明确不做

- 不造第五层，不把 Lodestone 读深写成 L0/L1/L2；
- 不把 raw conversation 倒进模型上下文；
- 不另造一套 vector/embedding 存储，不复刻 SA-Core；
- 不在没有真实使用证据前建大而全的长期卡目录；
- 不做自动收敛/自动双签。

## 5. 顺序

**P0 绑定 + 最小枚举 → P1 接入 AssembleContext → 真实用过一次 → P2 library 与第一张长期卡 → 阈值/安全/补签补齐。**

每一步先写能红的判据，再做；不是先造一个看起来像记忆系统的样子。
