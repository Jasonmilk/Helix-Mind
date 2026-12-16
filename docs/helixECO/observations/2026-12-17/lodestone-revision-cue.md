# Lodestone 门槛读数：accepted_revisions（2026-12-17）

> owner 收口里的“阈值 = 被采纳的修改方案数（只是提示，不是人的门）”
> 现在有了第一个真实读数。**不是自动收敛，也不是硬门槛。**

## 这刀做了什么

- `LodestoneApplyResult` 新增 `accepted_revisions`（proto field 8）。
  - 值来自 Mind 的 `lodestone-events.jsonl`：统计同一 card+slug 的成功 `absorb` 事件条数；
    重开 store 也能重新算出，不另存一份计数事实。
  - `absorb` 成功后返回递增的数（1,2,…）；其它 op 返回当前数。
- anaphase adapter JSON 透传 `accepted_revisions`；工具描述加：
  “absorb 回 accepted_revisions，只是提示不是门”。
- **没有改状态机**：`converge` / `self_sign` 仍由 Helix 决定；没有自动收敛、没有硬阈值。

## 证据

- storage：`cargo test -p helix-mind-storage lodestone` → 3 passed；handle 测试里
  `absorbed.accepted_revisions == 1`。
- gRPC：`cargo test -p helix-mind-api --test lodestone_grpc_chain` → 1 passed；
  在真服务+真 store 上 absorb 后读到 1。
- anaphase：`cargo check --all-features --tests` rc=0；adapter 测试 passed；
  行预算 rc=0。

## 边界

- 计的是成功 `absorb` 事件（journal 一次完成才记）；不代表“方案内容好”。
- 手动编辑 journal 或外部删除/重建同 slug 会改变读数；这是从事件日志派生的，不是独立事实。
- 阈值数值与“何时算够”仍是 Helix 语义决定；本轮只提供读数，不设定统一门槛。
- 自动多步接续已于同日实现（`lodestone-auto-continuation.md`）；本文件只盘门槛读数。
