# G1 首次真跑读数（2026-12-15）

**条件**：helix-mind daemon（`helix-mind-cli -c /tmp/g1/mind.toml run`，DB=真库副本 `/tmp/g1/helix_mind.db`）
+ anaphase（`ANAPHASE_SESSION_EVENTS_PATH=/tmp/g1/events`，LLM=本地桩 127.0.0.1:8080，仅取通路）
+ 24 条查询（三类各 8：水果→葡萄 / 88 挤出 / 纯问句噪音）。两臂：`HELIX_RECENT_TAIL_N=5` 与 `0`，
**开关在 helix-mind 进程**（`crates/helix-mind-retrieval/src/lib.rs:97-104`），换了要重启 daemon。

**读数（每臂 24 条，全部拿到 `context/inject` 事件）**

| 臂 | n | `choice.top` 为空 | top 条目合计 | `nodes` 范围 | 报错 |
|---|---|---|---|---|---|
| tail=5 | 24 | **5** | 57 | 0 — 25 | 0 |
| tail=0 | 24 | **0** | 67 | 2 — 20 | 0 |

**注入文本可得性**：桩 LLM 抓到 47 次请求（`/tmp/g1/prompts.jsonl`），最后一条 prompt = 2 条 message / 1362 字符。
**id 级比对**：最后一条 prompt 里 **0/3** 的 `choice.top` id 出现 ⇒ **一致于「下游死」（top 有、注入正文没了）**，
但**未做内容级比对**（top 节点的正文 vs 注入文本），归因**尚未定论**（下一步：取 top 节点内容做包含判定）。

**两处异常要记**：
- tail=5 臂有 **5** 条 `top` 为空，tail=0 臂反而 **0** 条 ⇒ 与"关掉 tail 会变少"的直觉相反，需查（可能是样本形状差异，也可能 tail 影响种子）；
- `nodes` 最小为 0（tail5 臂）而 tail0 臂最小 2 ⇒ 同样需要单查询级别复查。

**复现**：脚本 `/tmp/g1/run_arm.py <tag>`（24 条查询定义在内）；两臂读数 `/tmp/g1/arm-tail5.json`、`/tmp/g1/arm-tail0.json`。
**状态**：**G1 真跑 = 已跑；归因 = 未定（id 级一致于下游死，内容级未验）**；runtime_fact 仍 **PENDING**（不许当验收）。

## 补 · 内容级比对（同日 · 归因缺的那一半）

对 tail=0 臂最后一条的下一次 top（2 个 id）取 `nodes.content`（真库副本）与注入文本做包含判定：
**1/2 命中**（`8ef502c4` 前 25 字在注入文本里；`5f143dae` 不在）。

⇒ **上一节"id 级 0/3"是误导性代理**：id 不出现 ≠ 内容没进（注入走正文而非 id）。
**归因现状：既不是干净的上游死、也不是干净的下游死 —— 是「top 有、注入里只进了一部分」**。
下一步（只读）：把 48 条全跑一遍内容级命中率，并按形状分组（水果 / 88 / 噪音）与 tip 分列。
