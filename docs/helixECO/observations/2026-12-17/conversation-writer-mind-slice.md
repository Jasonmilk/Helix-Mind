# 写方 A · Mind 半段已落（2026-12-17）

> 形状参照：`conversation-writer-shapes.md`。本页是 Mind 半段；随后 anaphase 接线
> 见 `conversation-writer-anaphase-wiring.md`。

## 已落

- `helix-mind-storage/src/conversation.rs`：Mind 侧 conversation store。
  - 根目录：`lodestone_dir` 的兄弟 `conversations`（`./data/lodestone` →
    `./data/conversations`）；**不新增 config 字段**。
  - 每会话一个 `{conversation_id}.jsonl`；条目 `{seq, role, text, turn_key}`。
    `seq` 单调递增（从 1）；`role` 只许 `driver|helix|system`。
  - `append`: `turn_key` 幂等；同 key 同内容不重写；同 key 不同内容 conflict；
    部分写入可用同 key 补齐剩余条目。
  - `tail`: 取尾窗；`limit=0` → 50、上限 200；`as_of_seq` 为该会话最大 seq；
    `has_more` 表示窗口外还有更早条目。
- **gRPC（既有 HelixMind service，无新端口）**：
  `ConversationAppend(conversation_id, turn_key, entries)`、
  `ConversationTail(conversation_id, limit)`。
- `anaphase` 的 vendored proto 已同步这两组消息/RPC（mock 暂回 UNIMPLEMENTED），
  防止协议形状漂移；**尚未加 MemoryAdapter 方法，也未在回合结束调用**。

## 证据

- `cargo test -p helix-mind-storage conversation` → **4 passed**
  （尾窗/水位/重开可读、幂等与冲突、危险 id/未知 role、部分写入续写）。
- 真 in-process gRPC 测试 `real_grpc_conversation_append_tail_roundtrip` → **1 passed**
  （append → 同 key append 不重复 → tail limit=1 → `has_more=true`、文件落盘）。

## 未做 / 下一步

1. anaphase `MemoryAdapter` 的 conversation append/tail 方法（GrpcMindAdapter）。
2. 一轮结束后：算 conversation_id（period 链根，不是 job_id）、append 用户/最终答复、
   取 tail，存进 `AgentSnapshot` / `SemanticSnapshot.conversation`。
3. Cellrix 验证 `[chat:unprojected]` 消失。

**边界**：对话 raw 记录是给人/审阅看的，不是模型上下文；模型仍读 Lodestone 当前态。
真正接线前，UI 不会变化。
