# 写方 A：大厂形状对照（2026-12-17）

> Owner：多学习大厂的形状，少闭门造车；大厂不够优雅时再看研究。
> 这里只记**可采用的形状**。这不是新裁决，A 的方向仍按 C-092 / 结论。
> 后续：Mind 半段见 `conversation-writer-mind-slice.md`；anaphase 接线见
> `conversation-writer-anaphase-wiring.md`。真 UI 验证仍待做。

## 可借的四个形状

1. **会话是独立对象，不是 run 的副产品。**
   OpenAI 的 Conversation State 把会话和 items 作为独立对象保存，让下一轮能继承上下文
   （[Conversation state](https://developers.openai.com/api/docs/guides/conversation-state)）。
   ⇒ 对话 id 应是稳定根（我们的既有 period 链根），不是 `job_id`（它是内容摘要，
   不同对话可能撞同一个 job id）。
2. **在 run 边界读写，不 token 级写。**
   Agents SDK Sessions 在 run 前取已存 items、run 后写回，应用不必自己搬
   `.to_input_list()`（[Sessions](https://openai.github.io/openai-agents-python/beta/sessions)）。
   ⇒ anaphase 只在**一轮结束时**把用户原话与最终答复交给 Mind；Mind 写、编号、裁窗。
3. **状态按 thread / checkpoint 持久化，可恢复，不靠 UI 记忆。**
   LangGraph 的 checkpointer 用 `thread_id` 持久化状态，用于容错与恢复
   （[Checkpointers](https://docs.langchain.com/oss/python/langgraph/checkpointers)）。
   ⇒ 对话条目要有单调 seq；存事实，不存“渲染结果”。UI 不在本地拼对话。
4. **读侧拿有界窗口，不每次复制全部历史。**
   LangGraph 的短期记忆是 thread 级持久化（[Add memory](https://docs.langchain.com/oss/python/langgraph/add-memory)）；
   我们的 `ConversationView` 已经有 `entries / as_of_seq / has_more` 的形状，
   正是尾窗 + 水位：读尾窗，旧内容按 seq 回取。

## 对我们 A 的可采用形状（建议）

- **id**：`conversation_id` 用既有 period 链根；不新造 `job_id` 型会话 key。
- **写入方**：只由 Mind 写。anaphase 送原始条目（用户、Helix）与 `turn_key`；
  `turn_key` 用于幂等重试，防止超时重试重复补写同一轮。
- **条目**：`seq` 每会话单调递增；`role` 只用 driver/helix/system；正文不在投影里加时间戳。
- **接口**：`ConversationAppend(conversation_id, turn_key, entries)`；
  `ConversationTail(conversation_id, after_seq, limit)`。
  返回 `entries / as_of_seq / has_more`，形状与既有 `ConversationView` 一致。
- **时序**：一轮最终答复确定后 append；成功后再拿 tail 给快照。
  append 失败时不谎称“对话已记录”。
- **两条线不混**：这个 raw 对话记录给人和审阅看；模型上下文仍只读 Lodestone 当前态
  （加既有的 context 注入），**不把整段 raw 历史倒进 prompt**。

## 下一步（待实现）

1. Mind：conversation store（append/tail、seq、幂等、重启可读）+ 两个 gRPC 方法 + 测试。
2. anaphase：一轮结束 append；取得 tail 交给现有 `SemanticSnapshot.conversation` 的
   既有字段。不改协议形状、不开新端口。
3. 最后才看 Cellrix：读取侧已经存在；验证 `[chat:unprojected]` 是否消失。
