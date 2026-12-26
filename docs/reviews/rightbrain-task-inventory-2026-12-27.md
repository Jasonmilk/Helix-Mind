# P0 清点 · Task / Job / 事件 / 计时原语（2026-12-27）

- **状态**：`P0 FINDINGS`（只读清点；不是 schema 定稿、不是 O3 裁决、不是实施授权）。
- **对应计划**：`docs/PLAN-operating-substrate-2026-12-27.md` §4 P0。
- **清点时点**：helix-mind HEAD `85739b3`；anaphase-helix HEAD `d25f713`（本地 checkout）。
- **目的**：在写 P1 合同前，先确认生态**已经有什么**，避免再造 Task/job/事件/计时；并把名字冲突显性化。

## 0. 结论先行

1. **生态已有两套 Task 模型，但都不是本计划说的“运行时 Task”**：
   - `helix-mind-core::tasks::TaskNode`：记忆/个人任务 DAG 的数据模型（**只被导出，未见消费**）；
   - `anaphase-helix::task_dag::TaskDag`：任务分支知识树（**只被 `pub mod`，未见消费者；文档还写“待建”**）。
2. **已有 WorkItem DAG 提案被裁定“暂不造”**（2026-10-10），字段是 `deps/prio/class/blocks`，是工作管理提案，不是运行时 Job 调度；不可偷偷复活成 Task Runtime。
3. **名字必须隔离**：`anaphase:job_id` 已经有一个“由输入派生”的确定 id（`run-<fnv64>`）；`period_id` 是经历流身份。**我们的 Job 不能裸叫 `job_id`，新 Task 也不能裸叫 `TaskNode`。**
4. **没有找到叫 “Session DAG” 的现有实现**（只在本计划文本出现）；P1 不得把它当作既有原语引用，先不要用它。
5. **`stage events` 是过程记录，不是控制总线/调度器**（ADR-0019 D1）；它可以作为过程落点候选，但不能“因为叫事件”就当 Job runtime 的 timer/scheduler。
6. **WAL 是 Helix-Mind 的唯一事实源**（append-only+fsync+BLAKE3）；在 O3/O3-B 未裁前不能自写它。
7. **`ana_wakeup` 是既有预约闹钟**（P10d/ADR-0032），但它是按交互周期看表、给 Mind 议程用；不是任意 Job 的 `watch_due` 调度器，不能原样冒充我们的 watchdog。
8. **Gantt/Timeline 没有生产实现**：只在计划里和 `rightbrain_gate` 的内存 `gantt_projection()` 里出现；不是已有原语。

## 1. 证据表

| 名称 | 位置 | 实情 | P0 判定 |
|---|---|---|---|
| `TaskNode`（Helix-Mind） | `helix-mind/crates/helix-mind-core/src/tasks.rs:20-38`；`lib.rs:16,32-34`；`docs/spec/data-contract.md:119` | `task_id: Uuid`、`task_type`、`status`、`priority: u8 (1–10)`、估计/实际 effort、context snapshot、created/started/completed；status=`Planning/InProgress/Blocked/Completed/Abandoned`。只导出，未见其他消费者（除文档/自身）。 | **不是 runtime Task**；没有 owner/acceptance/step/current checkpoint/`failed/cancelled`；不直接复用，可借鉴字段与陷阱。 |
| `TaskDag`（Anaphase） | `anaphase-helix/src/task_dag.rs:19-41`；`src/lib.rs:17` | 节点是 `TaskRoot/SubTask/Leaf`，字段 `id, branch_name, intent, kind, knowledge_ref, created_at`；用 `Uuid::new_v4` 与 `Utc::now`。只在 `lib.rs` 导出，未见其他调用；docs 仍标“待建”。 | **不是 runtime Task**；是任务分支知识树。不能拿来做 Task 状态机。 |
| WorkItem DAG 提案 | `helix-mind/docs/helixECO/proposals/PROPOSAL-workitem-dag.md:1-79` | 2026-10-10 人类问“命令登记、DAG/优先级/阻塞”；结论“**暂不造**”；已有 5 个任务载体；字段 `deps/prio/class/blocks`；三条红线（视图不是新真相等）。 | 不可把“工作项/依赖/优先级”偷偷变成本计划的 RuntimeTask。若 P1 想用 `deps`，需明确是否属于该提案解冻。 |
| `anaphase:job_id` | `anaphase-helix/src/contract/mod.rs:426-429`（`derive_job_id`）；`src/contract/mod.rs:52`（字段）；`src/session_events/...` | `run-<016x>`，由输入串 FNV-64 派生；同输入同 id；跨周期可重、已由 ADR-0041 的 `period_id` 修正身份。 | **不能当本计划 Job 的 id**；本计划的 JobRun id 要唯一到一次执行，且不与派生 `job_id` 混。 |
| `period_id` | ADR-0041 `anaphase-helix/docs/decisions/ADR-0041-period-identity.md:1`；`session_events` query 多处 | 周期/事件流的身份键，进入 ledger/trace join；当前查询明确 `is_period_id` 只认 period。 | 我们的 Task/Event 不是 period；不能拿 period_id 当 Task/Job id。 |
| `stage events` | `anaphase-helix/src/session_events/`；`docs/decisions/ADR-0019-stage-event-bus.md:7-30` | `EventRing`: append-only `Seq` 过程事件；**不是控制流、无订阅/推送**；cap 满拒绝并计 dropped，不重写。 | 可作为过程落点候选；**不是调度器**；P1 必须定义 TimerDue 由谁提供。 |
| WAL | `helix-mind/crates/helix-mind-wal/src/lib.rs`；`VISION-DETAILS.md:23,61,157` | append-only + fsync + BLAKE3 哈希链；唯一事实源；WAL 不单独存 timestamp（时间在 payload/metadata）。 | O3 未裁前**不写**；不是我们的 runtime event log。 |
| `Session DAG` | 全仓搜索只命中本计划文本（无其他 `.rs`/`.md` 原语） | 没有可复用实现/规格；不是已有术语。 | **不采用**；P1 若需要，另命名并说明，不许冒充既有。 |
| `ana_wakeup` | `helix-mind/crates/helix-mind-api/src/alarm.rs`；`layer3.rs:384-...`；`helix-mind:ADR-0032`；`anaphase-helix/docs/PLAN.md:45` | 预约制闹钟，将 due alarm 原子 claim；按交互周期看表（Anaphase 侧），用于 Mind agenda 的唤醒；不是任意 Job 的 `watch_due`。 | 可借鉴“显式 due/claim”语义，**不可原样当 watch_due**。 |
| Gantt/Timeline 生产实现 | 全仓 `rg` 只命中计划、档案和 `prototypes/rightbrain_gate/README.md` 的 `gantt_projection` | 没有生产实现；`gantt_projection` 是内存函数。 | 不是先行原语；P1 不宣称已有。 |
| `Task` 的**无消费**证据 | `TaskNode` 只出现于 tasks.rs、lib.rs、data-contract、task_dag.rs；`TaskStatus` 只在 tasks.rs/lib.rs；`TaskDag` 只在 task_dag.rs/lib.rs | 这些都是 definitions/exports/spec，**未找到运行路径调用**。 | 不能称“已有 runtime Task 已铺好”；它们属于休眠/未接线模型。 |

### 时间与历史

- `helix-mind-core/src/tasks.rs`：最后改动 `ebc3765 2026-05-26 Phase 0: freeze data model for v3.3`。
- `anaphase-helix/src/task_dag.rs`：最后改动 `c9e113b 2026-08-28 feat(p10c): T2 …`，但文档仍把 `task_dag.rs` 写“待建”。
- `PROPOSAL-workitem-dag.md`：日期 2026-10-10，明确“暂不造”，另有 `todo-ready.sh` 租客。

## 2. 对 P1 的直接影响（不是定稿）

- **新增/入名的建议**（待 Accountable 确认）：
  - `RuntimeTask`（或 `RunTask`）——本计划的 Task；
  - `RuntimeJob`/`RunJob`——v4 Job 的 runtime 实例，id 与 `anaphase:job_id` 隔离；
  - `RuntimeEvent` + `Timeline`（只读投影）；不要用 “Session DAG” 这个词。
  - 旧的 `TaskNode`/`TaskDag`/WorkItem 一律不改、不重命名、不借壳。
- **priority 冲突**：现有 `TaskNode.priority` 是 **1–10（1 lowest）**；本计划暂写 `P0|P1|P2`。P1 必须决定
  runtime 用 `dispatch_priority_rank` 等独立名字/尺度，**不要挪用 TaskNode.priority**；且不自动抢占。
- **`state_revision`**：P1 按 per-object（`task_revision`/`job_revision`）定稿（计划已写）；现有 TaskNode
  的 `actual_effort` 不是版本号。不要把 memory TaskNode 的字段当 runtime revision。
- **`Task` 状态**：旧 TaskNode 没有 `failed/cancelled`，有 `Abandoned`；我们计划新增 `failed/cancelled`
  并为 done 附 `completion_evidence_refs`——**不能直接复用旧枚举**。
- **Timer**：`ana_wakeup` 不是我们的定时器。P1 必须决定 watch_due 的具体来源与 FakeClock；
  不能只说“接一个 timer”然后借用 `ana_wakeup` 的名字。
- **Event kind 词典**：P1 必须落地两计划共用的 process/fact 词典（含 `switch_changed`、`escalate_held`）；
  `stage events` 是候选过程层，不是控制流。

## 3. 基线捕获（P0 必做）

- 已写 `docs/reviews/assets/rightbrain-task-inventory-2026-12-27/baseline-before.json`。
- **诚实范围**：它只是**现有 O3-A prototype 的 25/25 probe 基线**（sha 469e0d04…），
  不是“真实用户可见响应”基线。因为真实 runtime Task 尚不存在，P1 还没冻结可比字段
  （user-visible response / job exit / turn count / LLM calls）。
- P1 冻结字段后，P2 改代码前要重新捕获该真实基线；没有 baseline 不允许写 Gate 2 “all off 相同”。

## 4. P0 结论 / Gate 0

- **Gate 0 输出已产**：本清点 + 上面的命名候选 + baseline-before.json。
- **未裁决**：O3 最终事实源归属；RuntimeTask 最终名字；是否借用旧 Task/WorkItem 任何字段；watch_due 的 timer 归属。
- **不写任何生产/权威持久化**；P1 可以做字段合同与命名冻结，但在 Accountable 确认这些名字前不写代码。
