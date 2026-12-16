# 提议：conversation 写方的最小接口（待 owner 签 · 2026-12-16）

> **已被取代（2026-12-17）**：owner 同意 A 后又引入 lodestone 对话方式；
> 只做 raw append/tail 的形态不再够用。见
> [`CONCLUSION-lodestone-conversation-2026-12-17.md`](CONCLUSION-lodestone-conversation-2026-12-17.md)。
> 本文件保留为提议历史，**不要照此直接开工**。

## 0. 现在缺什么（机器事实）

- owner 已确认写方 **A**：内容由 Mind 写，anaphase 只原样转运。
- 协议字段（`ConversationView`）已落；Cellrix 读取侧已通；anaphase 的字段是 opaque carrier。
- **Helix-Mind 目前没有 conversation 实体、没有写入路径、没有读取接口**
  （见 `Cellrix/docs/decisions/S4-conversation-into-protocol.md` 的 2026-12-13 实测）。
  ⇒ 所有快照的 `conversation` 仍是 `None`，屏上仍是 `[chat:unprojected]`。

**所以现在不是 UI 还缺一块，是水龙头还没接上。** 下面只提“水龙头怎么接”，
不改 Cellrix 的协议形状，不要求 Mind 用哪种内部存储。

## 1. 建议：A（最小 append + tail，走既有 gRPC 服务）

在**既有** HelixMind gRPC service 上只增两个方法（**不开新端口/新进程**）：

1. `ConversationAppend`：**一轮结束后**，anaphase 把这一轮的原始条目（用户原话、最终答复；
   可能还有系统条目）连同 `conversation_id` 交给 Mind。**Mind 负责**写、编号、窗口、
   保存与后续压缩；anaphase 不判定什么算对话，不写自己的镜像。
2. `ConversationTail`：anaphase 拼快照时按当前 `conversation_id` 取**尾窗**：
   `{ entries[seq, role, text], as_of_seq, has_more }`。拿到后**原样**放进
   `SemanticSnapshot.conversation`，不再增删。

- **conversation_id**：沿用既有血缘根（K15 A 的 `conversation_id`）——**不新造一个会话 id**；
  续接继承根。具体是读链拿根还是由调用方带，属于实现细节。
- **时序**：回合结束才 append（不是每个 token）；读只在拼快照时（可按需缓存）。
- **存储**：由 Mind 决定（WAL 事件 / append-only journal / 表都可以）。本提议不冻结内部形状；
  只要求 conversation 这一事实**在 Mind 内有唯一来源**。
- **兼容**：老生产者不提供字段 ⇒ `None` ⇒ 仍显示 `[chat:unprojected]`；不升 `SAP_VERSION`。

## 2. 明确不做（防止把桥又搬回身体）

- 不让 anaphase 从 session events 里拼 conversation；
- 不在 Cellrix 画本地镜像；不在 UI 里造“解释对话”；
- 不为了这个新增监听面；不复用旧 S1 桥；
- 不把模型自述当证据（与本条无关，但同一红线）。

## 3. 运行成本（JW-Zen 口径）

| 项 | 成本 | 判断 |
|---|---|---|
| 一轮一次 append（2 条左右） | 极少，非每 token | 值 |
| tail 读尾窗 | O(窗口)；不做全量复制 | 值 |
| Mind 内新存储/日志 | 一次性实现 + 长期维护 + 备份/恢复 | 这是真正的代价，需你签字 |
| 身体 tape 里已有消息 vs Mind 对话 | **对话事实可能暂时两份**（Tape 是行动日志，Mind 是记忆） | 需承认；后续要让 tape 消息降为“行动日志里的引用”，不拿它当对话事实源 |
| 新 RPC / proto 同步 | 两仓（Helix-Mind + anaphase vendored proto）、判据、行预算 | 一次性成本，可分批 |

## 4. 我需要你的一句话

- **A（推荐）**：同意我在既有 gRPC 面上新增 `ConversationAppend` + `ConversationTail`，
  由 Mind 写入并给出尾窗；anaphase 只送原始 turn、原样带字段。
- **B**：等 Helix-Mind 大改自己提供写方；我先继续做 serve 流式 / 证轨，不碰 Mind 存储。

不签时我只做 B 方向（不新造 Mind 存储，不假造 conversation 数据）。签了之后，
第一步只做**最小 append/tail + 重启可读**，再谈压缩、卡片、跨会话。

参考结构（只借形状，不抄名/文案/代码）：OpenAI Conversations 的长期会话对象、
A2A `contextId` 的多轮关联、AG-UI 的 snapshot+delta、DSH session projection 的 `asOfSeq` 水位。
