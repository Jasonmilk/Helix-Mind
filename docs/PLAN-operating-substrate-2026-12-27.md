# 铺路计划 · 最小 Task / Job / 事件时间线基座（2026-12-27）

- **状态**：`IN_PROGRESS`。Gate 0 清点完成；**Gate 1 已签（Accountable 2026-12-27「同意! 并继续!」）**；
  P2 独立轻复核首轮 `REQUEST_CHANGES` → 修复后 30/30、21/21 → **复审 `PASS_WITH_NOTES`（R1–R6 闭合）→
  Accountable 2026-12-29「窄签确认!」→ Gate 2 已窄签**；不是生产验收，也未进入 Gate 3/P3。
- **Gate 2 签署记录（Accountable 2026-12-29「窄签确认!」）**：独立轻复核已过（复审 PASS_WITH_NOTES），Gate 2 已窄签；
  Gate 2 **仅确认 P2 内存语义证据**（`helix-mind/prototypes/rightbrain_gate`），**不授权 P3、不授权修改
  Anaphase、不授权新 crate、不授权 O3-B**。P3 另走架构审查（JW-Zen v4）后单独签，当前不启动。
- **返修**：吸收审查的 3 个硬问题 + 2 处隐患：P3 与 O3-B 边界改为路径 A（pilot_only 隔离）、
  Task 补失败/取消/证据/权限与 per-object revision、补 Gate 2/3 与 process/fact 事件词典、
  priority 确定性 tie-break + `depends_on_refs` 演进位、all-off 基线捕获与真实 watch_due 判据。
- **定位**：在“左右脑+前额叶”进入半自动试点之前，先把它们能站住的**机械地面**铺好。
  配套的试点/自动续跑计划见 `docs/PLAN-rightbrain-prefrontal-rollout-2026-12-27.md`。
- **已批准前置**：O3-A 内存原型通过二轮独立复核；其后两条可修残留已补（当时 25/25、12/12 real mutants；
  P2 复核修复后现为 30/30、21/21，见 2026-12-27 P2 证据 + 2026-12-29 复核回应）。
  这证明的是**协议/状态机**，不是真实 Task 层已建。
- **边界**：不改生产 WAL/storage/core，不进行 O3-B（权威源扩展），不新增 LLM，不开始自动续跑，不改 v2/VISION。
  **P3 在 O3-B 之前只走路径 A**：独立、标注 `non_ssot / pilot_only` 的隔离存储；它不获得生产权威、
  不被生产模块读取、不声称跨重启保证，O3-B 签后迁移或废弃（见 §4 P3）。

## 1. 为什么先铺这个

现在的“轮子”（Job Runtime 协议）能在试验台上转，但“车架”还缺：

- 没有 **runtime Task** 对象：原型里的 `task_ref` 只是字符串字段；`owner_id`、目标、约束、验收、优先级没有落成记录。
  P0 清点发现生态已有**休眠**的 `TaskNode`/`TaskDag`（记忆模型/任务分支树，无运行消费者）与 2026-10-10 的
  WorkItem DAG 提案（裁定暂不造）；它们不能冒充 runtime Task。见 `docs/reviews/rightbrain-task-inventory-2026-12-27.md`。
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
task_id, title, owner_id,
status(open|waiting|blocked|done|failed|cancelled)
goal_ref, constraints_ref, acceptance_ref
priority: P0 | P1 | P2       # 首版只作简单排序；不代表抢占
current_step_ref, latest_checkpoint_ref
completion_evidence_refs[]   # done 必填；必须是可展开的客观证据
close_reason?                 # failed / cancelled 必填，不得写空
depends_on_refs[]            # P1 预留可选字段；本轮只存，不做依赖排程
context_ref, task_revision, created_at, updated_at
```

- **终态诚实**：`failed` / `cancelled` 不得折进 `done`；`done` 缺可展开的
  `completion_evidence_refs` 不得成立（同 `unknown` 不折成 `failed` 的原则）。
- **改状态权限**：`Task.status` 只能由 ControlPlane 经授权命令修改。Task owner（worker）可以
  提交 `done`/`failed` 并附证据；已认证人类/Accountable 可以提供取消/终止；
  **Gate / Supervisor 不得直接改 Task 状态，不得口头宣布 done。**
- **依赖演进位**：`depends_on_refs` 可为空/省略，P1 只冻结字段与只读表示，
  **本轮不实现依赖调度、关键路径或自动排序依赖**；这是给“硅基原生依赖图”留口，不先造轮子。
- **排序（确定性）**：`(due_at, priority_rank: P0<P1<P2, submission_seq, task_id, job_id)`，`due_at=null` 排最后；
  多任务同刻按此键稳定排序，**不依赖 dict 插入顺序/随机**。`priority` 只决定同刻谁先看，
  不抢占、不自动调权；`submission_seq` 由 ControlPlane 单调发号。`depends_on_refs` 不参与本轮排序。

### Job

沿用 v4 的 Job 字段（`job_id, task_id, owner_id, tool_name, tool_decl,
idempotency_key, args_fingerprint, state, created/started/last_event_at,
last_progress_kind, watch_due_at, checkpoint_ref, output_ref, exit_code,
reconcile_status, stop_lost_race`）；此处只加 `task_id` 外键、`priority` 继承/快照、
`submission_seq` 与 `job_revision`。
**`stop_lost_race` 是标记，不是状态。** 未声明的 `tool_decl` 不得进入 Cancel/Retry。

### `state_revision` 作用域（定稿）

- **每对象版本**：`Task` 有自己的 `task_revision`，每个 `Job` 有自己的 `job_revision`；
  不使用一个跨 Task/Job 的全局 `state_revision` 当写校验锁。
- `Job` 的进度/状态变更只递增该 `job_revision`；Task 自身的 status/current_step/priority 等变更
  递增 `task_revision`；Job 状态迁移必要时同时记录 Task 的派生更新（不要无端递增别的 Job）。
- 命令的 `expected_state` 校验只对照**目标对象**的 revision：Job 命令（StopJob 等）用 `job_revision`；
  Task 命令用 `task_revision`。GateInput 的 `state_revision` 必须带对象种类与 id（或明确的
  per-object pair），不能凭一个全局数判 stale。
- 同一条事件可携带 `rev_scope{task_revision?, job_revision?}` 快照；比较“陈旧”只比较判定所读的
  那个对象。**这样 JobA 的进度不会把 JobB 或 Task 的 expected_state 无端判成 stale。**

### Event（最小）

```text
seq, now, kind, layer(process|fact), actor_id
task_id? job_id?, rev_scope{task_revision?, job_revision?}, policy_rev, refs{...}
```

- **process（过程，示例）**：`task_opened`, `job_submitted`, `checkpoint_written`, `worker_yielded`,
  `job_started`, `job_progress`, `phase_signal`, `timer_due`, `meter_reading`, `gate_decision`,
  `supervisor_wake`, `notice_queued/delivered/seen/resolved`, `hitl_requested`, `stop_requested`,
  **Job 状态跃迁** `job_completed/failed/cancelled/unknown`, `job_reconciled`, `worker_woken`,
  **`switch_changed`**, **`escalate_held`**（与 rollout 计划同词典）。
- **fact（事实/证据，示例；不得只存环形缓冲）**：`job_exit` 退出回执/exit_code、产物与 `output_ref`、
  外部副作用对账结论、HITL 裁决（`AllowedOnce/Rejected/Cancelled/Unavailable`）、已消费
  `approval_nonce`、`authenticated_principal`、StopJob 执行收据、Supervisor 读日志的预算/审计。
- **同一事实的两面不得同名混层**：`job_completed` 是过程跃迁；`job_exit` 是事实回执。
  `hitl_requested` 是过程；`hitl_decision` 是事实；`hitl_resolved` 不是唯一字典。
  `switch_changed` 与 `escalate_held` 必须进入两计划共用的 kind 词典（供审计与回放）。
- `layer=process`（过程）与 `layer=fact`（事实/证据）分开；**哪一层最终写进哪个现有账本是 O3 的裁决，不是本计划先斩后奏。**
- `now` 是显式时间；Gate 不读系统墙钟。
- 任何 Timeline / Snapshot / Gantt 都是只读投影；删除视图不能影响运行。

### Measurement（确定性仪器）

- `now`、`last_event_at`、`last_progress_kind`、`no_output_elapsed`、`phase_active`、`watch_due_at`；
- `budget`（token/时间/步数）、重复工具/指纹计数；
- per-object `task_revision` / `job_revision` + `policy_rev`（按判定所读对象判陈旧 ⇒ `STALE_STATE_REVISION`）；
- 由 Meter 产出只读读数，不由左脑或右脑手动填“我觉得卡了”。

## 4. 铺路的工作包（按顺序）

### P0 · 清点与术语冻结（先做，不确定不写）

- rg 现有 `Task` 类似物：`anaphase:job_id`、`period_id`、`stage_events`、`WAL`、`Session DAG`、
  `Cellrix` 视图、既有 trace。列出“已有 / 缺 / 名字冲突”。
- 产出：`docs/reviews/...-inventory-2026-12-27.md`（清单 + 行号 + 仓 + 结论）。
- 产出**当前基线捕获**（P0 必做）：固定夹具在当前全关路径跑出的 canonical 结果 + sha256
  （至少含 user-visible response / job exit / turn 计数 / LLM 调用数）；存为
  `...-baseline-before.json`。以后 `all off` 与它对比，不能只写“与当前相同”。
- **Gate 0**：术语表；**O3 的权威源归属**没有裁决前，不写任何**生产/权威**持久化
  （P3 的 Path A pilot_only 隔离存储是后面允许的非权威沙盒，不是这里说的持久化）。
- **P0 产物（2026-12-27）**：`docs/reviews/rightbrain-task-inventory-2026-12-27.md`、
  `docs/reviews/assets/rightbrain-task-inventory-2026-12-27/baseline-before.json`。
  命名建议（待 Accountable 确认）：`RuntimeTask` / `RuntimeJob` / `RuntimeEvent`；
  不得使用 `anaphase:job_id`、`period_id`、`TaskNode`、`TaskDag` 当新原语名。
  `Session DAG` 是 VISION 的方向锚，当前代码无同名实现，**不当作现成 API**；WAL（记忆事实）与
  Anaphase ledger+evidence（运行事实）在 O3 要分开裁决。

### P1 · 最小合同（可并存两份：Task 运行合同 / Event 读写合同）

- **P1 草案（待 Gate 1）**：`docs/spec/rightbrain-task-contract-v0.md`（RuntimeTask/RuntimeJob/RuntimeEvent；
  含状态、权限、per-object revision、priority tie-break、process/fact 词典）。
- 写 Task / Job / Event / Measurement 的字段与合法状态迁移；说明每个事件由谁产生、谁消费。
- 写清“什么必须写事实层、什么只是过程、什么可以只是投影”（不预设 O3 结论）。
- **Gate 1**：架构师审 + Accountable 签；不然不能动源码/存储。

### P2 · 假时钟 + 单 worker 的扩展原型

- 在现有 `rightbrain_gate` 的内存 twin 上扩展：Task 记录、两份 Job（先短后长）、
  `priority` 字段（只做简单排序，不抢占）、事件时间线查询、Task→Job 关联。
- 验证：`Task → Job → checkpoint → yield → watch_due → wake → 原 owner resume`；
  `task_id` 与现存 `job_id` 命名不混；所有状态迁移可重放。
- 不实现自动续跑、不实现多 worker 调度、不实现 Gantt。
- **Gate 2（P2 放行）**：扩展 twin 通过 Task（含 failed/cancelled/done 证据）、per-object
  revision（jobA 进度不令 jobB/Task stale）、同刻 tie-break 的两次 byte 相同、
  process/fact kind 分层、`switch_changed`/`escalate_held` 入词典、all-off 基线 diff；
  无 O3-B、无生产写入。
- **P2 证据（2026-12-27）**：`docs/reviews/rightbrain-task-p2-2026-12-27.md`；
  `--all` 30/30；mutants 21/21；result sha `c1457f2cfa7ddc198bb290f87dd0a2a50cc28835752ae28244291ec50b080120`；
  all-off before/after sha `8b98200b…` 相同。**Gate 2 已窄签（Accountable 2026-12-29）；P3 仍不授权。**

### P3 · 真实机体接一层（仍无自动决策）

- **O3-B 未签前，P3 只允许路径 A（pilot_only 隔离）**：独立、标注 `non_ssot / pilot_only` 的隔离
  存储（沙盒文件/本地库均可，明确不属于生产事实源）；**生产模块不得读取、不得写生产
  WAL/storage/core、不得宣称长存/跨重启权威**；所有记录带 `pilot_only`，O3-B 签后迁移或废弃。
  **这不是 O3 裁决，也不冒充授权；若要把 pilot 数据升格为权威，必须先过 Path B/O3-B。**
- **路径 B 只在 O3 权威源裁决 + O3-B 的 N→D→A 签后启用**；本计划不自行选 B。
- 先选**一个**真实工作入口和一个明确安全的命令（后续再选；绝不以“测试”名义默认 `pure_read`）；
  把假时钟替换成真实 timer/adapter（路径 A 下仅 pilot_only）；接一个真实 Task 使用它；
- 每次 Job 结束必须回到原 owner 的 WakePacket/上下文；失败/未知态按 v4 对账；
- 右脑和 Gate 在这一步可以仍关闭；这是“测尺子”阶段。
- **Gate 3（P3 放行）**：一个真实任务 + 真实 `watch_due`；TimerDue 实测落在 `[Δ, Δ+ε]` 容差窗、
  期间**周期轮询计数 = 0**（调度器自计）；Path A 进程等待窗内重启 ⇒ **不保证恢复**，显式
  `pilot_only`/lost 标记、不盲重跑；若未来 Path B 则必须报告 `TimerDue(late=true)` 且不得静默漏触发；
  未写生产账本、无生产模块读 pilot store。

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
- 断电/进程重启：**路径 A = 明确不保证**（`pilot_only`/lost 标记；不盲重跑）；只有 O3-B/路径 B
  才可在重启后恢复触发（`TimerDue(late=true)` 不得静默漏）；`unknown` 先对账，重复副作用=0。
- `WakePacket.target_owner_id == task.owner_id`；`context_ref`/`checkpoint_ref` 可展开；缺失则
  `UNRESOLVED_REFERENCE`。
- `watch_due` 在无其他事件时也会触发；不依赖心跳轮询；FakeClock 同输入两次逐字一致。
  真实 `watch_due`：设 `T0+Δ`，无新输出时 TimerDue 必须落在 `[Δ, Δ+ε]`（ε 由 P1 先定），
  **期间周期轮询计数 = 0**；进程在等待窗内重启的 Path A/B 行为按上一条。
- `priority` 只影响同刻谁先看；不会自动抢占/自动调权；`Reprioritize` 另需 v2 合同与签。
- Gantt/时间线删掉再构建，状态/决策/恢复结果不变。
- **all off**（Gate/右脑/自动续跑全关）行为与 **P0 捕获的 `baseline-before.json`** 相同
  （按字段/哈希比对，不是只凭口头），这是 P5/Gate 4 的必须证据。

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
