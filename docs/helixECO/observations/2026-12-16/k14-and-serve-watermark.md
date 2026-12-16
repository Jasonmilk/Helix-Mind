# K14 显式截断 + serve 对话水位（2026-12-16，续 conversation 契约）

> 同一主题的两个小步：**窗口不再冒充全集**。不改签收，不重开合拢段。

## 1. anaphase `/v1/sessions` 显式交代截断（K14 已裁项，`803f8ff`）

- `query::list_periods_with_total(dir, limit)`：在 `truncate(limit)` **之前**记 `total`，
  返回 `(periods, total)`；原 `list_periods()` 保留为薄包装，既有调用方行为不变。
- HTTP `/v1/sessions`（无 `root` 的默认列表）增 `total` 与 `has_more` 两个**加性**字段；
  `root` 分支原有的 `truncated` 不动。
- 测试：`listing_with_total_names_the_window_as_a_window`（本地真跑通过）；线预算门 PASS。
- **成本**：total 来自本来就要扫的 `out`，没有多扫一次盘；`has_more` 只是比较。没有真分页，
  但「还有多少被挡住」已可见；真分页等消费者（按需）。

## 2. Cellrix `serve` 读 conversation 的真实存在与水位（`e249b88` + `ff8559e`）

- `/api/state`：
  - `messages.unprojected` 从「`items.is_empty()`」改成「`snap.conversation()` 缺失」；
    字段在但 0 条 ⇒ 不再是「未投影」，而是真的空。
  - 增 `messages.as_of_seq`（无字段时为 null，不编 0）与 `messages.has_more`。
  - 页面状态行显示「对话水位 #N（更早还有）」，便于看见窗口边界。
  - 页面里过时的「协议还没有 conversation 字段」改成「快照的 conversation 为空或未提供」。
- 测试：`api_state_uses_the_conversation_field_and_its_watermark` 锁住真实字段的
  presence / as_of_seq / has_more / items；旧的「无字段 ⇒ unprojected=true」断言保留并加
  `has_more=false` / `as_of_seq=null`。
- **没有新 route/端口**（仍是既有 serve 的 `/api/state`）；没有第二份映射：items 仍来自
  `presentation::conversation_from_projection`。
- 本地真编译：`cargo check -p cellrix-cli --tests` rc=0（49.40s），`cargo check -p cellrix-ui --tests`
  在前一轮 rc=0。

## 证据与未做

- CI：anaphase `803f8ff` **success**；Cellrix `e249b88` **success**；Cellrix `ff8559e`（只加测试）复核中。
- K14 真分页仍**未做**（等消费者）；K15 A 未做；Mind 写方仍未产出 `conversation`（上一条 observation）。
- `serve` 仍是**每请求重连 + 轮询**；接现有 delta 事件流 / 去掉定时重取是下一步，不在本轮冒充完成。

参考结构仍是 AG-UI 的 snapshot/delta、DSH 的 asOfSeq、MUI 的 cursor pagination 类做法；
只借「窗口 + 水位」的形状，不抄名称/文案/代码。
