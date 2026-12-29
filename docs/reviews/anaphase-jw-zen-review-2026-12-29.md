# Anaphase-Helix `rs` 架构与设计 · JW-Zen 审视（2026-12-29 · 只读）

- **状态**：`READ_ONLY_REVIEW`；不是施工令、不是新架构定案、不是确认「已符合 JW-Zen」。
- **审视依据**：Accountable 指定的 [JW-Zen 工程哲学 v4](</Users/jason/Developer/Jasonmilk/临时资料存放/JW-Zen 工程哲学-v4.md>)（189 行，2026-12-20；含 JM-Zen 设计模块与链-1..6）。
- **事实底座**：[Anaphase-Helix 现状解剖](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/anaphase-helix-rs-anatomy-2026-12-28.md)
  （branch `rs`，HEAD `d25f713`，本地只读）。**没有改 Anaphase 文件；本稿成稿时没有跑 `cargo test`**
  （后续只读尝试见下方补记与基线报告）。
- **后续补记（2026-12-29；先只读拼图，后按裁决实施）**：Accountable「同意! 执行!」后已完成三块拼图并另立报告：
  [只读基线：cargo test 尝试 + 变化共现](anaphase-baseline-readonly-2026-12-29.md)、
  [跨仓盘点](anaphase-crossrepo-inventory-2026-12-29.md)、
  [waiver / K-033 选项](anaphase-waiver-k033-options-2026-12-29.md)。
  **后续已闭环：9 个既有失败按独立提交修复；最终全量 exit 0，56 个测试目标
  599 passed / 0 failed / 11 ignored（单次运行）。见 [最终 0-failure 基线](anaphase-final-0failure-baseline-2026-12-29.md)；
  修复前清单与诊断见 [只读诊断](anaphase-run-cycle-pipeline-failures-diagnosis-2026-12-29.md)。**
  §3 第 5 条“未开始”由盘点取代；本稿其余判断不改。

## 0. JW-Zen 版本：owner 已确认 v4 为最新，HANDOFF 已改为历史存档

**Accountable 2026-12-29 已确认：`JW-Zen 工程哲学-v4.md` 是目前最新的。** 本稿据此以 v4 为判据。
并在 **2026-12-29 授权**做最小单源收口：`docs/helixECO/handoff/HANDOFF.md:91` 的 v1 段已降为
“**历史存档（已被 v4 取代）**”，顶部加 v4 指针；旧正文与《已裁定项表》保留不动。
旧 v1 段仍缺少 v4 的 JM-Zen 设计模块、链-1/4/5/6 等，已不再自称当前“唯一源”；
**未清理前不能把旧 v1 当当前判据，也不能再声称两套同名“唯一源”。**

⇒ **按第一个结构原则“事实单源”**：

- 版本权威已由 Accountable 确认（v4 最新）；HANDOFF 的 v1 段已按授权改为历史存档并指向 v4；
  v1 正文未删，供追溯。
- 本稿引 v4 作判据；旧 v1 的已裁定项不能当 v4 新增项的授权，需时另按 v4 对齐。

> JW-Zen 链-1：实践 > 前沿 > 推演；链-2：运行事实 > 确定性 > 事实单源 > 职责单一 > 解耦 > 复用 > 按需 > 极致节能；
> 链-5：意图 > 克制 > 一致 > 层次 > 精确；链-6：必要性 > 可靠性 > 体验完整性 > 工程优雅 > 极致节能。

## 1. 按 v4 六原则对账 Anaphase（事实来自 12-28 解剖）

| v4 原则 | 事实（file:line） | 判读 |
|---|---|---|
| **事实单源** | 记忆事实=`Helix-Mind WAL`、执行事实=`Anaphase ledger+evidence`、过程=`stage events`、展示=`AgentSnapshot` 投影——分层本身是对的；**但** `HANDOFF.md:91` 的 JW-Zen 与 v4 并存；**且** 8 条过期 CI-6 waiver 仍 `PASS`（`ci/baseline.toml:16-70`，`check_line_budget.py:1017` budget=None，`expired_note` 只在失败路径 `:964` 打印） | 数据分层 OK；**规范源和门禁判词不自洽**。先修“事实/显示/门禁”的谎绿问题，否则后面的“合规”都无意义 |
| **职责单一** | `main.rs` 1674 行：`main` 自身 `12–947`，含 **20 路由**（`103–546` 起内联 handler）、鉴权、daemon 循环、双入口；`build_agent` `960–1208`；`run_stdio_mode` `1212–1410`；identity `1413–1605`。`run_cycle/mod.rs` 1564 行：7 态引擎之外还有 snapshot 类型、fold/L2、AgentContext、20+ builder、episode/wakeup、HITL mirror、read 指令、structured execute | 两文件都**不只藏一个可命名的变化决策**：HTTP 接口形态 / daemon 生命周期 / 组装 / identity；状态机 / 注入预算 / 快照 / 唤醒 / 执行安全都混在同文件。** 这是“按变化轴拆分”的候选，不是按功能步骤拆 |
| **依赖解耦** | 31 个库里模块中，静态依赖只有**一个环：`ci144 ↔ run_cycle`**（`ci144/mod.rs:245,410` 用 `run_cycle::AgentSnapshot`；`run_cycle/mod.rs:156,284,1487…` 用 `ci144::AgentEvent`）。`run_cycle` 直引 22 个其它顶层模块（含 `session_events`、`health`、`model_routing`、`ci144`）；`pipeline` 直引 `adapters/hitl/irreversible/security` | transport 不应依赖 engine 的 snapshot 类型；engine 也不应直接发 transport 事件类型。**环是事实**，但“怎么破”要另裁（候选：把共享 DTO 移到一个稳定契约模块/以中性投影跨边界；不授权新建 crate） |
| **复用** | `job_id` 是输入衍生的 trace join，不是一次运行的 Job；`TtJob` 只是 pipeline 调用的信封（`contract/mod.rs:51-56`），无状态/owner/stop；`EventRing` 是过程环不是调度器；`WakeupAlarm` 是按交互看表的 Mind agenda 闹钟，非通用 `watch_due` | **不能把 `Anaphase` 现成代码原样切出一个 `helix-runtime`**。先复用**契约**，不共享可变状态；`helix-runtime` 仅未来概念名，未批为包/新仓。三同（同变化轴/所有权/生命周期）不够就不得升实现复用 |
| **按需** | `main` 无默认启动 cycle；`check_wakeup` 只在 `run_cycle` 入口 (`run_cycle/mod.rs:995`)，交互外不自己醒；`WakeupAlarm` 不是后台 timer | 这一点符合“无触发不执行”。未来不得用“常驻右脑/轮询”倒退回默认刷新；任何新增触发要显式可验证 |
| **极致节能** | 本次只读审查**没有**预算/双报告/负载下降读数；`ci/check_line_budget` 也不是碳/资源预算 | **UNMEASURABLE**（缺预算字段、双报告、门禁读数）。不得声称节能成功；也不得因为“没测”而擅自新建测量框架 |

## 2. 设计冲突：先按链-5 看“为什么做”，再按链-6 看“是否值得动”

- **链-5 意图**：把 `Anaphase` 当运行中的身体，不是要把它改造成通用内核或新框架。`main`/`run_cycle`
  目前的工作方式有事实可解释（daemon、stdio 复用同一装配；状态机有状态依赖），但“混在单文件”
  不是不可变的意图——是长出来的结构。
- **链-5 克制**：在没有解决 JW-Zen 源冲突、过期 waiver 假绿、K-033 裁决、P2 独立复核前，
  **不启动大重构**。先把可以删的冗余/不实判词清掉，再谈拆。
- **链-5 一致**：术语分仓（`Helix-Mind WAL` / `Anaphase ledger+evidence` / `stage events` / snapshot 投影）
  目前方向清楚；不要再造一个“第二本账”的 `helix-runtime` 状态或“第二份状态机”。
- **链-6 必要性/可靠性**：可靠性底线不是“先搭个框架”，是
  ①过期 waiver 不再假绿；②K-033 的两条相反终判有 owner 裁决；③真实 gate 无被默默绕过。
  **这些优先于工程优雅（拆文件/拆环）。**
- **链-6 体验完整性**：当前 HITL 生产默认 `Unavailable`（`run_cycle/mod.rs:625`），高风险只会
  fail-closed；不能声称“已有人类确认体验”。
- **链-6 工程优雅**：拆 `main` / `run_cycle`、解 `ci144↔run_cycle` 只有在前述项之后；
  且遵循“复用层级”：能改契约/移动类型解决，不先新建 crate。
- **链-6 极致节能**：预算/双报告未建，未测；不可拿“省 token”自吹。

## 3. 建议的收口顺序（建议，不是施工令）

1. **Owner 裁定 JW-Zen 版本**：把 v4 定为唯一源（或走链-6 例外/正式迁移）；
   否则别再让两份都自称“唯一源/权威”。这一步只由人类签。
2. **修“假绿”与“两义”**：过期 CI-6 waiver 静默 PASS（事实单源/可靠性）、K-033 的两条相反安全终判
   （确定性/职责单一）、真实 HITL 通道未接（事实与实际声称）。这些不是重构。
3. **P2 独立轻复核已做**（首轮 `REQUEST_CHANGES` → 修复 → 复审 `PASS_WITH_NOTES`）；**Gate 2 已窄签**
   （Accountable 2026-12-29，仅 P2 内存语义）；**仍不进 P3**。
4. **然后才选边界手术的一刀**：按“隐藏的变化决策”拆 `main.rs` / `run_cycle/mod.rs` 的候选，
   或先解 `ci144 ↔ run_cycle`（具体方案需新 ADR；**不提前建 `helix-runtime` 包、不拆多仓**）。
   每刀必须有：意图、可测行为不变的回归、谁负责、回退开关（链-5/链-6）。
5. **`Tuck / Tentacle` 只读盘点**是另一条线（为 CallerVerify / 外部来客防注入）；**成稿时未开始，
   2026-12-29 后续已完成**，见 [跨仓盘点](anaphase-crossrepo-inventory-2026-12-29.md)。
   在盘点前不把它们写成“已支持出站守门/读写分离”。不可与第 4 步混装成一个“重构”。

## 4. 不该做 / 未声称

- 不改 Anaphase，不新建 crate/repo/workspace，不宣布“架构合规”或“已验收”。
- 不把本文的候选（拆文件、移 DTO、公共投影）当已批方案；不触碰现有 `AgentEvent`/`AgentSnapshot` 契约。
- 不把旧 `HANDOFF` 的 v1 内容当 v4；不以 `Cargo test`/`cargo test --all-targets` 未跑为通过。
- 不用 Linux/K8s 类比；本审视只看当前源码与已给的 JW-Zen v4。
