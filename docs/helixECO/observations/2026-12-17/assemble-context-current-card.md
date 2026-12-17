# 当前卡进 AssembleContext（P1 第一刀，2026-12-17）

> 目标：不用模型先发 `lodestone` 工具调用，下一轮上下文里也能看见当前绑定卡的 `lodes`
> 概览；**沿用既有 assemble 预算**，不整张倒进 prompt。

## 已落

- 协议：`AssembleContextRequest` 新增可选 `string card = 8`（Mind / anaphase 同步）。
- anaphase 的 MemoryRetrieval 在已有 `resume_period` 时：
  1. 从 session-events 的 period 行找它所属的 **conversation_id 链根**；
  2. 调 `conversation_card(conversation_id)`（P0 的绑定）；
  3. 把 card 一并交给 `assemble_context`。无 resume / 无绑定 ⇒ 和旧行为完全一样。
- Mind 的 `handle_assemble_context` 收到 card 后：
  - 调 `LodestoneStore::read(card, "lodes", None, None)`（**只取概览，不取正文**）；
  - 把 `[current card: <path> — lodes]\n<lodes 文本>` 作为一条**合成 Node** 放到
    query 结果之前，再交给既有 `assemble_context` 纯函数。
  - 因此预算、`budget_report`、`dropped` 仍是原来的那一套，**没有新增预算字段/第二套拼装**；
    超预算时它和普通节点一样被丢，并在 dropped 里具名。
  - 合成 Node id = uuid v5(`NAMESPACE_URL`, `lodestone:<card>`)，本次只用它做预算账；
    不是新的 memory 节点，不写 WAL。

## 证据

- Mind：`bound_card_lodes_enter_assembly_inside_the_same_budget` → passed：
  创建卡/topic → 带 card 请求 → `volatile_tail` 含 `[current card: ...]` 与 topic →
  `used_chars <= budget_chars`。
- `cargo test -p helix-mind-api --test assemble_context` → **13 passed**（原 12 + 新 1）。
- anaphase `cargo test --all-features --test run_cycle_pipeline` → **22 passed**；
  `ci/check_line_budget.py` rc=0。
- 注意：上一轮测试污染过 `crates/helix-mind-api/data/lodestone`（build_service 沿用默认
  lodestone_dir）；已删除，并把 build_service 改成 per-test 临时 lodestone dir。
- **真服务双轮 smoke（2026-12-17 晚）**：`/tmp/lode-live-p1-20261217`，真 Mind +
  anaphase + Tentacle + `agnes-2.5-flash`：
  - 第 1 轮：`sessions/p1-live-20261217.md` 建话题 `p1 live topic`，read lodes；
    conversation 根 `run-00d88864b2f9c128-p006b23b7d5000001` 绑定该卡。
  - 第 2 轮：带上一轮 period 继续；**0 次工具调用**。
    `reasoning.jsonl` 的实际 prompt 含
    `[current card: sessions/p1-live-20261217.md — lodes]\n# p1 live topic  [draft]`；
    回复正确说出该话题，`context/inject.injected_chars=690`。
  - 这说明：**不调 `lodestone` 工具，第二轮的上下文也看得到当前卡的 lodes**。

## 未做 / 边界

- 只有当前这一张卡；SA-Core 旧记忆、L2、更老 L3 的跨会话取回仍是后续。
- 合成 Node 会计入 budget_report 的 nodes_total/nodes_kept；这是有意让预算如实，
  但 UI 若把 `nodes_total` 当真实记忆条数会多 1。
- 超过预算时整条 card 因合成节点超预算被丢，不会做半张卡截断。
