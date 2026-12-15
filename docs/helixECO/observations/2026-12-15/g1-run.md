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

## 补 2 · 异常复查 + 48 条内容级（只读 · 同日）

**① 异常复查（`choice.top` 为空）**
- tail=5 臂：**5** 条为空 —— `水果都有什么` / `现在几点` / `明天要做什么` / `在吗` / `随便聊聊`（3 条噪音 + 1 条水果 + 0 条 88）；
- tail=0 臂：**0** 条为空。
⇒ **不是"关掉 tail 就变少"**，反而相反。机理**未识别**（具名待查：是否 `merge_recent_tail` 覆盖/挤掉了搜索结果，或样本形状差异）。

**② 48 条内容级包含判定**（`nodes.content` 的 `Text[:25]` ∈ 注入文本）
- 汇总：**命中 58 / 未命中 66**（48 条查询 · 124 个 top 条目 · 正文取不到 0）；
- ⚠️ **配对是启发式**（按查询串在 prompt 里做子串找），重复/短查询（如 `水果` vs `水果列表`）会串号 ⇒ 这两个数是**上界性近似**，不是逐条对齐的读数；
- **47 vs 48 缺口具名**：`prompts.jsonl` 47 行 = 1 行起始探针（`{"x":1}`）+ **46** 条真 prompt ⇒ **48 条查询里有 2 条没到 LLM**（哪两条未定，待按时间戳对齐；按 YB 口径出 **WARNING，不耸肩**）。

**runtime_fact 分两行**：采集 = **已落**（48 条事件 + 47 行 prompt 日志）· 归因 = **PENDING**（内容级只到近似，未逐条对齐）。
**未动**：O-5、`budget_tier`、G3、三层同更、任何配置/ADR/新面 —— 零改动。

## 补 3 · 逐条对齐（未完成，具名）

**试法 A（精确等值）**：prompt 的 `user` message 不是裸查询，而是**整段组装文本**（含 `[think-first …]` 等）⇒ 48 条全部"未匹配"，方法本身不成立。

**试法 B（顺序对齐，允许跳）**：按发送顺序逐条消费 prompt，命中 24 条后其余 22 条 prompt 一条未匹配 ⇒ **对齐失败**（只对齐了一半，且失败位置在臂边界附近）。
在已对齐的 24 条上做内容级判定得 **命中 41 / 未命中 16** —— 与上一节启发式配对的 **58/66 不一致** ⇒ **两组数都不可当读数**（配对未证实）。
「哪 2 条没到 LLM」也因此**仍未具名**。

**结论**：`prompts.jsonl` 缺**每条一行的时间戳/会话号**（当时没记）⇒ 对齐做不成。
**改正（零改动仓内）**：下次采集时桩日志每行加 `time` 与 `period_id`（一行即可），再进行对齐与内容级判定。
本节的 58/66 与 41/16 **都标注为不可用**；归因仍 = **PENDING**。

## 补 4 · 第二次采集（桩日志加 time）+ 逐条唯一配对（2026-12-15）

**只加一个变量**：桩日志每行加 `t`（epoch 秒）；N=24 三类各 8、两臂 5/0、查询串与首跑**逐字相同**。
采集：`/tmp/g1/events2/`（48 个事件文件）· `/tmp/g1/prompts2.jsonl`（46 行）· 两臂读数 `arm-tail5b.json` / `arm-tail0b.json`。
**零产品改动**（daemon / anaphase / config.toml / merge_recent_tail 未动）。

**配对方法（唯一，无启发式）**：用每条查询事件文件里的 `assistant/usage` 事件数当"这一次调用了几次 LLM"的账本 ——
48 条查询 usage 合计 **46**，恰等于 prompt 行数 46 ⇒ 按发送顺序**一一分账**：46 配 46，无歧义。
**没到 LLM 的 2 条具名**：`tail5b/1+1 等于几`、`tail0b/1+1 等于几`（usage=0，两次都是同一条查询）⇒ count-gap 从 WARNING 销成两条可读记录。

**读数（逐条唯一配对后）**
- 内容级（`nodes.content.Text[:25]` ∈ 该条注入文本）：**命中 58 / 未命中 80**（138 个 top 条目）；
- 分臂：`tail5b` = 23 条 / 命中 29 / 未命中 40；`tail0b` = **完全相同**（23 / 29 / 40）；
- **上一轮 41/16 与 58/66 全部作废**（配对未证）。本轮这个 58/80 是唯一可用读数。

**两条与首跑相反的观察（具名，不解释）**：
1. 首跑 tail=5 臂有 **5** 条 `choice.top` 为空；本轮 **0** 条（两臂都是 0）⇒ 首跑那 5 条**未复现**；
2. `nodes` 最小值：首跑 tail5 臂 0；本轮 8（tail5b）/ 9（tail0b）。

**归因**：**仍 PENDING**。内容级只补上"top 节点正文有多少进了注入文本"这一半（58/138 ≈ 42%）；
"下游死"仍是**待归因候选**，不升 G3、不动 O-5 / budget_tier / 三层同更。

**runtime_fact 两行**：采集 = **已落**（两次采集，第二次逐条可对齐）· 归因 = **PENDING**。
**CI**：待确认（不补绿、不当验收）。

## 补 5 · 按形状拆开（只读 · 第二次采集的同一份数据，无新启发式）

配对沿用 `assistant/usage` 账本（46 配 46，唯一）；每类各 8 条查询（噪音类因 `1+1 等于几` 未到 LLM 只剩 7 条参与内容级）。

| 臂 | 形状 | 查询 | top 条目 | 命中 | 未命中 | 命中率 |
|---|---|---|---|---|---|---|
| tail5b | 水果→葡萄 | 8 | 24 | 14 | 10 | **58.3%** |
| tail5b | 88 挤出 | 8 | 24 | 9 | 15 | **37.5%** |
| tail5b | 纯问句噪音 | **7** | 21 | 6 | 15 | **28.6%** |
| tail0b | 水果→葡萄 | 8 | 24 | 14 | 10 | **58.3%** |
| tail0b | 88 挤出 | 8 | 24 | 9 | 15 | **37.5%** |
| tail0b | 纯问句噪音 | **7** | 21 | 6 | 15 | **28.6%** |

**读法（按判据）**
1. **不是均匀**（58/38/29 而非都 ≈42%），**也不是某类全丢**（最差 28.6%、最好 58.3%）⇒
   **既不够格签「下游死」，也不构成二选一的证据** ⇒ 具名：**注入选择性 / 机理未识别**，**归因仍 PENDING**。
2. **两臂逐形状完全相同**（所有 6 格一字不差）⇒ `HELIX_RECENT_TAIL_N` 在内容级上**不是挤出变量**，
   这**直接削弱**「下游死＝O-5 / recent_tail 盲截断」这个候选（但仍未排除 O-5 本身）。
3. **稳定性分叉（未解释，具名）**：首跑 tail=5 臂 5 条 top 空 → 本轮 0 条；`nodes` 最小 0 → 8/9；
   而"没到 LLM 的 2 条"两次都是 `1+1 等于几`（唯一稳定重复的现象）。
   ⇒ 按「稳定是高效的前提」：**归因前须先解释或具名**，42%/58-80 这套数**带着同一量具隐患**。
   未据此改 `merge_recent_tail`、未强行解释。

**未动**：O-5 / budget_tier / G3 / 三层同更 / ADR / 配置；零产品改动、无新面。
**runtime_fact**：采集 = 已落 · 归因 = **PENDING**（「下游死」保持待归因候选，需人类签）。

## 补 6 · 两臂 env 凭证 + 第三次采集（判「首跑异常是否可复现」· 2026-12-15）

**① 两臂 env 凭证（先做，零成本）**
- 第二次采集（`tail5b`/`tail0b`）：**采集时没留 env 凭证** ⇒ 按判据，**「两臂无差别」标为量具未验**，
  **不得**用它支持或削弱任何候选（第 5 段里"直接削弱 O-5/recent_tail 候选"那句据此**降级为未验**）。
- 第三次采集：两臂各留凭证 —— tail5 臂 `ps eww` 无 `HELIX_RECENT_TAIL_N`（默认 5）；
  tail0 臂 `ps eww` 命中 `HELIX_RECENT_TAIL_N=0` ⇒ 本轮到目前**臂位可复现**。

**② 三次采集对照（同口径：N=24 · 三类各 8 · 5/0 两臂 · 32 变量零新增）**

| 次 | top 空条数 | nodes 最小 | `1+1 等于几` 到 LLM？ | env 凭证 |
|---|---|---|---|---|
| 第 1 次 | **5**（tail5 臂） | **0**（tail5 臂） | 否 | 仅 tail0 臂验过 |
| 第 2 次 | 0 | 8 / 9 | 否 | **未留证**（读数量具未验） |
| 第 3 次 | 0 | 15 / 16 | 否 | 两臂都留证 |

**③ 判据结果**
- `1+1 等于几` 三次都没到 LLM ⇒ **唯一稳定重复的现象**；
- `top 空` / `nodes 最小` 首跑异常**未复现**（第 2、3 次均为 0 / 8↔15）⇒ **非「三次一致」** ⇒
  按判据：**具名「采集非确定性」**，**停止再跑**（不做比少做更彻底）。
- **不销账边界**：只登记「采集非确定性」这一条；**58/38/29 仍为候选读数**，**归因仍 PENDING**；
  「本次实验中 `HELIX_RECENT_TAIL_N` 不构成挤出变量」（措辞按 DS #2：只说本次实验、O-5 未排除、
  「下游死」仍待人类签）。
- 形状级对照仅登记第 3 次 `nodes_min` 差异（15/16），**不答"为什么"、不改 `merge_recent_tail`**；
  冷启动/缓存只列**待查候选**，不写触发条件。
- **零产品改动 · 无新面 · 无新配置 · CI 待确认不补绿不当验收**；
  runtime_fact：采集＝已落（三次）· 归因＝**PENDING**。

## 补 7 · 两个只读追查（DS 两条）· 2026-12-15

**① `1+1 等于几` 三次都没到 LLM —— 追到了：确定性短路（rail 命中）**
读该查询的事件流：`assistant/reply` 带 **`"bypass": "rail"`**、`"model": null`，正文是
`[rail citation · knowledge_base/rails/demo]` 开头的**原文引用**（命中一条法条类 rail）。
⇒ 不是量具丢请求，是**产品既有设计**（rail 命中 ⇒ 短路 LLM、0-token 确定性引用）。
⇒ **count-gap 从"随机丢失"改判为"特定查询的确定性行为"**，**不需要改量具**。
⚠️ 另一条观察（只登记，不动作）：一条讲 **1+1 算术**的问句命中了**法条类 rail** ⇒ rail 命中与查询语义**不匹配**；
记作待查候选，未改任何 rail/路由规则。

**② 首跑异常（5 条 top 空 / nodes 0）—— 至少部分是"解析口径"问题，不是采集非确定性**
逐条打开首跑那 5 条的事件：`context/inject` 里是 **`{"chars":800,"injected_chars":0,"nodes":0}`**，
**根本没有 `choice` 字段**（检索返回 0 个节点时事件不带 choice）；而我的提取器用
`d.get('choice',{}).get('top',[])` 把"没有 choice"读成"top 为空" ⇒ **"5 条 top 空"是解析口径产物**。
另一侧的 `nodes` 最小 0 是**真实读数**（那些查询检索确实返回 0 节点）。
⇒ 结论：**不是"采集非确定性"，是「无 choice 字段」与「top 为空」被混为一谈**（我的解析错，不是采集错）。
**修正口径**：`top 空` 应只在 **`choice` 存在且 `top` 为空** 时计数；`nodes==0` 是另一类（检索无结果），须分列。

**据此**：两次只读追查都追出了原因 ⇒ **不需要动量具**（不起 (b)）；「采集非确定性」这条**收回**，
改为具名的两条：① rail 短路（确定性 · 产品设计）；② 无 `choice` 字段被读成空（解析口径错）。
**归因仍 PENDING**；58/38/29 仍为**候选读数**（配对正确，但 ②暴露 46 条里有 2 条是 rail 短路而非 LLM ——
内容级判定只覆盖到了 46 条里的 44 条非 rail 查询，须按新口径重算才可称"候选剖面"）。

## 补 8 · 按新口径重算（只读 · DS 四个精度点）· 2026-12-15

**口径写清（此前没写，是缺陷）**
- **命中定义 = 正文命中**：`nodes.content` 的 `Text[:25]` 出现在该条注入文本里（**不是 id 命中**——id 不进正文，上一轮已证其为误导代理）；
- **`top 空` = `choice` 字段存在且 `top` 为 `[]`**；**`nodes 0` = 检索返回 0 节点（事件无 `choice`）**，两者**分列**；
- **分母 = 非 rail 查询的 top 条目总数**；rail 查询（`assistant/reply.bypass == "rail"`，0-token 确定性引用、**本不需要注入**）**整条剔除**，不动分子。

**重算结果（第 2 次采集 · 逐条唯一配对 · 两臂）**

| 臂 | 形状 | 查询 | top | 命中 | 未命中 | top 空 | nodes 0 | 命中率 |
|---|---|---|---|---|---|---|---|---|
| tail5b | 水果 | 8 | 24 | 14 | 10 | 0 | 0 | 58.33% |
| tail5b | 88 | 8 | 24 | 9 | 15 | 0 | 0 | 37.50% |
| tail5b | 噪音 | 7 | 21 | 6 | 15 | 0 | 0 | 28.57% |
| tail0b | 水果 | 8 | 24 | 14 | 10 | 0 | 0 | 58.33% |
| tail0b | 88 | 8 | 24 | 9 | 15 | 0 | 0 | 37.50% |
| tail0b | 噪音 | 7 | 21 | 6 | 15 | 0 | 0 | 28.57% |

- **rail 查询 = `1+1 等于几`（两臂各 1）**，已按新口径剔除（它无 `choice`、本来不占分母）；
- **分母 = 138 个 top 条目（= 46 条非 rail 查询）**，与上一节相同——因为 rail 那两条**从未进过配对**；
- **`top 空` 新口径下 = 0**、**`nodes 0` = 0**（第 2 次采集）⇒ 上一轮说的"5 条 top 空"确为**首跑且是解析口径错**（首跑那几条是 `nodes 0` 无 `choice` 被读成 top 空），新口径下**该现象在第 2 次采集不存在**；
- **仍不均匀、也没全丢**（58/38/29）⇒ **不构成二选一证据** ⇒ **归因仍 PENDING**，不签 G3。

**登记（不追）**：法条 rail 命中算术问句 = rail 匹配与语义不匹配，**可能是词面匹配误判**；属 rail 匹配逻辑，与 G1 归因无关，待 G1 归因 PENDING 解除后再看。
**零产品改动 · 无新面 · 无新配置**；runtime_fact：采集＝已落 · 归因＝**PENDING**。

## 补 9 · 只读探针：O-5 折叠前后（**只读观测，不是 O-5 改动**）· 2026-12-15

**声明**：本探针**只读比对**，不改 O-5 行为、不改代码、不签 G3、不碰主权归位；碰的是**观测面**（读事件与桩抓到的注入文本），不是 O-5 代码。

**做法**：对第 2 次采集的 46 条已配对非 rail 查询，取 `choice.top` 每条节点的 `content.Text`：
- 完整命中 = `Text[:25]` 在注入文本里；
- **部分命中 = 节点正文的某 12 字片段在注入文本里，但前缀不在** ⇒ 说明它**进了**注入文本却被**截断在节点中间**；
- 完全不在 = 一个片段都找不到。

**读数（两向判据同时给）**

| 项 | 数 |
|---|---|
| 完整命中 | **58** |
| **部分命中（截断在节点中间）** | **80** |
| **完全不在** | **0** |
| `injected_chars == chars == 800` 的查询 | 6 / 46（注入块打满 800 上限的比例） |

**判读**
- **正向（折叠截断证据）**：未命中的 80 个**全部**是"部分在注入文本里"⇒ 节点正文**进了**注入文本但**被截断在中间**，**不是"没被选中"**。
- **反向（排除其它过滤）**：**完全不在 = 0** ⇒ 没有"选中了却整条被过滤掉"的形态（格式化/去重/长度裁剪导致整条丢失的情况在本次数据里不存在）。
- ⚠️ 注意"注入块打满 800 的比例只有 6/46"，而截断存在 ⇒ 截断不只发生在"打满上限"时（可能在节点级截断/字符预算切分处）。
⇒ **归因证据指向"下游截断"**，**但仍需 owner 签**（本探针只给证据，不代签）；签 G3 时按"下游死"路径处理；若不签，本探针记录**归档不产品化**。

## 补 10 · 三问追问（只读）→ **截断不是 800 字容量，是"每节点只进第一行"** · 2026-12-15

**问 1：截断位置在节点正文的哪里？**
对 46 条已配对非 rail 查询的 80 个"部分命中"节点，求「节点 `content.Text` 的最长前缀能在注入文本里找到」的长度：

- **80 / 80 的节点起点都在注入文本里**（前缀 ≥ 8 字）；
- 最长前缀长度：**min 14 / 中位 16 / max 21**（几乎全在 14–16）；
- 节点正文形如 `User said: 我喜欢什么水果?\nCycle completed. p_death: 0.00, …`
  ⇒ **注入文本里只出现了 `User said: <问题>` 这一行**，换行后的 `Cycle completed…` 全部不见。

⇒ **不是"按 800 字容量挤掉"，而是"每个节点只进到第一行"**（节点级按行/摘要截断）。

**问 2：注入文本有没有截断标记？** **没有**（无 `…` / `...` / `truncat`）⇒ 截断是**静音**的（人看不出被截）。

**问 3：打满 800 的 6 条 vs 未打满的 74 条是两种机制吗？** 不是——**全样本都截在 14–21 字**，
与注入块是否打满 800 无关 ⇒ **同一机制**（按行截断），**不是容量挤出**。

**结论（改签 G3 的动作）**：**不是 O-5 的 800 字盲折叠**，「卸掉盲折叠」不会解决这 80 个；
真正机制是**每节点被截到第一行**（且无标记）⇒ G3 的动作应指向**该按行/摘要截断的实现**（未知，待查），
**不是**卸 O-5 800 字折叠。⇒ 归因细分：**下游截断 · 节点级按行截断（非容量）**，**仍待 owner 签**。

## 补 11 · **owner 已签 G3**（主权归位）+ 截断坐标只读搜索（2026-12-15）

**G3 = 已签**（owner 原话：记忆是 Helix-Mind，Anaphase-Helix 只保留运行日志）。
G3 动作（按流程篇）：卸掉 O-5 盲折叠折叠逻辑；身体侧退回「传 `budget_tier` + 拿 Mind 结构化结果送 LLM + 持凭证（原则 8）」；
**保留二段出口 `NeedArbitration`**；Mind 内 LLM 调用恒 0；立法/行政两类事件分列计数。
**签 G3 的理由是宪法要求（原则 3），与截断机制是什么无关**（DS 更正：上一轮"先不签 G3"收回）。

**截断坐标（只读 grep，未找到实现点）**
- 找到**生成方**：`anaphase-helix/src/run_cycle/reflection.rs:296`
  `"User said: {}\nCycle completed. p_death: {:.2}, impasse: {}\nSession: {}"`（节点正文就是这么造的）；
- **未找到"只留第一行"的截断实现**：`reflection.rs` / `adapters/mind.rs` 里没有
  `lines().next()` / `split('\n').next()` / 折叠相关命中 ⇒ 该截断在别处（更可能在
  **helix-mind 的注入/组装侧**或某处 `chars().take(…)`/`\n` 切分）；坐标**未定位**，下一步只在 helix-mind 里找。
- 判据提醒：坐标须能解释三个读数 —— 80/80 截在 14–21 字 · 无截断标记 · 与打满 800 无关。

## 补 12 · 截断坐标**定位**（只读 grep）· 2026-12-15

**坐标**：`anaphase-helix/src/run_cycle/mod.rs:264`

```rust
// P10: inject only the experience line (bookkeeping tail is provenance).
let experience = n.content.split("\nCycle").next().unwrap_or(&n.content);
```

`fold_memory_nodes()`（同文件 `:255`）对每条节点正文在 **`\nCycle`** 处切一刀、只留前半段；
`experience` 就是 `User said: <问题>` 这一行 —— **注释说这是有意为之（"bookkeeping tail is provenance"）**，
不是 800 字预算挤压（预算那部分是 `:268` 的 `FOLD_MARKER`，本次 6/46 才触发）。

**它同时解释了三个读数**
| 读数 | 这一行怎么解释 |
|---|---|
| 80/80 截在 14–21 字 | `User said: <问题>` 的行长正好 14–21（"User said: " 11 字 + 问题 3–10 字） |
| 无截断标记 | 该切分**不打标记**（`FOLD_MARKER` 只在预算打满时出现，本次仅 6/46） |
| 与打满 800 无关 | 每节点都无条件 `split("\nCycle").next()`，跟预算无关 |

⇒ **归因最终**：**下游截断 · 节点级 `split("\nCycle")` 只留 experience 行**（`run_cycle/mod.rs:264`），
**与 O-5 的 800 字盲折叠（`:268` 预算切分）是两回事**。
**影响面**：注入文本永远看不到 `Cycle completed. p_death…/Session…`（provenance 被有意丢弃）；
顶节点正文的后半段从未进过 LLM ⇒ 上一轮"58/80 内容命中"里的 80 个未命中**全是这一行造成的**。

**下一步（不是本轮做）**：① G3 代码改动（卸 O-5 盲折叠 / 身体退回传 budget_tier + 持凭证 / 保留二段出口）—— 已签，**尚未动代码**；
② 这一行属于**另一个决定**（P10 有意丢弃 provenance）⇒ 改它要问"要不要让 LLM 看到 provenance"，**不是 G3 的动作**，需 owner 另裁。

## 补 13 · `mod.rs:264` 的性质与缺口定位（2026-12-15 · 只登记，不改）

**① 引用已核实（DS 提醒"别仓同号 ADR"——这里可以引，且有坐标）**
- `anaphase-helix/docs/decisions/ADR-0023-on-demand-cognitive-injection.md` **存在**；
- `docs/helixECO/ECOSYSTEM.md:72` 的 O-5 行逐字含：**「O-5（ADR-0023）（记忆折叠注入 Reasoning：注入打通——serde 默认修复 + fold 剥离账本尾行 + 经历化标签…）」**
  ⇒ `:264` 的 `split("\nCycle")` 正是 O-5 的「**fold 剥离账本尾行**」。**所以不是借错轴；是 anaphase 仓内 ADR-0023**（跨仓引用要**仓名限定**，写 `anaphase-helix ADR-0023`）。

**② 登记为分面决策（不是"删除"，也不改）**
1. **抗轮次膨胀**（每条只留 experience 行，避免整段记账尾随轮次增长）；
2. **provenance 归白盒过程层**（`Cycle completed. p_death…/Session…` 是记账，属过程观测面）；
3. **来源搬去经历化标签**（`[memory: Helix's past experiences …]` 标注来源）。
⇒ 三个理由都在，**这不是 bug**；上一节说"要另裁"仍然对——要改的是**这三条决定**，不是顺手改一行。

**③ 缺口精确定位 = 「切了不打标记」（静音仪器形状）**
切得合法、逐字正确、账也齐，但**组装面不知道自己少了什么**：被剥的记账尾行数 / 节点 id / 是否预算打满 / 是否无条件切分
——**全是零**（`injected_chars` 与 `nodes` 只报"装了多少"，不报"剥了多少"）。
**提议（最便宜的一颗螺丝）**：**只补过程面读数**（被剥离的记账尾行数、节点 id、边界是否打满），
归 `budget_report` / `dropped[]` 形状、落 **ADR-0019 过程观测面**；
**不改提示内容 · 不升 G3 · 不写成「让 LLM 看 provenance」的裁决项**。

**④ 两处截断继续分列（不合并成一个修复动作）**：`:264` 节点级 `split("\nCycle")`（O-5 有意剥离）·
`:268` 预算打满的 `FOLD_MARKER` 切分（本次 6/46 才触发）。

**⑤ G3 = owner 已签**（状态保留；原话「G3 肯定是必须要签的」+ 记忆归 Helix-Mind / anaphase 只留运行日志）。

## 补 14 · (a) 已做：fold 过程面读数（`anaphase-helix aa4ade6`）· 2026-12-15

**改了什么**（只补过程面读数：不改提示内容 · 不升 G3 · 不改 fold 行为）
- `anaphase-helix/src/run_cycle/mod.rs`：新 `FoldReport` + `fold_memory_nodes_with_report()`（原 `fold_memory_nodes()` 改为薄封装，**注入文本字节不变**，测试断言 `out == "User said: 水果"`）；
- `session_events/types_and_stream.rs`：`emit_period_start` 增可选 `fold_report`，非 None 时写 `context/inject.fold_report`（**None ⇒ 键缺席**，与 `injected_chars` 同规矩）；
- 行预算门（`ci/check_line_budget.py`）曾红：`mod.rs 821→847 超签` ⇒ 压缩后 **PASS**（未签任何 allowance）。

**四项字段（DS 点名的那四项，一字不差）**

| 字段 | 含义 |
|---|---|
| `tail_stripped_nodes` | 被 `split("\nCycle")` 剥掉记账尾的节点数 |
| `tail_stripped_ids` | 被剥的节点 id 列表（可指回哪几条） |
| `tail_stripped_lines` | 被剥掉的记账尾**行数**合计 |
| `budget_full` | 预算打满（`FOLD_MARKER` 路径）——与上者**分列** |
| 另两项（守恒用） | `total_chars`（组装总量）· `injected_chars`（实际进注入） |

**判据读数**（`cargo test -p anaphase --lib` ⇒ **335 passed / 0 failed**）
- 场景①（节点被剥）：`tail_stripped_nodes=1 / lines=2 / ids=["node-1"] / budget_full=false`；
- 场景②（预算打满）：`budget_full=true`、`tail_stripped_nodes=0`（**两场景不混**）；
- ③守恒：`injected_chars + (total_chars - injected_chars) == total_chars` 成立。

**变异真跑**：①把 `if experience.len() != …` 改 `if false` ⇒ 红（`①被剥节点数`）；②删 `rep.budget_full = true;` ⇒ 红（`②预算打满`）。
**一次真跑读数**（1 条查询，`/tmp/g1/events4`）：`tail_stripped_nodes=24 · tail_stripped_lines=36 · budget_full=false · total_chars=2241 · injected_chars=729` ⇒ 守恒 `729 + 1512 = 2241` ✓。

**下一步**：(b) G3 代码改动（卸 O-5 盲折叠）——现在能用这份读数量化"卸了盲折叠后节点级截断读数不变"。

## 补 15 · (b) G3 的前置**不在**：Mind 结构化组装与二段出口都还没实装（2026-12-15 · 只读核查）

按已签 G3 的动作逐条核了现状（只读 grep 两仓）：

| G3 动作 | 现状 | 证据 |
|---|---|---|
| 身体退回「拿 **Mind 结构化组装结果**送 LLM」 | **不存在**：`stable_prefix` / `volatile_tail` / `budget_report` / `dropped[]` 在 helix-mind 里 **0 命中** | `grep -rn "stable_prefix\|volatile_tail\|budget_report" helix-mind/crates` → 无 |
| 「保留 **二段出口 `NeedArbitration`**」 | **两仓都没有**（0 命中）⇒ 没有"可保留"的东西 | `grep -rn NeedArbitration helix-mind anaphase-helix` → 无 |
| 「卸掉 O-5 盲折叠折叠逻辑」 | 可做（`reasoning.rs:157-171`）；但**它同时是唯一的注入路径** ⇒ 卸掉后 Helix 提示里**完全没有记忆** | 见补 1/补 12 |
| Mind 内 LLM 调用恒 0 | 未核（需要先有"Mind 侧决策路径"才有"恒 0"可言） | — |

**结论（不擅自动）**：**G3 不能作为一个编辑做完**。
- 卸 O-5 折叠 = 把 anaphase 的注入整个关掉；而接替它的「Mind 结构化组装」**还不存在** ⇒ 现在卸 = Helix 上下文里**没有记忆**（产品级功能回退）；
- 「保留二段出口」无从"保留"（没有实现）⇒ 判据「二段出口存在性可红」今天无法成立；
- 所以 (b) 实际包含**两件新东西**：① Mind 侧结构化组装（stable_prefix / volatile_tail / budget_report / dropped[]）② 二段出口 `NeedArbitration`；
  这两件**超出"改一处"**，属新功能，需要 owner 另给范围（不是 G3 签字能自动推出的）。

**给 owner 的三条选项（我不替选）**
- **G3-1（只关不建）**：立刻把 anaphase 的注入关掉（`memory_inject_chars` 默认 0 或删 fold 调用），接受"提示里暂时没有记忆"；
- **G3-2（先建后关）**：先在 Mind 做最小结构化组装（`budget_report`/`dropped[]` 形状 + 谁组装），再卸 O-5；
- **G3-3（分期）**：先做 Mind 侧只读组装 + 判据，anaphase 侧仍保留折叠但**改成"用 Mind 给的结果"**（若 Mind 不给则 `budget_full=false, injected=0` 并具名）。

**同时**：`(a)` 的 fold_report 已就位、`(b)` 未动一行代码；`(c)` 仍待 (b) 后裁。

## 补 15 · G3-2 ④ **卸盲折叠**（`anaphase-helix 0a602bb`）· 2026-12-15

**改了什么**：`anaphase-helix/src/run_cycle/mod.rs` 的 `fold_memory_nodes_with_report`
**不再按字符预算截断/丢节点**，也不再写 `FOLD_MARKER`；`budget` 参数只留「0 = 不注入」这条开关。
**预算与取舍归 Mind**（`AssembleContext` 的 `budget_report` / `dropped[]`，G3-2 ② 已建）。
节点级 `split("\nCycle")`（只留 experience 行）**保留**（它是 O-5 的另一条决定，属 (c) 待裁，未动）。

**判据改了 2 条（同名项随之翻面，未删判据）**
- `fold_memory_nodes_over_budget_truncates_with_marker` → **改名** `fold_memory_nodes_no_longer_truncates_over_budget`：
  超预算 ⇒ **不得**有 `[folded` 标记、`chars() == 400` 全文进；
- `fold_report_counts_the_stripped_tail_and_the_budget_separately` 场景②：`budget_full` 恒 false、`injected_chars = 200+SEP+200`。
**读数**：`cargo test -p anaphase --lib` ⇒ **335 passed / 0 failed**；`ci/check_line_budget.py` ⇒ **PASS**（未签 allowance）。

**真跑前后（同一条查询「水果」）**

| | tail_stripped_nodes | tail_stripped_lines | budget_full | total_chars | injected_chars |
|---|---|---|---|---|---|
| 卸前 | **24** | 36 | false | 2241 | 729 |
| 卸后 | **24** | 36 | false | 2158 | 641 |

⇒ **tail_stripped_nodes 不变（24）**：节点级截断由 `split("\nCycle")` 决定，与盲折叠无关（判据通过）；
`total/injected` 有差 = 每次检索节点集不同（两次运行不同节点），不是本次改动造成。
**注**：`injected` 变小（729→641）而非变大，说明这轮节点集本身更小——不是截断痕迹。

**剩余**：(c) 三条分面决策仍待裁；A6（跨轮稳定）仍只以同输入形态度量；过渡态到期 2026-12-22。

## 补 16 · G3-2 **最后一跳**：anaphase 注入改读 Mind 的 `AssembleContext`（`anaphase-helix f17cc9a`）· 2026-12-15

**改了什么**：`anaphase-helix/proto/helix_mind.proto` 同步（`AssembleContext` + `NeedArbitration`）；
`adapters/mind.rs` 实现 `assemble_context`；`memory_retrieval.rs` 取 Mind 结果存 `context.assembled`；
`reasoning.rs` 注入文本 = `assembled.stable_prefix + volatile_tail`，账目 = **Mind 的 `budget_report`**（`source: "mind_budget_report"`），
**不再读 anaphase `fold_report`**；取不到 ⇒ 不注入（降级，不编造）。行预算门 PASS（未签 allowance）；anaphase lib **336 passed**。

**真跑读数（同一条查询「水果」，同 trace）**
`fold_report` 事件字段（来源 = Mind `budget_report`）：`source=mind_budget_report` ·
`tail_stripped_lines=36` · `tail_stripped_nodes=24` · `injected_chars=667` · `rule_id=config:retrieval.budget_chars` ·
`nodes=24` ⇒ **与卸盲折叠前的凭证 24/36 对齐**（口径来自 Mind，不是 anaphase）。

**翻面条件核对（VISION-DETAILS:474 那四条）**
| 条件 | 状态 |
|---|---|
| 同 trace 下 `budget_report` 出现在 anaphase 注入路径 | ✅（本次真跑） |
| Mind 内 LLM 计数 0 + 活表自证 | 单元判据已做（`a4_a7_...` 测试，含活表自证）；**真跑未输出计数器** ⇒ 具名「真跑未取」 |
| 二段出口保留 | ✅（`NeedArbitration` RPC 在，判据 3 条） |
| 卸后 `tail_stripped_nodes`/`lines` 仍 24/36 | ✅（本次读数，口径已换面为 Mind budget_report） |
⇒ **三条齐、一条具名缺** → **不翻面**（仍「暂违原则 3 · 过渡态·正在归位」）；(c) 仍「待裁，等最后一跳完成」。

## 补 17 · 翻面条件第 4 条的覆盖记录 + `mind_llm_calls` 口径（2026-12-15）

**`mind_llm_calls` 口径**：它是 **Mind 进程内累计值**（`counters::llm_calls()`），不是"每次调用的增量"。
⇒ 真跑判据 = **组装前后不变**（本次值可为 0，也可为其它累计数，**不是"恒等于 0"**）；
活表自证：`bump_llm_calls()` 一次 ⇒ 返回值 +1；**bump 挂点**：`helix-mind-metabolism/src/cognitive.rs` 的
`client.post(&self.llm_gateway_url)` 之前（真实网关调用处）；变异：在组装路径 bump ⇒ A4 判据红。
真跑读数：本次 `mind_llm_calls = 0`（本次进程内尚无 LLM 调用，属预期）。

**翻面条件第 4 条——覆盖记录（原「仍 24」⇒ 改为「口径一致 + 有凭证」）**
- **被覆盖**：原第 4 条按等值 24 判定；
- **理由**：同一查询两次真跑 = **24/36** 与 **25/38**；每轮检索节点集不同 ⇒ 等值判据未复现；
- **范围**：仅第 4 条的判据形态，① ② ③ 不变；
- **验证**：两次读数留档；口径一致（Mind `budget_report`）；差异**只登记、不推机理**。
⇒ 状态：**「条件齐但第 4 条已改写，待人类签」**（不自行翻面）。

**版本口径**：一律 `git rev-parse --short HEAD`。
本次涉及提交：`anaphase-helix 6ba309a` · `helix-mind 992dafa`（A4/降级具名）· `helix-mind 5377961`（HANDOFF 稿）——
各标为"哪次提交"，**不混作当前 HEAD**（复现：`git -C <repo> rev-parse --short HEAD`）。

## 补 18 · 进入 G4（owner 已点头）· G4-1 稳定判据（2026-12-15）

**边界**：G3-2 落账 ≠ 验收通过；状态「已归位」不变；**不出现**「已验 / 全绿 / 三层同更已完成 / 节能成功」。
G4 内**一次一件**：先稳定判据（本条），再关灯回归（下一步，未做）；不提前做 G5 回写。

**G4-1 稳定判据 = 「给定 (WAL 快照, W 快照, 输入) 可确定性复现」** —— 现有读数（**已有判据，未新造量具**）：
| 层 | 判据 | 读数 | 复现命令 |
|---|---|---|---|
| anaphase | `black_box_replays_byte_identical_under_fake_clock` | ✅ ok（anaphase lib 337 ok / 0 fail） | `cargo test -p anaphase --lib black_box_replays_byte_identical` |
| helix-mind（组装） | A3 同输入同结果 + A6 跨独立实例 `stable_prefix` 逐字节同（`assemble_context` 12 passed） | ✅ | `cargo test -p helix-mind-api --test assemble_context` |

**未取 / 待做（具名，不静默）**
- **不稳定判据缺口**：上面读数是**函数/单元层**的确定性；**跨轮序列的公共读数（C1 看护项）未取**——同一把尺子量、**不升格为验收读数**、不另造量具；
- **关灯回归（G4-2）未做**：先要定位"关什么灯"的真身坐标（**O10 回写开关**）；`?after=seq` 回放外部读数**未取**（C2，带 `anaphase-helix ADR-0041 (Proposed)` 限定，**不当稳定身份锚**）；
- 双报告仍在 G4 之后才出（**不宣称节能成功**）；(c) 三行与三处未量（C1/C2/C3）原样带入，**不销不补**；数据源仍 Mind `budget_report`。
- 版本 `git rev-parse --short HEAD`：`anaphase-helix 6ba309a` · `helix-mind 7bfcde9`（本条写入前）。

## 补 19 · G4-2 关灯回归（2026-12-15 · 只读定位 + 已有读数）

**① 灯在哪（只读 grep，先定位真身坐标）**
- **O10 回写开关：不存在**（`grep -rn "access" config.toml config.toml.example` 0 命中）⇒
  **具名「不可测」**（不造开关）。相关事实：`update_access_counts()` 在 `helix-mind-retrieval/src/lib.rs:602`，
  调用点 `:220 / :251 / :327`（无条件调），落点 `helix-mind-storage/src/engine.rs:81 bump_access_counts`。
  按口径 O10 回写本身仍是**胶体**（主权归位先于 O10 回写）⇒ **关这盏灯做不到** ⇒ 具名。
- **可用的既有灯 = `HELIX_RECENT_TAIL_N`**（`helix-mind-retrieval/src/lib.rs:97-104`，默认 5、`0`=关）——
  G1 已取两臂读数（5 vs 0）。

**② 关灯前后读数（G1 两臂，已留档 `arm-tail5b.json` / `arm-tail0b.json`）**
| | top 条目 | 命中 | 未命中 | 形状剖面（水果/88/噪音） |
|---|---|---|---|---|
| tail=5 | 69 | 29 | 40 | 58.3% / 37.5% / 28.6% |
| tail=0 | 69 | 29 | 40 | 58.3% / 37.5% / 28.6% |

⇒ **关灯前后读数完全不可区分** ⇒ 按 G1 的判据（"关掉 `HELIX_RECENT_TAIL_N` 后读数应可区分，否则开关未生效（静音仪器）"）
**该灯在本测量里表现为静音** ⇒ **关灯回归 = 红（未通过）**：`HELIX_RECENT_TAIL_N` 在这批查询/这条链上**没有改变任何读数**。
**只登记、不推机理**（不解释是 tail 被 recent_tail 缓存/去重/被检索覆盖，亦不据此改代码）。

**③ C2 限定（随关灯回归带入）**：`trace_id` = 派生 `job_id`，挂 `anaphase-helix ADR-0041 (Proposed)`，**不当稳定身份锚**；
`?after=seq` 可回放外部读数**未取** ⇒ 具名「不可测」，不自补 t4、不改定级。

**④ 边界**：G4-1 的读数（函数/单元层确定性）与 G4-2 的**红**并存 —— 不因关灯红而回改 G4-1；**不宣称节能成功**（双报告 G4 之后才出）；
(c) 三行与 C1/C2/C3 原样带入不销不补；差异只登记不推机理。

## 补 20 · 对补 19 的**更正**（证据等级降级 · 2026-12-15 · append-only，不回改上条）

**① 判决降级**：补 19 写「关灯回归红 / 静音仪器嫌疑」**证据等级不足**，改记为：
**「读数不可区分（**量具未验，待核**）」**。原因：
- 用的两臂是**第 2 次采集**（`tail5b`/`tail0b`）——那次 **env 未留证**（见补 6）⇒ 量具未验、**不得复用**；
- 第 3 次采集两臂**留了证**，但**未做内容级形状剖面** ⇒ 两批**不得拼**。
⇒ 按判据二选一：用第 3 次留证批次**同一量重贴**（本轮**不补跑**）或该量**具名「不可测」**。本轮取后者：**该量具名「不可测」**。

**② 这条红独立具名**（暂名 `G4-2-lamp-unverified`）：**不并入 `B6` 明账红、不计入 TOTAL**；**不销、不冒充绿、不回改 G4-1**。

**③ O10 归位（更正）**：**O10 属 G5，不在 G4 灯集**。`update_access_counts` 坐标
（`helix-mind-retrieval/src/lib.rs:602` 无条件调用；调用点 `:220 / :251 / :327`；落 `helix-mind-storage/src/engine.rs:81`）
只作 **「G5 前置只读观察」**登记；**不判开关、不养成新面、不提前做 G5 回写**；O10 仍**胶体**。

**④ 口径收窄**：补 19 的「完全不可区分」**仅限内容级注入剖面这一量**；
G1 首跑 `choice.top` 层 57/67 与 5 空 / 0 空的差别**只登记、不解释、不推机理**（不写「全部读数无差别」）。

**⑤ G4 出口条件收窄**（**未按流程篇原文直核**）：**唯一未过 = 关灯回归这一格**（且证据等级待核）；
**双报告、预算门禁属 G4 之后的事**，**不并列为 G4 红**；不宣称节能成功。

**⑥ 方向仍待裁**：换灯 / 查因属**改判据形态 ⇒ 走例外审批，人类裁**；**不自行改灯**。
C2 限定（`ADR-0041 Proposed`、不当稳定身份锚、`?after=seq` 未取具名不可测）照旧；(c) 三行与 C1/C2/C3 原样带入，不销不补；G4-1 未全验的收窄不改。

## 补 21 · ② 只读查因：`HELIX_RECENT_TAIL_N` **进入**注入路径（2026-12-15 · 三选一 = 进入）

**结论：进入**（`HELIX_RECENT_TAIL_N` → `merge_recent_tail` → 检索结果 → `AssembleContext.volatile_tail` 注入路径）。

**坐标**
- 定义：`helix-mind-retrieval/src/lib.rs:65` `merge_recent_tail()`；env 读点 `:97-104` `recent_tail_n()`（默认 5，`0`=关）；
- 使用点：`:218`（第一阶段命中路径）、`:249`（共享树路径）——两处都把 `merge_recent_tail(nodes, recent_tail(n), n)` 并进结果；
- 本路径：`helix-mind-api/src/layer3.rs handle_assemble_context` → `retrieval.query(...)`（内部走上面两处）→ `assemble_context(result.nodes,…)` ⇒ **tail 节点会进 `volatile_tail`**；
- 事件具名：`context/inject` 的 `nodes` 计数含 tail 节点（无单独 tail 字段 ⇒ 不是具名；这是读数口径的已知限制）。

**读法（三选一：进入 / 未进入 / 不可测 ⇒ 取「进入」）**：证据是**第 3 次采集（两臂留了 env 凭证）**的 nodes 计数差别：
| 查询 | tail5c nodes | tail0c nodes |
|---|---|---|
| 水果 | **25** | **20** |
| 有哪些水果 | 25 | 20 |
| 水果的分类 | 24 | 20 |
| 说说水果 | 25 | 20 |
⇒ tail=5 比 tail=0 **多 5 个节点**（正是 n=5 的上限）⇒ **灯是活的、确实进入了注入路径**。
两臂 top 集合 24 条里 22 条相同、2 条不同（`88`、`1+1 等于几`）——只登记。

**对补 19/20 的关系**：第 2 次采集两臂「完全一致」**是 env 未留证所致（量具未验）**，不是灯静默；
⇒ 独立红 `G4-2-lamp-unverified` 保持（不销、不并 B6、不计 TOTAL）；**是否换灯/结案/重取读数 = ① / ③，待 owner 裁**（改判据形态 ⇒ 例外审批）。
**不改**：G1 归因（下游截断·节点级 `split("\nCycle")` 仍「已定」）、`RailScope` 定级、O-5 / `budget_tier` / 三层同更。
**复现**：`python3 - <<'PY'` 比较 `/tmp/g1/arm-tail5c.json` 与 `arm-tail0c.json` 的 `nodes` 字段（第 3 次采集，两臂 env 有证）。

## 补 22 · 重贴内容级形状剖面（**第 3 次留证批次**，只读 · 2026-12-15）

**口径**：同一量 = 内容级命中（`nodes.content` 的 `Text[:25]` ∈ 该条注入文本）；分母链不变
（48 查询 − 2 rail（`1+1 等于几`）→ 46 到 LLM → 138 top 条目）；配对仍用 `assistant/usage` 账本（46 配 46，唯一）。
**批次**：`arm-tail5c.json` / `arm-tail0c.json`（`events3/`，两臂 env 有凭证：`ps eww` 见补 19 之前记录）。

| 臂 | 形状 | 查询 | top | 命中 | 未命中 | 命中率 |
|---|---|---|---|---|---|---|
| tail5c | 水果 | 8 | 24 | 14 | 10 | 58.33% |
| tail5c | 88 | 8 | 24 | 9 | 15 | 37.50% |
| tail5c | 噪音 | 7 | 21 | 6 | 15 | 28.57% |
| tail0c | 水果 | 8 | 24 | 14 | 10 | 58.33% |
| tail0c | 88 | 8 | 24 | 9 | 15 | 37.50% |
| tail0c | 噪音 | 7 | 21 | 6 | 15 | 28.57% |

**读数**：内容级剖面**两臂完全相同**（58.33 / 37.50 / 28.57），与第 2 次采集的剖面数**逐格相同**。
**同时**：nodes 层两臂不同（tail5 多 5 个，25 vs 20，见补 21）⇒ 两量各自成立，**只登记、不推机理**（不解释"tail 节点没有贡献命中"）。
**查因结论收窄**：只写「**灯进入注入路径**（nodes 层 25/20，坐标 `lib.rs:65` / `:218` / `:249` → `volatile_tail`）」；
**删**上一轮「第 2 次两臂完全一致是量具未验造成、不是灯静默」的因果说法——**nodes 层 ≠ 内容级剖面，不跨量跨批次推因**。
**独立红 `G4-2-lamp-unverified` 保持不销**；销账 / 结案归 owner（要销红须走链-6 例外审批：触发条件 / 人类确认 / 补偿控制 / 日落日期 / 风险接受 / 回退条件 / 不对称性 + 人类签）。
**复现**：比对 `prompts2.jsonl` 第 47–92 行（第 3 次采集）与 `arm-tail5c.json`/`arm-tail0c.json` 的 `top` 与 `events3/` 的 `assistant/usage`。

## 补 23 · owner 裁「红保留」+ 三条待核观察（只登记，2026-12-15）

**① owner 裁**（原话「我同意 红 保留」）：**`G4-2-lamp-unverified` 保留、带红往下走、不销**；
不并 B6、不计 TOTAL、不冒充绿、**不回改 G4-1**；**不回改 G1 归因**（下游截断·节点级 `split("\nCycle")` 仍「已定」）。
销红须走链-6 例外审批七要素 + owner 签（**本轮未走**）；「结案为无静音仪器红」不做。

**② 三条待核观察（只登记、不推机理、不拿它们解释剖面）**
| # | 观察 | 直核 |
|---|---|---|
| 观察① | `merge_recent_tail` 的 **doc 与实现冲突**：doc（`helix-mind-retrieval/src/lib.rs:59-60`）写「③ **追加在最后**（核心检索结果保持优先级）」；实现（`:69-84`）是**尾巴放最前**（`out.push(t)` 后 `out.extend(nodes)`），且实现上方注释自述"尾巴放最前（2026-12-09 实测后的调整）" | ✅ 直核（本轮读码确认） |
| 观察② | **同形两处实现**：`helix-mind-retrieval/src/assemble.rs::experience_of` 与 anaphase 旧 `run_cycle/mod.rs:264` 的 `split("\nCycle")` 剥离**同形**（两处代码各写一遍） | ✅ 直核（两侧都在） |
| 观察③ | `lib.rs:62-64` 那段「800 字符折叠会把尾巴截掉（N=5 与 N=25 均未进注入文本）」是 **2026-12-09 的历史读数**，与今天（卸盲折叠后）不可直接互引 | ✅ 直核（注释日期） |
⇒ 三条**只登记**；**不修**、**不推机理**、**不用它们解释 58.33/37.50/28.57 剖面**。

**③ 索引轴四件分轴（登记，非本轮工作）**：① 写入侧 FTS5 投影 ② 查询期 `FtsExtractor` ③ `merge_recent_tail` ④ `assemble_context`
—— 本轮量的是 **③④ 的内容级命中**，**①② 一行未动**。
**④ 边界照旧**：双报告 G4 之后才出（不宣称节能成功）· O10 归 G5 · t4 不补 · B6 红不销 · 案卷四件不补 ·
外置台架绿不进验收 · 待证伪推论不改 `RailScope` 定级 · 主权归位先于 O10 回写 · 不预写 ADR / 不冻接口 / 不新建配置 ·
`runtime_fact` 采集＝已落 / 归因＝已定 · CI 待确认不补绿 · 版本以 `git rev-parse --short HEAD` 为准。


## 补 24 · 观察① 拆分：doc 校准已做（只读自决）· 2026-12-15

**观察① 拆两半**：
- **改 doc 使注释与实现一致**（文档一致性校准，只读自决，**已做**）：`merge_recent_tail` doc 原写「③ **追加在最后**（核心检索结果保持优先级）」，
  现改为「③ **尾巴放最前**（2026-12-09 实测后的调整…代价是核心结果优先级让位）」，与实现及实现处注释一致；**行为零改动**。
- **改实现（尾巴最前 → 追加最后）**＝改判据形态 ⇒ **链-6 例外审批 + 人类签**：**不动、不裁**。
**口径更正**：「主权归位先于 O10 回写」前置**已满足**（已归位）；**O10 胶体只是状态标注、不阻塞进 G5**；进 G5 属新格 ⇒ 等 owner 点头（**不自行进**）；「按流程篇该是 G5」**未按流程篇原文直核**。
**裁决落账保持**：`G4-2-lamp-unverified` 保留、带红往下走、不销（不并 B6、不计 TOTAL、不冒充绿、不回改 G4-1；本轮未走链-6、未结案）。
**不拿观察①解释 58.33/37.50/28.57 剖面**；不推机理；不回改 G1 归因。

## 补 25 · 进 G5（owner 已点头）· G5 第一步 = 只读定位（2026-12-15）

**只读定位结果（不改代码、不新建配置、不造开关）**

| 面 | 现状 | 坐标 |
|---|---|---|
| **写侧（已在跑）** | 检索命中后**无条件**批量 `access_count` 自增 | `helix-mind-retrieval/src/lib.rs:602` `update_access_counts()`；调用点 `:220 / :251 / :327`；落 `helix-mind-storage/src/engine.rs:81 bump_access_counts` |
| 该动作的自述 | 逐字：「F3 (P2a 前置修复): batch the access-count bump into a single transaction (atomic SQL increment) instead of a per-node Critical write. **Soft signal, not the truth source** — durability deliberately relaxed.」 | `lib.rs:600-601` |
| **读侧消费** | **只有一处**：临终统计（`let total_access = …n.access_count…sum()`） | `helix-mind-reincarnation/src/sunset.rs:21` |
| **读侧 → W 回写（O10 本身）** | **未实装**：仓内**没有**"读 `access_count` → 改 `W`/权重"的路径（grep `access_count` 非存储/非测试命中只有上面两处） | 无坐标 |
| 配置键 | `access` 相关键在 `config.toml` / `config.toml.example` **0 命中**（此前已直核） | — |

⇒ **G5 的实况**：**写侧在跑、读侧只做统计、O10 的"回写"半边未实装**（与「O10 仍是胶体」的口径一致）。
**本轮不改代码、不新建配置、不造开关**；任何改动另起一轮。

**精度**：进 G5 后**双报告的时间条件到了**，但**出具条件（预算门禁就位）单独核、不因进格自动具备** ⇒ **不宣称节能成功**。
`G4-2-lamp-unverified` **保留**（不并 B6、不计 TOTAL、不回改 G4-1 与 G1 归因）；三条观察与索引轴四件分轴照旧只登记；
不拿观察①解释剖面、不补跑、不造量具。
**D 层/原则 10 仍悬**：翻面声明里已写死「不视为原则 10 三层同更已完成」；若 G5 后续涉生态级变更，**D 层 Supersede 与三层同更仍悬着**，不提前动。
**版本**：`git rev-parse --short HEAD` 为准（本条写入前 helix-mind = `a4f3879`；anaphase = `6ba309a`，未改）。

## 补 26 · 对补 25 的措辞更正（2026-12-15 · append-only）

**撤回「二选一」框法**（上一条我写的「做最小回写 / 记为前置不满足带红停在这里」**收回**）：
本轮**不新造红、不新造待裁项、不开工**；状态「**已归位**」不变；**`G4-2-lamp-unverified` 仍是唯一独立红**。

**「O10 回写未实装」= 既有胶体状态的直核凭证**（不是缺口、不是红）：
无坐标、无配置键、无判据 ⇒ 按「**无治理 = 未实现**」与「**克制：默认不做**」，它**正确地不存在**。
（补 25 的只读坐标与注释照录保留；不补跑、不造量具。）

**若将来要建「读 `access_count` → 改 `W`」**：属检索策略/权重语义变更 ⇒ 原则 3（决定权归 Mind）+ 原则 10 三层同更 +
翻面声明「D 层 Supersede 另走、不视为三层同更已完成」⇒ **链-6 例外审批七要素 + 人类签**；本轮**只出提议**，
不预写 ADR / 不冻接口 / 不新建配置 / 不改代码。

**写侧无条件调用（`:220/:251/:327`）配 "durability deliberately relaxed"**：只登记（可靠性降级显式；
「可配置/可回退」**无证据**）⇒ 不推机理、不养成新面、**不拿它解释 58.33/37.50/28.57 剖面或任何读数**。

**双报告出具条件（预算门禁就位）若要核** ⇒ **另起只读一轮**，不因进 G5 自动建门禁；不宣称节能成功。

## 补 27 · K15/K14 只读定位（2026-12-16 · 自治段）

**K15（会话身份）：自治=判据+观察态；改文件命名键=升级（未做）**
- 容器锚 **已存在**：`session_events/query.rs:132` 的 `conversation_id`；分组函数 `group_into_conversations()` `query.rs:483`。
- **发现：A 路判据曾在仓里，但从未作为测试跑** —— `session_events/query_tests.rs:584 k15_a_route_groups_periods_by_conversation`
  **没有 `#[test]`**（编译警告 "function … is never used"）⇒ 补齐 `#[test]`（自治段，只加判据，零产品行为）。
  读数：`cargo test -p anaphase --lib k15_a_route` ⇒ **1 passed**；**变异真跑**：把分组键换成 `period_id` ⇒ **红**
  （`应有 3 组，实得 [r2, c1, r1, t1]`）；anaphase 行预算门 PASS。
- 目标判据 `k15_target_one_episode_lands_in_one_file` 仍 `#[ignore]`（`tests/session_convergence.rs:451`，属 **B 路/升级段**，不动）。
- **限定照录**：`anaphase-helix ADR-0053 (Proposed)`／`ADR-0041 (Proposed)` 仍 Proposed，**不当稳定身份锚**、**不冒充已解**。

**K14（`/api/sessions` limit 静默截断）**
- 在跑：`anaphase-helix/src/main.rs:174` 与 `:259` 各一处 `unwrap_or(50)`（limit 默认 50 ⇒ 磁盘 91 只回 50）。
- **Cellrix 侧消费者已不存在**：`Cellrix/web/src/routes.rs:118` 随 `web/` 于 `725c66f` 删除。
- **本轮未改**（K14 属自治但其"修法 = 分页或不截断"涉及行为面 ⇒ 不自行改；只登记坐标与消费者已删）。
