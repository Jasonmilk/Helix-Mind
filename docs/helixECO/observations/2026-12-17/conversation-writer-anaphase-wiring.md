# 写方 A · anaphase 接线已落（2026-12-17）

## 已落

- `MemoryAdapter` 新增 `conversation_append` / `conversation_tail` 默认 unavailable；
  `GrpcMindAdapter` 把两个 gRPC 映射为返回 seq / ConversationView JSON
  （`entries / as_of_seq / has_more`）。
- 自动续接 `run_cycle_continued` 完成后，`run_cycle/usage.rs::record_conversation_turn`
  执行一次：
  - 从 `session_events::list_periods` 找最终 period 的 `conversation_id`（链根）；
    找不到时以当前 period 为根（不猜 job digest）。
  - `turn_key` = 最终 period id。
  - 写两条：`driver`（原始输入）+ `helix`（最终答复，经 `contract::answer_text`）。
  - append 成功后再 `conversation_tail(..., 50)`，把 tail 放进
    `context.conversation`。
  - **best effort**：旧 Mind / append 失败 ⇒ `conversation=None`，不改认知结果。
- `AgentContext.conversation` → `AgentSnapshot.conversation` → `capture()` →
  `project_snapshot` 的 `conversation`（原来是写死 `None`）。
  两者是 `serde_json::Value` 的既有 `ConversationView` 形状，不新增协议。

## 证据

- `conversation_adapter_maps_append_and_tail` → passed。
- `completed_turn_is_recorded_as_conversation_tail` → passed
  （fake Memory 记录 driver/helix 两条，context 收下 tail）。
- `projected_snapshot_carries_conversation_tail` → passed
  （`AgentSnapshot.conversation` 真进 `SemanticSnapshot` 的 wire JSON）。
- 自动续接 4 个测试仍 passed；`ci/check_line_budget.py` rc=0（压缩后）。
- **跨请求幂等（2026-12-17 补）**：`/v1/chat` 可带可选 `turn_key`；有则用它写
  `ConversationAppend` 的幂等键，无则仍用最终 period id。相同 `turn_key` 的重试
  不会重复 append（不同内容则 conflict，由 Mind 拒）。
  测试 `client_turn_key_overrides_period_id_for_conversation_append` 通过。
- **Cellrix 自己的门也验了**：`cellrix-ui` 测试
  `projected_conversation_clears_the_chat_unprojected_mark` 通过 ——
  有本地 chat_history 且投影无 conversation 时 `[chat:unprojected]` 在；
  投影带入 live 形状的 conversation 后，该标记消失。

## 真服务 smoke（Mind + anaphase，不是 mock）

- `/tmp/lode-live-conversation-20261217`，真 `helix-mind-cli` + 真 anaphase + Tentacle；
  一轮 `/v1/chat`："请只回复一句：对话写入测试 OK"（`agnes-2.5-flash`，HTTP 200，1.43s）。
- `/v1/agent/snapshot` 的 `projection.conversation` 回来：
  `as_of_seq=2`，`entries=[{seq:1, role:"driver", ...}, {seq:2, role:"helix", ...}]`，
  `has_more=false`。
- Mind 落盘：`data/conversations/run-a82133c404202c73-p006b2353f8000001.jsonl`，
  两条记录都有 `turn_key`。
- ⇒ **anaphase 的 projection 已经有 conversation 数据**；还没启动 Cellrix UI 看屏。

## 未验证 / 风险

- **还没启动完整 Cellrix TUI/前端看屏**；但 Cellrix 自己的 `unprojected_marks` 逻辑
  已用 live 形状的 conversation 通过测试（见上）。剩最后一层人工看一眼。
- 默认 `turn_key` 仍用最终 period id：一次请求内唯一，但客户端重试会生成新 period；
  跨请求重试要客户端显式传同一个 `turn_key` 才幂等。
- 根 id 取 `list_periods(usize::MAX)`，每次一轮结束扫全部；先正确后谈省。
- 对话是 **display record**，不注入 prompt；模型仍读 Lodestone 当前态。
