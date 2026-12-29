# RuntimeTask / RuntimeJob / Event 合同 v0（Gate 1 已签；P2 实施合同）

- **状态**：`GATE1_SIGNED_P2_ACTIVE`。Accountable **2026-12-27「同意! 并继续!」** → Gate 1 通过；
  P2 按本合同实施；**Accountable 2026-12-29「窄签确认!」→ Gate 2 已窄签（仅 P2 内存语义，失败/复审见
  P2 报告）**。仍未进入 Gate 3/P3，不是生产验收。
- **来源**：`docs/PLAN-operating-substrate-2026-12-27.md` P1；P0 清点见
  `docs/reviews/rightbrain-task-inventory-2026-12-27.md`。
- **边界**：不改现生产 WAL/storage/core；不决定 O3 权威源；不实现自动续跑/右脑/LLM Gate。
- **名字（Gate 1 接受）**：`RuntimeTask`、`RuntimeJob`、`RuntimeEvent`（P0 建议，未改名）。
  不重用 `TaskNode`、`TaskDag`、`anaphase:job_id`、`period_id` 作为新原语名；
  `Session DAG` 是 VISION 的方向锚（见 P0 清点），不是现成 API，也不冒充它。

## 0. Wire / JSON 命名空间（防裸 `job_id` 撞键）

- 共享事件/日志的 JSON 必须带 schema 版本（例如 `schema: "rightbrain.runtime-event/0"`），
  主体 ID 一律字段名 **`runtime_task_id` / `runtime_job_id`**；**不得发裸 `task_id` / `job_id`**。
- 类型叫 `RuntimeJob` 不等于字段安全；v4 的 `job_id` 只可留在本合约的映射层（v4 ↔ Runtime 对应），
  对外输出、审计、跨仓 join 用 `runtime_job_id`。`anaphase:job_id` / `period_id` 永不填入这两个字段。

## 1. RuntimeTask

```text
runtime_task_id, title, owner_id,
status: open | waiting | blocked | done | failed | cancelled
goal_ref, constraints_ref, acceptance_ref
runtime_priority: P0 | P1 | P2     # 与旧 TaskNode.priority(1..10)、WorkItem prio 隔离；不抢占
current_step_ref, latest_checkpoint_ref
completion_evidence_refs[]          # done 必填，必须可展开/验证
failure_evidence_refs[]              # failed 必填，必须可展开/验证
close_reason?                       # failed / cancelled 必填
depends_on_refs[]                   # 可选，P1 只冻结字段，不实现依赖调度/关键路径
context_ref, task_revision, created_at, updated_at
```

### 1.1 合法状态迁移

| 从 | 到 | 谁/条件 |
|---|---|---|
| `open` | `waiting` | 为它提交/挂了一个运行中 Job；ControlPlane 写 |
| `waiting` / `blocked` / `open` | `blocked` | 明确需要外部输入或条件；ControlPlane 写，记 reason |
| `blocked` / `waiting` | `open` | 阻塞解除且无活动 Job；ControlPlane 写 |
| `waiting` / `blocked` / `open` | `done` | owner 提证据；ControlPlane 验证 `completion_evidence_refs` 可展开且非空 |
| `open` / `waiting` / `blocked` | `failed` | owner/ControlPlane，要求 `close_reason` + `failure_evidence_refs` 非空且可展开 |
| 任何非终态 | `cancelled` | 已认证人类/Accountable 或授权命令；要求 `close_reason` |
| `done`/`failed`/`cancelled` | — | 终态不可回写；要重做须新 Task 并引用前一个 |

- 终态 `failed` / `cancelled` **不得折叠成 `done`**；`done` 不得以口头代替证据。
- **修改权限**：只有 ControlPlane 能写 `RuntimeTask.status`。Task owner 可提交 `done`/`failed`
  的意图+证据；已认证人类可取消/终止；**Gate/Supervisor 不能直接改 Task 状态或伪造证据**。
- 迁移本身写一条 process `task_status_changed`；若 `done/failed/cancelled`，另写 fact/证据引用。

### 1.2 版本作用域（避免全局 stale）

- `task_revision`: 每个 RuntimeTask 自己；只有该 Task 的 status/current_step/priority/证据/关闭原因等
  字段变化时递增。**子 Job 的进度不递增 task_revision**（除非确实改了 Task 字段）。
- `job_revision`: 每个 RuntimeJob 自己；该 Job 的记录变化（状态、watch、进度计数、结果、对账）递增。
- `GateInput.state_revision` 是**对象 revision**：必须带 `object_kind + object_id`（或等价的
  per-object pair）；**不把任何一个 job 的 revision 当作全局版本**。
- 命令的 `expected_state` / `expected_revision` 只校验**命令目标对象**：
  RuntimeJob 目标用 `job_revision`；RuntimeTask 目标用 `task_revision`。
- 事件里存 `rev_scope{task_revision?, job_revision?}` 快照；陈旧比较只比较判断实际读到的对象。
  例：JobA 的进度只令 `job_revision(A)++`，不会让 JobB / Task 的 expected_state 无端 stale。

## 2. RuntimeJob

沿用已批准 v4 的 Job 字段与状态机（**对外 wire 的 id 为 `runtime_job_id`**）：
`submitted → running → completed | failed | unknown`，
`running → stop_requested → completed | cancelled | unknown`；`stop_lost_race` 只是
`completed` 上的标记，不是状态；`reconcile_status` 独立。必须保留 v4 的 `tool_decl`、
`idempotency_key`、`args_fingerprint`、`checkpoint_ref`、`output_ref`、`watch_due_at`。

- 本计划只加 `runtime_task_id` 外键、`runtime_priority` 继承/快照、`submission_seq`、`job_revision`。
- 任一 Job 状态迁移写 process；退出回执/产物/对账结论写 fact（见 §3）。
- `StopJob`/`PostHint`/`HumanSteer` 不在本 P1 实现范围；它们由 Gate B 后的 v2 §5 修订批准。

## 3. RuntimeEvent 词典（process / fact 分层）

公共字段：`seq, now, kind, layer(process|fact), actor_id, runtime_task_id?, runtime_job_id?`,
`rev_scope{task_revision?, job_revision?}`, `policy_rev`, `refs{}`。

- **process 例子**：`task_opened`、`task_status_changed`、`job_submitted`、`checkpoint_written`、
  `worker_yielded`、`job_started`、`job_progress`、`phase_signal`、`timer_due`、`meter_reading`、
  `gate_decision`、`supervisor_wake`、`notice_queued/delivered/seen/resolved`、`hitl_requested`、
  `stop_requested`、Job 状态跃迁 `job_completed/failed/cancelled/unknown`、`job_reconciled`、
  `worker_woken`、`switch_changed`、`escalate_held`。
- **fact 例子**：`task_done_evidence`、`job_exit`（退出回执/exit_code）、`output_ref` 与产物引用、
  外部副作用对账结论、`hitl_decision`（`AllowedOnce/Rejected/Cancelled/Unavailable`）、
  已消费 `approval_nonce`、`authenticated_principal`、StopJob 执行收据、Supervisor 读日志预算/审计。
- **禁止同名混层**：`job_completed` 是过程；`job_exit` 是事实回执；`hitl_requested` 是过程，
  `hitl_decision` 是事实；`hitl_resolved` 不是唯一字典。
- **默认静默 & `escalate_held`**：被 `gate.armed=false` 暂扣的常规升级写显式 `escalate_held`
  （含 rule_id/trigger_source/fingerprint/runtime_job_id），不得伪装成 `Ignore`；`switch_changed` 记录
  所有开关变化。
- **词典一致性**：此表是 rollout 计划 R1–R4 的事件基础；P1 定稿前，两计划不得各用一套名字。

### 3.1 完成顺序不变量（终态回执 fact → 终态 process）

- 对 `completed`：**匹配的 `job_exit` fact 必须先于 `job_completed` process 持久可见，
  或与它同一原子成功提交。** 不允许读者先看到 `job_completed` 而后看到回执。
- `failed` 的 `job_exit(outcome=failed)` fact → `job_failed` process；停止/未知路径的
  `stop_receipt`（或 `job_exit`）fact → `job_cancelled` / `job_unknown` process。
  **所有终态都遵守“回执 fact 先于终态 process，或同一原子”。**
- 若原子提交失败/崩溃只留下 `job_exit`：恢复可幂等补 `job_completed`（同一 `runtime_job_id` +
  attempt + receipt id），不得重复副作用。
- 反序或缺失 `job_exit` 的 `job_completed` 一律不成立：进入 `unknown`/对账，不能冒充“完成”。

## 4. Measurement / watch_due

- 测量字段：`now`, `last_event_at`, `last_progress_kind`, `no_output_elapsed`, `phase_active`,
  `watch_due_at`、`budget`、重复工具/错误指纹计数、`job_revision`/`policy_rev`。
- `now` 是显式输入；Gate 不得读系统墙钟。FakeClock 同输入两次字节相同。
- `watch_due` 触发：安排 `T0+Δ`；无新输出时 `TimerDue` 须落在 `[Δ, Δ+ε]`，期间**周期轮询计数 = 0**。
  `ε` 由 Gate 1 前冻结；P3 才接真实 timer，以 `TimerDue` 事件自证。
- 重启：Path A（pilot_only）不保证恢复，显式 `lost`/pilot_only 标记；Path B（O3-B）才可
  恢复并报 `TimerDue(late=true)`，不得静默漏触发。

## 5. Priority / 排序（确定性）

- `runtime_priority` 值 `P0|P1|P2`；P0 最高。**不是旧 TaskNode 1–10**，不复用 WorkItem `prio`。
- 全局排序键：`(due_at, runtime_priority_rank, submission_seq, runtime_task_id, runtime_job_id)`；
  `submission_seq` 由 ControlPlane 单调发号；不得依赖 dict 插入顺序或随机。
- **`due_at`（即 RuntimeJob.watch_due_at）为 null 排最后（nulls last）**：非空 due 先按升序，
  全部非空处理完后才是 null；同 due 内再按 `runtime_priority_rank, submission_seq, runtime_task_id, runtime_job_id`。
  null due 不表示“马上到点”，也不表示会被自动唤醒。
- 优先级只决定**同刻谁先看**，不抢占更早 due、不自动调权、不自动 `Reprioritize`；
  晚到期的 P0 不得越过早到期的 P1。
- `depends_on_refs` 只作可选演进字段：P1 可存空/引用，不参与本轮排序/调度/关键路径。

## 6. 权限 / 事实 / 存储边界

- 只有 ControlPlane 经授权命令改 `RuntimeTask`/`RuntimeJob` 的持久字段；Gate/Supervisor 不直接写。
- 事件过程/事实的分层见 §3；具体写进现有哪个账本仍由 O3 决定。**本合约不选源。**
- **事实分仓（不得混叫）**：`Helix-Mind WAL` 是 Mind 的**记忆层**唯一事实源；
  `Anaphase ledger + evidence`（VISION 白盒第四层）是**运行时/执行**事实层。O3 裁决必须分别指明
  “记忆层事实源”和“运行时/执行回执事实源”；本合约不把两者等同，也不把 WAL 当 runtime event log。
- P3 在 O3-B 前只能走 Path A：独立、`non_ssot / pilot_only` 隔离存储，非生产事实源；
  生产模块不读；O3-B 签后迁移或废弃。
- **Path A 退场红线**：**不得未经对账把 `pilot_only` 数据自动导入生产 ledger 冒充事实。**
  将来若迁移，须 O3-B 批准、逐条对账、带来源哈希/审计；对不上的一律留 pilot 或丢弃，不入权威账。

## 7. Gate 1 签署记录（2026-12-27）

- **签署**：Accountable 2026-12-27「同意! 并继续!」→ Gate 1 通过；P2 开始实施。
- **后续签署**：Accountable 2026-12-29「窄签确认!」→ Gate 2 已窄签（P2 30/30、21/21、PASS_WITH_NOTES）；
  仅限 `helix-mind/prototypes/rightbrain_gate` 的内存语义证据，不授权 P3/Anaphase/新 crate/O3-B。
- **本轮补入的 4 条签前细节**：§0 `runtime_*` wire 命名（不发裸 `job_id`）；§3.1 `job_exit` fact
  先于/原子同提交 `job_completed`；§5 `due_at=null` 排最后；§6 Path A 不得未经对账自动导入生产 ledger。
- **本轮再校正**：`Session DAG` 是 VISION 方向锚（不是现成 API）；WAL=Mind 记忆事实、
  Anaphase ledger+evidence=运行事实（O3 分开裁）。
- [x] 接受 `RuntimeTask` / `RuntimeJob` / `RuntimeEvent` 名称；
- [x] 接受 RuntimeTask 状态机 + `done` 证据 + 改状态权限；
- [x] 接受 per-object revision 规则和事件 `rev_scope`；
- [x] 接受 `runtime_priority` 尺度 + tie-break；`depends_on_refs` 留入 v0 schema（不调度）；
- [x] 接受 §3 的 process/fact 词典；`switch_changed`/`escalate_held` 共用；
- [x] 接受 `watch_due` 的 Δ/ε 与重启 Path A/B 规定（数值待 P3 前定）；
- [x] 接受不复用 `TaskNode`/WorkItem 字段，不改旧模型。
- **Gate 1 签前未写 P2 代码；签后已实施 P2，见 `docs/reviews/rightbrain-task-p2-2026-12-27.md`。**
