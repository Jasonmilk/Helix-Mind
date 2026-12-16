# Lodestone 短引用（short handles）· 2026-12-17

> owner 的想法：LLM 很难记住一串哈希/数字/长 id；让解析器工具做类似“短链接”的
> 工作，LLM 不把注意力花在记“边”上。

## 这刀做了什么

- 给 **lode** 加了 **Mind 侧短引用**：`@r1`、`@r2`…（不是 Lodestone 协议字段）。
- `add_lode` / `LodestoneApplyResult` 返回 `handle`；`read depth=lodes` 返回与
  `slugs` 同序的 `handles`（`slugs` 仍是文档里的真 slug）。
- 之后的 `read depth=lode|body` / `absorb` / `converge` / `self_sign` / `compress` /
  `move_pointer` 的 `slug`（以及 `move_pointer` 的 `topic`）**可以原样填 handle**；
  Mind 解析回真 slug。`card` 仍然必填（card 的短引用本轮未做）。
- 解析表在 store 的 `handles.json`：`@rN -> {card, slug}`。**它是别名/短链，不是事实源**；
  真值仍是文档 slug + journal。重启后可解析；换 card 使用同一 handle 会拒绝，未知 handle 会拒绝；
  lode 不存在时仍走 NotFound。
- 没有把任何 hash 交给模型：模型只看到 `@rN`（3 字符）。

## 证据

- `cargo test -p helix-mind-storage lodestone` → 3 passed（含 handle 跨 reopen 解析、
  wrong-card 拒绝、未知 handle 拒绝）。
- `cargo test -p helix-mind-api --test lodestone_grpc_chain` → 1 passed：整条 gRPC 链
  用 `@rN` 完成 absorb → converge → self_sign → compress → move_pointer 与 lode/body 读。
- `cargo check --all-features --tests`（anaphase）→ rc=0；adapter 测试 → passed；
  `ci/check_line_budget.py` → rc=0。

## 边界

- 本轮只做 **lode handles**；card path 仍需 LLM 写一次。
- time+DAG 的边/事件 id 还未接；设计原则同样适用：LLM 只选语义/短引用，哈希与长 id
  由工具解析。将来若要加 handle，仍用 Mind-side alias，不改 Lodestone 协议。
- `handles.json` 是追短链的登记表；如果手改文档/外部删除 lode，handle 会如实 NotFound。

## 真 LLM 验证：Agnes 2.5 flash（免费，2026-12-17 02:58–03:01 CST）

用另一个免费远程模型 `agnes-2.5-flash`（`agnes-2.5-pro-alpha` 返回 403 insufficient
quota，未用）+ 临时库 `/tmp/lode-live-agnes25-20261217`：

1. `job_id=run-0b02cf14acc0a294`：模型先 `read lodes`，卡还不存在 → `card not found`、
   `Unmet`。正常探测，不是 bug。
2. `job_id=run-9976500713de0c47`：纠正后一轮发出 2 个 `add_lode`，返回
   **`@r1`（agnes25-topic）与 `@r2`（agnes25-slice）**；`2/2 ok`、`Met`。
3. `job_id=run-388fed92805fdb00`：再把 `@r1/@r2` 原样交给它，**一轮 6 个调用全部 ok**：
   `absorb slug=@r2` → `converge slug=@r2` → `self_sign slug=@r2` →
   `compress slug=@r2` → `move_pointer topic=@r1, slug=@r2` → `read lodes`。
   `verdict=Met`、`success=true`；最终 `agnes25-slice` aligned、summary `Settled.`，
   指针 `agnes25-topic → agnes25-slice`；journal seq 3–7。

**真 LLM 用了 @r1/@r2，没有背长 slug；工具解析正确。**  
模型它自己说“工具调用配额已用完”所以 2 个 add_lode 后停了一下（要再一句“继续”）；
是否模型配额/协议细节未查，至少结果是真实 2+6 调用、全 ok。
