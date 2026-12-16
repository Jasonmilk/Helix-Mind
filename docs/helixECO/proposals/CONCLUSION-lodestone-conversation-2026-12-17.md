# 收敛结论 · Lodestone 对话方式 + conversation 写方（2026-12-17）

> **owner 原话（2026-12-17）**：aligned 允许 Helix 自己签，也允许人类再签；
> “甚至可以考虑类似用 calc 一样的方法，Anaphase-Helix 不是可以让 Helix 调用工具吗？
> 让 Helix 来调用工具完成确定性工作？”；并要求“整理一下，收敛我们的结论，让我们继续推进”。
>
> 本结论**取代** `PROPOSAL-conversation-writer-2026-12-16.md` 里“只做 raw append/tail”的形态。
> 写方 **A 仍然成立**：Mind 写内容，anaphase 原样转运；A 的落点扩为“记录 / 当前态”两条线。

## 1. 定下来的形状

1. **一次会话（一次经历）= 一张卡 = 一份 lodestone 文档。**
   话题和片都做文档里的根磁石（root lode）；关系用磁力线。
   暂不“一个话题一个文档”；只有跨会话的长期话题才拆文档，用跨文档链接 + `library`。
2. **三层分开，不互相冒充**：
   - **历史 / 证轨**：WAL 的时间锚 + time+DAG 边 + 哈希链；只增不改，可回放；
   - **当前态**：lodestone 文档；`lodes`/`lode`/`body` 走 L0/L1/L2；
   - **对话记录**：给眼睛、审阅、证轨看；现有 `SemanticSnapshot.conversation`（平铺 seq/role/text）可以继续做这层。
   **给模型的上下文只读“当前态”**；不读整段聊天，不读整张 time+DAG。
3. **片**：`## 思考` / `## 结论`；状态 `draft → converged → aligned`。
   阈值 = **被采纳的修改方案数**（不是消息数）；阈值到了只是“可以收敛”的**提示**，
   不是人的门。
4. **收敛 = 新片 + 指针前进**：新片是新 slug（不覆盖旧片）；旧片留作历史；
   指针、计数、署名放 **Mind 外层（WAL/事件）**，不放 lodestone 字段，不改 v2.0 协议。
5. **`aligned` 可由 Helix 自己签，人类可补签。**
   只有一个 `aligned` 状态；署名者、理由、依据记录在事件/WAL。
   **不做双签门槛**；“人类已复核”是可选见证，不是状态前提。
   项目规则、共享约定、不可逆外部动作的 owner 签是**另一轴**，不因此取消。
6. **确定性工作交给工具，像 calc / numbers。**
   Helix 决定：往哪片写什么、何时收敛、何时自签；工具执行：
   `add-lode` / `absorb` / `advance-status` / `compress` / 指针移动，校验合法性并留审计。
   工具执行器归 Mind（记忆层）；anaphase 只送工具调用、拿回执，仍不是写方。
   工具调用进入既有 `tool/call` / `tool/result` 事件，证轨可查；不新增端口/协议。

## 2. 这对手工原型的证据

原型（scratch，未改 lodestone 两仓）：
`临时资料存放/lodestone-prototype-2026-12-17/`

- 真实 `mddag` v2.0-draft `ops` 跑通：1 个前提 + 2 个话题 + 3 个片；两个被采纳的
  “修改方案”达到阈值 → 生成 `片a2… [converged]` 候选新片；**Helix 自签**
  `aligned` → `compress` → 指针移动到新片；旧片保留。
- 阶段校验均 0 诊断；CLI `check` 输出 `7 磁石, 无诊断`。
- 指针、签名放在 `out/pointers-*.json` / `out/signature.json`（`signer: "helix"`，
  `human_endorsement: null`）；**不在 lodestone 协议里**。
- 合成样本（不是 benchmark）：raw 628 字，`L0 + 片a L2` 191 字（30.4%），
  `L0 + 新片 L1 + L2` 283 字（45.1%）。
- time+DAG 玩具选择器：按时间窗 + `refs` 闭包能串事件，但会把另一个话题也串进来
  ⇒ **time+DAG 是历史/寻址层，不是上下文层；选择必须有 seed/边类型/深度范围**。

## 3. 对 A（conversation 写方）的修订

- 保留 **对话线**：`conversation` 平铺字段继续给人看（Cellrix 已落字段/读取侧）；不塞 lodestone 结构。
- 新增 **上下文线**：lodestone 当前态由 Mind 写、由工具执行确定性操作；供 Mind 的上下文装配。
- 二者共享会话身份/来源引用；**对话记录不喂脑子，lodestone 当前态才喂脑子**。
- anaphase 仍只送原始 turn（若需要对话记录）和原样带字段；它不做片/指针/状态决定。
- 实施顺序（下步）：先定 Mind 侧 `lodestone` 工具的最小契约与自签事件，
  再做“读 L0/L1/L2 → absorb → 阈值提示 → 新片 → 自签 → 指针”的最小闭环；
  **未做前不宣称 A 已完成**。

## 4. 仍未定（implementation detail，不由 owner 技术裁决）

- Mind 工具的具体 gRPC/函数签名、存储落点（WAL 事件或 append-only 文件）、
  指针 CAS、签名事件的字段名；
- 阈值默认值、自动提示机制（Helix 自驱/工具提示）、人类补签的 UI 形态；
- 跨会话拆话题文档的触发条件（等真实使用出现再定）。
