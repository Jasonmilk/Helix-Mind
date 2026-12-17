# conversation ↔ card 绑定（P0 第一刀，2026-12-17）

> 上一程计划 P0：先让对话链根能解析到它的一张经历卡；下一刀才是把卡读进
> `AssembleContext`（P1，未做）。

## 落地

- Mind 的 conversation store 新增 **1:1 绑定**（`bindings.json`）：
  - `bind_card(conversation_id, card_path)`：同一 id 只能绑一张；同值幂等，
    不同值 conflict，不静默覆盖；card 必须是安全的相对 `.md` 路径。
  - `card_for(conversation_id)`：有则返回 card，无则返回 absent。
- proto（Mind 与 anaphase 同步）：
  - `ConversationAppendRequest` 新增可选 `card`（只接收本轮确定的那一张）。
  - 新增 `ConversationCard(conversation_id) → found / card`（最小查询；不是全量 library）。
- anaphase：
  - 自动续接的**每一轮**都从 `context.calls` 收集 `tool=="lodestone"` 的 `card` 参数，
    放进一个去重集合（跨自动续接所有轮）。
  - 一轮结束后只有**恰好一张**不同的 card 才把它传给 conversation append；0 张或多张
    不绑（不猜）。
  - `MemoryAdapter.conversation_append` 增加可选 `card`；`GrpcMindAdapter` 透传；
    另加 `conversation_card` 运输方法。
  - 绑定失败/冲突时，conversation append 会**去掉 card 再重试一次**，保证对话记录
    不因绑定元数据而丢；绑定仍保持原先那张。

## 证据

- 存储：`conversation_card_binding_is_one_to_one_and_readable` → passed
  （unbound → absent；绑定/同值幂等/不同值 conflict/坏路径拒绝）。
- gRPC：`real_grpc_conversation_append_tail_roundtrip` 连同 `ConversationCard` 断言 passed。
- anaphase：`conversation_adapter_maps_append_and_tail` passed；
  新增 `a_turn_using_one_card_binds_it_to_the_conversation` passed（只读一张卡的一轮 →
  conversation_append 收到该 card）。
- `ci/check_line_budget.py` rc=0。

## 边界（别把 P0 当 P1）

- 现在只解决“**这张对话唯一用到的那张卡是谁**”；**还没有**把 card 的 `lodes`
  读进 `AssembleContext`。
- 多卡一轮 / 0 卡一轮：不绑定（absent）；这符合“不猜”，但也意味着将来读了 L2 的
  轮次不一定是经历卡，绑定语义要在 library/类型出现后收紧。
- 绑定冲突时 fallback 保了对话记录，但不会把冲突显式报给调用方（当前只在
  Mind 绑定层保持原值）。这是一条待补的可观测性。
- 没有全量 library 枚举；`ConversationCard` 只服务于已知的 conversation id。
