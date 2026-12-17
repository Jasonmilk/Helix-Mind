# 只读习惯基线（临时测试运行，非真实用量）

> 根据 `PROPOSAL-sa-core-cost-aware-paths-2026-12-17.md` 的“先量再建”：
> 先对已有的 session-events 做一次只读统计，不改行为。
> 数据来自 2026-12-17 的 `/tmp/lode-live-*` 调试运行，**不是真实生活**。

## 数据覆盖

- 7 个临时事件目录、**35 个 period**，包含不同模型/提示/短链测试。
- 可读字段：`turn/end.impasse` / `.verdict` / `.success`、`context/inject.choice.top`、
  `injected_chars`、`tool/call`。
- **当时 `mode` / `impasse_depth` 不在事件里**，无法统计 Skilled/Anchor/Imagination
  的实际分布——这是一个工具缺口，不是结论。**2026-12-17 晚已补只读观测，见下。**

## 原始读数

- `turn/end`：`impasse=true` **1 / 35**；其余 34 个无 impasse。
- `verdict`：Met 24 · Unmet 3 · None 8。
- `context/inject`：35 次；有 top 激活的 27 次，top-1 节点 ID 只有 8 个不同值；
  出现最多的同一个 top-1 ID 出现 16 / 27 次（约 59%）。
  - 这些测试常重复用同一批 fixture 记忆/同一类任务，**不能拿 59% 当真实路径依赖证据**。
- `injected_chars` 均值约 300–530（分目录），波动来自注入预算/旧节点。

按目录粗看：`lode-live-autoloop-20261217` 11 个 period 中 1 个 impasse；
其余目录 0 个。没有一次 Anchor/Imagination 的分布可读（因为没记录 mode）。

## 能得出的结论

1. **目前没有足够数据证明“Helix 已经因为熟路变老顽固”**，也没有数据证明没有。
2. 最值得担心的出口信号（impasse）在调试样本里极少出现，但我们没有 mode/depth，
   不能判断是“确实没过困境”还是“困境识别器太钝”。
3. 先补的应是 **只读观测字段**（如 mode / impasse_depth 的既有值进事件），
   而不是马上改 SA-Core 的检索/升档规则。这符合“先量再建”。

## 不建议的做法

- 不按 35 个测试 period 的 top-1 59% 去增加探索比例——样本/夹具不配。
- 不在没有 mode/impasse_depth 记录前，宣称三档模式“已经有效”。
- 不把这项统计当真实行为基准；它只是验证了可从事件里读到哪些数。

## 2026-12-17 晚补：观测已就位

- anaphase 的 `context/inject.choice` 现带只读遥测：
  `memory_impasse_level`、`memory_effective_mode`、`memory_suggested_mode`。
  来源是 `QueryResult.impasse_level` 和其 `provenance`（不是估算值）；
  没有查询结果时字段不出现（不是伪造 0）。
- 没有改变检索、排序、升档或预算；golden 快照测试未变。
- 之后的真实运行才能回答：impasse 是否太少、是否该升档、路径集中度是否过高。
- 证据：`completed_turn_is_recorded_as_conversation_tail` 断言事件里有
  `memory_impasse_level: 2` 与 `memory_effective_mode: "Anchor"`；
  `run_cycle_pipeline` 22 passed、snapshot golden 5 passed、行预算 rc=0。
- **真服务 smoke（2026-12-17 晚）**：`/tmp/lode-live-telemetry-20261217`，
  真 Mind + anaphase + 一次 `/v1/chat`（`agnes-2.5-flash`，1.25s）。
  `context/inject.choice` 实际读到：`memory_impasse_level=0`、
  `memory_effective_mode=ANCHOR`、`memory_suggested_mode=ANCHOR`（2 个 period 都一样）。
  注意：这两个 mode 字段来自 **`MemoryAdapter::query` 的 provenance**，不是
  `handle_assemble_context` 的 `Skilled` 调用；不要把两者混读。

## 静态阅读补充：当前 impasse 只认“空结果”

`helix-mind-retrieval/src/lib.rs` 的查询结束时：

- `all_node_ids.is_empty()` ⇒ 调 `adjust_impasse(1)`，返回非零 impasse；
- **只要有任意节点** ⇒ 调 `adjust_impasse(-1)`，`impasse_level = None`。

也就是说，现有 `memory_impasse_level` 只能发现“没有任何 retrievable 节点”，
**发现不了“节点有、但内容错了/互相矛盾/语境变了”**。这与我们前面说的
“老顽固不是没有路，而是旧路仍被选中”是同一个盲区。

所以看到 `memory_impasse_level=0` 不能推断“没问题”；它只说明这次不是空结果。
下一步的可测信号必须包含“复用前再验”（条件不符/反证/结果偏差），
不能只靠 impasse 升档。

更进一步（同一静态读）：

- `is_impasse_triggered()` 在非空但 `<3` 个节点时也返回 true；
  但它只是让查询**不提前 return、继续 Stage 2/3**，没有调用 `adjust_impasse(1)`。
- 因为 Stage 1 的节点已经在 `all_node_ids` 里，最后 `all_node_ids.is_empty()` 为
  false ⇒ 仍返回 `impasse_level=None` 并 `adjust_impasse(-1)`。
- 所以“结果太少”这个检查目前不会让遥测进入非零 impasse，也基本不会让
  `current_impasse` 上升；它只是多试后面的阶段。

**结论：现有 impasse 读数只能用来看“最终是不是 0 个节点”，不能当质量评估。**
如果要让它成为“该探索/该升档”的信号，需要改行为（待 owner 确认），
或者另做“再验证/反证”信号——现在两者都没做。
