# P2 证据 · RuntimeTask / 两 Job / per-object revision（2026-12-27；2026-12-29 独立复核后修订）

- **状态**：P2 独立轻复核曾 `REQUEST_CHANGES`（5 阻断项）→ 修复 → **复审 `PASS_WITH_NOTES`（R1–R6 闭合、无阻断）→
  Accountable 2026-12-29「窄签确认!」Gate 2 已窄签**；不是生产验收、不是 O3-B、不是 Gate 3。复核：[首轮](rightbrain-task-p2-independent-light-review-2026-12-29.md)、
  [复审](rightbrain-task-p2-independent-light-review-recheck-2026-12-29.md)、[修复回应](rightbrain-task-p2-review-response-2026-12-29.md)。
- **前置**：P0/P1 已完成；Accountable **2026-12-27「同意! 并继续!」**签署 Gate 1。
- **范围**：在 `prototypes/rightbrain_gate` 的内存 twin 上扩展；**假时钟、单 worker、无真实 timer/持久化**。
  不改 WAL/storage/core，不写 O3-B，不实现自动续跑、gate 开关或真实 StopJob。
- **代码**：`prototypes/rightbrain_gate/runtime.py`、`cases.py`；合同
  `docs/spec/rightbrain-task-contract-v0.md`。

## 读数

```text
$ python3 prototypes/rightbrain_gate/probe.py --all
SUMMARY passed=30 failed=0 total=30

$ python3 prototypes/rightbrain_gate/probe.py --case mutants
PASS mutants  {"mutants":21,"killed":21,"all_targeted_cases_red":true,...}
```

- 30 = 原 25 个 case 全部保留 + 5 个 P2 case。
- 真实源码 mutant **21/21 killed** = 原 12 + 首版 P2 的 4 + 独立复核后新增的 5 个。
- 两次 `--all --json` 字节一致；result sha256:
  `c1457f2cfa7ddc198bb290f87dd0a2a50cc28835752ae28244291ec50b080120`。
- 证据文件：`docs/reviews/assets/rightbrain-task-p2-2026-12-27/result.json` / `result.txt`。
- P0/P1 的旧 25/25 证据仍原样保留，作为 O3-A 原型历史，不冒充 P2 读数。
- 2026-12-29 的独立轻复核（锁 `2ddf471`，代码当值 `b4bd270`）复现旧 30/30、16/16、旧 sha 后，
  指出 5 个阻断 + 1 个计划旧排序；以下读数/实现已经是**修复后**状态，旧复核报告保持原样。

**2026-12-28 排序勘误**：初版把排序键写成 `(priority_rank, due_at, ...)`，又与“只在同一 due 时点内按优先级排、
不抢占更早 due”并列，语义冲突。核源码：`advance_to` 一直是先 `min(due_at)` 再同刻排序；但
`job_order_key`/`scheduling_order()` 曾以 priority 为首，会显示晚 P0 先于早 P1。现已统一为
`(due_at, priority_rank, submission_seq, runtime_task_id, runtime_job_id)`，null due 最后，并补
`scheduling_order()` 的“早 P1 先于晚 P0”断言；旧 result hash 失效，当前 sha 见上。

## 5 个 P2 case

| case | 断言 |
|---|---|
| `task_status_evidence_and_permissions` | done 与 failed 都必须有可展开证据（failed 记 `failure_evidence_refs`）；human 不可直接 done/failed、只能 cancel；Supervisor/Gate 拒绝；三终态、close_reason、per-task rev、fact 行 |
| `task_two_jobs_per_object_revision` | 同一 Task 挂两个并发 Job；jobA progress 只涨 jobA.job_revision，不涨 jobB 或 task_revision；jobB 旧读数自身 rev 变化才 stale；wake packet 回原 owner |
| `task_priority_tie_break` | 同刻 P0 先于 P1（即使 P1 先提交）；同 P1 按 submission_seq；null due 排最后；P0 不抢占更早到期的 P1；两次 replay 字节相同 |
| `event_dictionary_and_exit_order` | process/fact 词典交集为空、使用 `hitl_decision`；`job_exit` fact 先于 completed process（含 `confirm_stopped("completed")`）；所有事件有 schema、无裸 id，且含 actor_id/policy_rev/rev_scope/refs |
| `p2_all_off_baseline_diff` | 固定 benign 场景的 before/after 可观测 JSON 逐字节相同 |

### 9 个 P2 真实 mutant

- `task_done_evidence_guard_removed`
- `task_status_permission_guard_removed`
- `per_object_job_revision_guard_removed`
- `priority_tie_break_key_removed`
- `task_failed_evidence_guard_removed`
- `human_task_done_permission_removed`
- `event_rev_scope_removed`
- `confirm_completed_process_removed`
- `process_fact_overlap_reintroduced`

每个 mutant 只改 runtime.py 一个分支，子进程 target case 必须自己 `FAIL <target>`；全部 killed。

## all-off baseline diff（必须）

- 变更前捕获：`all-off-observables-before.json`；变更后捕获：
  `all-off-observables-after.json`。
- 两者 sha256 均为
  `8b98200b4995b173dda9a1bf8650394bc16efc706920f04102b6d1d93f32a812`，逐字节相同。
- 场景：open_job(watch_due=200) → 20 输出 → advance 220 → finish exit 0 → wake packet；**无开关存在**（pre-P2 twin）。
- 对比字段：job_state/exit_code/worker_state/target_owner_id/unread 数；10 个关键计数器；
  stage/fact 数量与 kind 计数。`p2_all_off_baseline_diff` 读 before 文件逐字段比，不是口头“没变”。
- **仍是原型可观测基线**，不是真实用户可见响应/真实运行时基线；P3 前再定最终字段。

## 实现细节

- **RuntimeTask**（`runtime.py`）：`runtime_task_id, title, owner_id, goal_ref, constraints_ref,
  acceptance_ref, runtime_priority, status(open|waiting|blocked|done|failed|cancelled),
  current_step_ref, latest_checkpoint_ref, completion_evidence_refs, failure_evidence_refs, close_reason,
  depends_on_refs, context_ref, task_revision, created_at, updated_at, job_ids`。
  - `submit_job(runtime_task_id=...)` 把 Task 从 open 置 waiting、link `job_ids`、写 task_revision；
    允许同一 Task 多个并发 Job（旧的无 task 路径保留 `JOB_ALREADY_ACTIVE` 单 Job 语义）。
  - `change_task_status` 的授权矩阵：ControlPlane/owner 可走 done/failed；human 只可 cancel（不能直接 done/failed）；
    Supervisor/Gate 拒绝；done 和 failed 都必须有可展开 evidence，failed/cancelled 必有 reason。
  - `done` 另写 fact `task_done_evidence`；failed/cancelled 写 fact `task_close_evidence`；failed 的 fact 带 references。
  - Task 状态只能走 ControlPlane 校验入口；本 twin 直接调用该入口来测，不是数据库直写。
- **per-object revision**：每个 Job 有 `job_revision`，每个 Task 有 `task_revision`。
  Job 进度/状态/checkpoint/watch/stop/reconcile 都涨自己的 rev；Task 只在自身字段变（含
  `write_checkpoint` 更新 latest_checkpoint_ref）时涨。Gate 追加校验 job/task revision，
  旧全局 `state_revision` 保留兼容；`GateInput.state_revision` 不再被当成全局所有对象版本。
- **priority**：`runtime_priority=P0|P1|P2`（P0 最高）；`submission_seq` 单调；全局排序
  `(due_at, runtime_priority_rank, submission_seq, runtime_task_id, runtime_job_id)`，null due 最后。
  同 due 内才按优先级/seq 排；**不抢占更早 due**（晚到期 P0 不得越过早到期 P1）。`scheduling_order()` 只读且用同一排序键。
- **事件**：所有 stage/fact 事件加 `schema` (`rightbrain.runtime-event/0` / `runtime-fact/0`)；
  发 `runtime_job_id`/`runtime_task_id`，无裸 `job_id`/`task_ref`；`_stage`/`_ledger` 对
  未入词典的 kind 抛错。词典含 `switch_changed`/`escalate_held`；process/fact 交集为空；
  审批结论 fact 名 `hitl_decision`。所有事件有 `actor_id`/`policy_rev`/`rev_scope`/`refs{}`
  （rev_scope 是事件时点的 task/job revision）。`approval_consumed` 仅在 fact 层。
  - `finish_job`: `job_exit` fact 先写出，再 `job_completed` process；内存 seq 有序，**不代表真实事务原子性**。
  - `fail_job`: 之前只有 ledger 没有 process；P2 改成 `job_exit(outcome=failed)` fact → `job_failed` process。
  - `confirm_stopped("completed")`: 补上 `job_exit` fact → `job_completed` process（rev bump 前移，snapshot 一致）；
    cancelled/unknown 仍用 `stop_receipt` fact → process。
- **wake packet**：`runtime_task_id` 与 `job_outcome.runtime_job_id`，不输出裸 `task_ref`/`job_id`；
  多 task 时只找该 job 的 task/worker 的未读通知。

## 明确未做 / 边界

- **Gate 2 已窄签（Accountable 2026-12-29「窄签确认!」）**；2026-12-29 首轮 `REQUEST_CHANGES` → 修复 →
  **复审 `PASS_WITH_NOTES`**。P3 真实接入（真实 timer/存储）未开始，Anaphase 未改。
- `switch_changed` / `escalate_held` 只是事件词典+写入钩子（`record_switch_change` /
  `record_escalate_held`）；**没有实现 `gate.mode/armed/auto_continue`**——那是 rollout 计划 R1/R4。
- 没有真实 `watch_due` 定时器；`advance_to` 是显式 FakeClock；也没有真实进程、真实并发或真实 OS kill。
- 没有 O3 源裁决、没有 O3-B、没有 N→D→A、没有生产 WAL/storage/core 写入；Task 层只是内存。
- `job_exit` 与 `job_completed` 是内存 list 里的 seq 顺序；真实宕机/原子提交/回滚未验证。
- 既有 25 case 的旧 global `state_revision` 仍用于旧的 stale 单元检查；新 per-object 规则与它并存，不宣称旧的全局字段已删除。
- all-off 基线只是试验台的可观测读数，不是产品端到端基线。
