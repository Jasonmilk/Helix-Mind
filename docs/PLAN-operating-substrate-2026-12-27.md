# 铺路计划 · 最小 Task / Job / 事件时间线基座（2026-12-27）

- **状态**：`PROPOSED`（待 Accountable 审）；**不是实施授权**，本轮只出计划。
- **定位**：在“左右脑+前额叶”进入半自动试点之前，先把它们能站住的**机械地面**铺好。
  配套的试点/自动续跑计划见 `docs/PLAN-rightbrain-prefrontal-rollout-2026-12-27.md`。
- **已批准前置**：O3-A 内存原型通过二轮独立复核；其后两条可修残留已补（当前 25/25、12/12 real mutants）。
  这证明的是**协议/状态机**，不是真实 Task 层已建。
- **边界**：不改生产 WAL/storage/core，不写 O3-B，不新增 LLM，不开始自动续跑，不改 v2/VISION。

## 1. 为什么先铺这个

现在的“轮子”（Job Runtime 协议）能在试验台上转，但“车架”还缺：

- 没有真正的 **Task** 对象：原型里的 `task_ref` 只是字符串字段；`owner_id`、目标、约束、验收、优先级没有落成记录。
- 没有真实的 **Job Runtime** 接入：原型的 Job 是内存 dict，不是真实进程/真实计时器。
- 没有真实 **事件时间线**：`stage_events` 只是 prototype 的列表；哪个现有账本才是唯一源（O3）还没冻结。
- 没有真实 **timer / watch_due** 调度：`advance_to` 是假时钟；生产侧谁来触发 `TimerDue` 尚未接线。
- 没有真实 **优先级**：v2 的 `GateInput`/`Reprioritize` 只是词；原型只有 `HumanSteer.priority` 字样。
- 没有真实 **甘特图**：`gantt_projection` 只是内存函数；没有视图实现。

**但这不意味着先做一整套项目管理软件。** 最小要铺的是“木工的水平仪和尺子”：识别任务、记录步骤、量出时间、在正确的时候叫醒、让原负责人带着上下文回来。**甘特图不是承重墙。**

## 2. 先定四个词（避免再起第二套命名）

| 词 | 含义（本计划用语） | 不是什么 |
|---|---|---|
| **Task** | 一个可被负责的意图单元：目标、约束、验收、owner、状态、优先级 | 不是一次 `cargo test`；不是一条聊天消息 |
| **Job** | 一次提交给运行时的长命令/工具作业（v4 的 Job） | 不是 Task；不是 v2 里由输入派生的 `anaphase:job_id`（重名要隔离） |
| **Step** | Task 内的工作拍/检查点；安全点 | 不是自动计划（Gantt 的“计划工期”） |
| **Event / Timeline** | 按 `seq/time` 追加的事件（过程或事实），时间线是投影 | 不是手写的计划表；不是可编辑的任务图 |
| **Measurement** | 由确定性机件读出的 now / 时长 / 进度 / 预算 / 重试指纹 | 不是 LLM 的“感觉”；不是右脑自报 |

> 先用临时词 `RunJob` 也可以；**在 P0 的术语表冻结前，不要与现有 `anaphase:job_id` / `period_id` / `stage_events` 混名**。
> Gantt/Timeline 的展示都要标“实际观察到的时间”，不是预估。

## 3. 最小数据形状（草案，不是最终 schema）

### Task（最小）

```text
task_id, title, owner_id, status(open|waiting|blocked|done)
goal_ref, constraints_ref, acceptance_ref
priority: P0 | P1 | P2       # 首版只作简单排序；不代表抢占
current_step_ref, latest_checkpoint_ref
context_ref, state_revision, created_at, updated_at
```

### Job

沿用 v4 的 Job 字段（`job_id, task_id, owner_id, tool_name, tool_decl,
idempotency_key, args_fingerprint, state, created/started/last_event_at,
last_progress_kind, watch_due_at, checkpoint_ref, output_ref, exit_code,
reconcile_status, stop_lost_race`）；此处只加一个 `task_id` 外键和 `priority` 继承/快照。
**`stop_lost_race` 是标记，不是状态。** 未声明的 `tool_decl` 不得进入 Cancel/Retry。

### Event（最小）

```text
seq, now, kind, layer(process|fact), actor_id
task_id? job_id?, refs{...}, state_revision, policy_rev
```

- `kind` 例子：`task_opened`, `job_submitted`, `checkpoint_written`, `worker_yielded`,
  `job_started`, `job_progress`, `phase_signal`, `timer_due`, `meter_reading`,
  `gate_decision`, `supervisor_wake`, `notice_queued/delivered/seen/resolved`,
  `hitl_requested/resolved`, `stop_requested`, `job_completed/failed/cancelled/unknown`,
  `job_reconciled`, `worker_woken`。
- `layer=process`（过程）与 `layer=fact`（事实/证据）分开；**哪一层最终写进哪个现有账本是 O3 的裁决，不是本计划先斩后奏。**
- `now` 是显式时间；Gate 不读系统墙钟。
- 任何 Timeline / Snapshot / Gantt 都是只读投影；删除视图不能影响运行。

### Measurement（确定性仪器）

- `now`、`last_event_at`、`last_progress_kind`、`no_output_elapsed`、`phase_active`、`watch_due_at`；
- `budget`（token/时间/步数）、重复工具/指纹计数；
- `state_revision` / `policy_rev`（陈旧读数 ⇒ `STALE_STATE_REVISION`）；
- 由 Meter 产出只读读数，不由左脑或右脑手动填“我觉得卡了”。

## 4. 铺路的工作包（按顺序）

### P0 · 清点与术语冻结（先做，不确定不写）

- rg 现有 `Task` 类似物：`anaphase:job_id`、`period_id`、`stage_events`、`WAL`、`Session DAG`、
  `Cellrix` 视图、既有 trace。列出“已有 / 缺 / 名字冲突”。
- 产出：`docs/reviews/...-inventory-2026-12-27.md`（清单 + 行号 + 仓 + 结论）。
- **Gate 0**：术语表；**O3 的权威源归属**没有裁决前，不写任何真实持久化。

### P1 · 最小合同（可并存两份：Task 运行合同 / Event 读写合同）

- 写 Task / Job / Event / Measurement 的字段与合法状态迁移；说明每个事件由谁产生、谁消费。
- 写清“什么必须写事实层、什么只是过程、什么可以只是投影”（不预设 O3 结论）。
- **Gate 1**：架构师审 + Accountable 签；不然不能动源码/存储。

### P2 · 假时钟 + 单 worker 的扩展原型

- 在现有 `rightbrain_gate` 的内存 twin 上扩展：Task 记录、两份 Job（先短后长）、
  `priority` 字段（只做简单排序，不抢占）、事件时间线查询、Task→Job 关联。
- 验证：`Task → Job → checkpoint → yield → watch_due → wake → 原 owner resume`；
  `task_id` 与现存 `job_id` 命名不混；所有状态迁移可重放。
- 不实现自动续跑、不实现多 worker 调度、不实现 Gantt。

### P3 · 真实机体接一层（仍无自动决策）

- 先选**一个**真实工作入口和一个明确安全的命令（后续再选；绝不以“测试”名义默认 `pure_read`）；
- 把假时钟替换成真实 timer/adapter（方案依 O3 裁决）；接一个真实 Task 使用它；
- 每次 Job 结束必须回到原 owner 的 WakePacket/上下文；失败/未知态按 v4 对账；
- 右脑和 Gate 在这一步可以仍关闭；这是“测尺子”阶段。

### P4 · 最小可读视图

- 先做**事件时间线/任务卡**（只读，来源是事件日志）；能回答：
  “这个 Task 现在等什么、从何时开始、下一次何时看、最后读完是什么、谁在负责”；
- **甘特图等 P3 有稳定真实时间戳之后再考虑**；不是本阶段 blocker。
- 视图删除/禁用后，运行和恢复结果不变（沿用 `projection_drop` 判据）。

### P5 · 试点就绪检查

- 证据：事件序列、回放、失败/恢复、视图可丢、当前状态可读、优先级不会隐式抢占；
- 与试点计划（`PLAN-rightbrain-prefrontal-rollout`）的 R0/R1 对接；此前 Gate/右脑仍可关。

## 5. 验收（最小）

- 一条真实 Task 能挂至少两个 Job；事件完整、`seq` 单调、时间显式、无墙钟。
- 断电/进程重启（按 O3 裁决可持久时）或 O3-A 下明确标注“不保证”；`unknown` 先对账，重复副作用=0。
- `WakePacket.target_owner_id == task.owner_id`；`context_ref`/`checkpoint_ref` 可展开；缺失则
  `UNRESOLVED_REFERENCE`。
- `watch_due` 在无其他事件时也会触发；不依赖心跳轮询；FakeClock 同输入两次逐字一致。
- `priority` 只影响同刻谁先看；不会自动抢占/自动调权；`Reprioritize` 另需 v2 合同与签。
- Gantt/时间线删掉再构建，状态/决策/恢复结果不变。
- **all off**（Gate/右脑/自动续跑全关）行为与当前基线相同。

## 6. 非目标（本轮不做）

- 不做甘特图、预计工期、关键路径、资源排程；不把 Timeline 做成可编辑计划源。
- 不做多 worker/多任务抢占、自动重排优先级、自动 `Reprioritize`。
- 不做右脑常驻、不做 LLM Gate、不做 `MemoryTriage`、不做自动续跑。
- 不改变 v2/VISION/O3 的既有约束；不新增第二个事实源。

## 7. 完成门槛与下一步

**Gate 4（试点前）**：P0–P3 过、P4 最小只读视图可读、P5 清单签。其验收必须包含 §5 的
**显式 `now`、机械读数、`watch_due` 自动排程可用、不产生第二事实源**——不是只看文档。此前不进入半自动试点，更不自动续跑。
若 P0 发现已有 Task/engine 可直接复用，应改变的是**实现路线**，不是重新发明一套。

完成本计划后，再按 `docs/PLAN-rightbrain-prefrontal-rollout-2026-12-27.md` 从 **R0 off → R1 shadow →
R2 单步 → …** 逐级开灯。
