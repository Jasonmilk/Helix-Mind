# Lodestone 对话线 · 现状与下一步（2026-12-17）

> 这是一次盘点，不是新裁决。决定仍以 `consensus-ledger.md` C-092…C-095 和
> `PROPOSAL`/`CONCLUSION` 为准。**这条线没有全部做完**；下面把“已真做”和“还差”分开。
> **2026-12-17 晚的生态进度与下一程计划**：`next-arc-plan.md`（P0 先做
> conversation ↔ card 绑定，再做当前卡进入 `AssembleContext`）。

## 已落地（有代码 / 有测试）

- **方向**：一次经历会话 = 一张 Lodestone 卡；话题/片为根磁石；历史=WAL/time+DAG，
  当前态=Lodestone，读深=`lodes`/`lode`/`body`（**不是** Helix 记忆层 L0–L3）。
  `aligned` 由 Helix 自签；阈值只是提示；确定性 ops 由 Mind 工具执行。见 C-092/C-094。
- **Mind 卡存储**（`helix-mind-storage/src/lodestone.rs`）：
  `add_lode` / `absorb` / `converge` / `self_sign` / `compress` / `move_pointer`；
  `lodes` 做 journal 审计，`pointers.json` 放指针；Lodestone 文档本身不改协议。
  mddag v2.0-draft 参考实现，git 依赖 pin 到 `b1206df…`。
- **gRPC 最小契约**：`LodestoneList/Read/Apply`；`storage.lodestone_dir` 默认
  `./data/lodestone`；真服务 + 真 store 的整链测试通过。
- **anaphase 接入**：`MemoryAdapter::lodestone` → `GrpcMindAdapter`；pipeline 的
  `lodestone` builtin；工具调用走普通 `tool/call`、`tool/result` 证据；
  不新增端口。
- **短引用（C-095）**：lode 有 Mind 侧 `@rN` handle（`handles.json` 是别名表，
  非事实源）；`add_lode`/`read lodes` 回 handles；后续 `slug`/`topic` 可原样填。
  真 LLM（Agnes 2.5 flash）实测：用 `@r1/@r2` 完成 6 个调用、`verdict=Met`。
- **门槛读数**：`LodestoneApplyResult.accepted_revisions`（journal 成功 `absorb` 条数）。
  只是读数，不是门，未改状态机。
- **自动接续（2026-12-17 晚）**：`AgentLoop::run_cycle_continued` 按 ReAct /
  Agents-SDK 循环结构，在工具结果出来后自动再推理；`/v1/chat` 的 JSON 与 SSE 都接。
  真 Agnes 2.5 flash 实测：2 个 add_lode → 自动续 6 个调用 → 无工具调用即停，无需手工
  “继续”，约 20s、`success=true`、`impasse=false`。见 `lodestone-auto-continuation.md`。
- **真 LLM 记录（临时环境、非 CI）**：coder-3b、agnes-3.0-flash、 Agnes-2.5-flash、
  本地 Qwen3.8-27B；都有 8 步/6 步全 ok 的轮次；换模型与换提示的读数都保存了。
- **本次盘点的代码快照**：`helix-mind c7b64cd`、`anaphase-helix 8118b86`（含自动接续）；
  合拢屏 rc=0、未闭合段 0、7 仓 dirty=0；两仓 CI success（自动接续前的最近一次）。

## 未完成 / 需要收口

| # | 缺口 | 现在到哪 | 收口判据 |
|---|---|---|---|
| 1 | **自动接续的血缘规则** | 已把续接 period 的 `context/inject.resume_from` 指向上一轮（`resume_period`）；外层 `/v1/chat` 仍返回原 job_id + 最后 period_id，UI/恢复未验。 | 验证 UI 按 period 链取；不让中间轮变成散落的根。 |
| 2 | **conversation 写方 A** | **Mind + anaphase 接线已落，真服务 smoke 通过**：`/v1/agent/snapshot` 的 `projection.conversation` 已带 driver/helix 两条；`/v1/chat` 可传可选 `turn_key`；Cellrix 自己的 `unprojected_marks` 测试也证明有投影后该标记消失；**只剩完整 TUI/前端人工看屏**。见 `conversation-writer-anaphase-wiring.md`。 | 人工启动完整 Cellrix UI 看一次 `[chat:unprojected]` 消失。 |
| 3 | **阈值后的动作** | 只有 `accepted_revisions` 读数；没有“达到阈值提示”或可配置门槛。 | 读数可见；门槛是 Helix 提示，不是硬门；不自动 `converge`。 |
| 4 | **跨会话 / 长期主题卡** | **P0 第一刀已落**：conversation → 一张 card 的 1:1 绑定 + `ConversationCard` 最小查询（见 `conversation-card-binding.md`）；仍没有 `library`/index、长期卡和跨会话召回。 | 人被选定 → 直读；自忆走候选/索引；长期主题卡按 card id/path 可寻址。 |
| 5 | **接进 Helix 真正的记忆层** | **P1 已落且真服务双轮 smoke 通过**：有 binding 的当前卡 `lodes` 进既有 `AssembleContext`；第二轮 0 工具调用，实际 prompt 里有 `[current card: ... — lodes]` 并答出话题。跨会话取回还未做；**SA-Core 熟路权重是否该作为旧记忆/召回入口未裁**（owner 质疑，见 `sa-core-habit-open-question.md`）。 | 先与 owner 研讨 SA-Core；library/长期卡的不阻塞部分可先做。 |
| 6 | **短引用的边界** | 只有 lode `@rN`；card 路径仍需写；time+DAG 的边/事件 id 仍未接。 | card handle、边/事件 handle 若要加，继续用 Mind 侧 alias，不改 Lodestone 协议。 |
| 7 | **人类补签** | `self_sign` 只接受 `signer=helix`；可选的人类补签没有 action path。 | 人类补签是另一路径，不是 aligned 的前置门；不得伪装人类签名。 |
| 8 | **真 LLM 验收** | 全在 `/tmp` 的临时运行，非 CI；`success=true` 只意味着工具执行/检查通过，不等于目标完成或答案正确（3B 自然语言探针已抓到反例）。 | 固化成可重复的 live case；区分“给了步骤”“自主计划”“答对”。 |
| 9 | **工程约束** | 1) mddag git 依赖有一次 GitHub 拉取瞬时失败（重试成功）；2) anaphase 行预算到顶；3) 自动接续默认无轮数上限（owner 纠正），已有“任意已见 signature 重复”（含 A→B→A）无进展刹车；token/时长/用户取消还没做。 | 依赖要有可复现兜底；补按需预算与取消（不用隐藏常数）；事件流边界仍需收口。 |

## 下一步（见 `next-arc-plan.md`）

**P0 conversation ↔ card 绑定 + 最小枚举 → P1 当前卡进 `AssembleContext` →
真实用过 → P2 library + 第一张长期卡 → 阈值/安全/补签。**

**待 owner 裁决：0。** 这些都是工程实施与验证项；没有新的项目级规则需要 owner 签。
