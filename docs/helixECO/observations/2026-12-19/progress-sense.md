# Progress sense · 第一片（2026-12-19）

## 根因（先没造 UI）
- CUI（Cellrix）: `run_loop` 在 Enter 分支里 await `handle_key` → `send_action_request` → `transport.send_action`；
  等响应时事件循环停；已入队 snapshot 无法被读/画。
- Anaphase CI-144: `run_loop` 读到 action 后在同一个 `select!` 分支 await `handle_action`；
  期间 ticker/heartbeat 不跑。且 action 持有 agent mutex，snapshot 闭包 `try_lock` 失败 ⇒ offline。

## 这一片（已做）
- `anaphase-helix` rs@2d034e2：action in-flight 期间仍按原 push_interval 发 Snapshot
  （把 action future 放进内层 select 与 ticker 并存；仍一次只处理一个 action，不改响应语义）。
- 新增回归 `tests/ci144_transport.rs::snapshots_keep_ticking_while_a_slow_action_is_in_flight`：
  240ms slow action + 20ms push → 响应前至少 2 个 Snapshot；8 tests passed。
  `ci/check_line_budget.py` rc=0（保持原 fix allowance，未加 waiver）。
- 既有 `read_response` 适配：action 期间 snapshot 会穿插在 response 前。

## 还未做（下一步）
- Cellrix TUI 事件循环：await action response 时不能消费 event_rx / 画帧；
  需把等待 response 与事件处理解耦，否则快照到了也看不到。
- Snapshot 的 activity 投影（目前 try_lock 失败仍是 offline snapshot，未带阶段）；
  需从 shared EventRing/agent 读 phase+elapsed 并画在 Status 区域。
- 验收：慢 response 期间屏上 must show working/tool; 真实模型 etc.

以上是「先放事实出去」的一半；不是已交付进度感。
