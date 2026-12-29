# P2 独立轻复核 · 回应与修复（2026-12-29）

- **复核输入**：[独立轻复核报告](rightbrain-task-p2-independent-light-review-2026-12-29.md)，结论 `REQUEST_CHANGES`（锁定 HEAD `2ddf471`，代码 = `b4bd270`）。
- **处置**：**全部接受，零辩解**；只修 P2 原型代码/测试/合同表述/本轮文档。**没有**改独立复核报告、Anaphase、生产层、O3-B；**Gate 2 仍未签（至复审时）**，P3 未开始。
- **范围**：`prototypes/rightbrain_gate/{runtime.py,cases.py}` + `docs/spec/rightbrain-task-contract-v0.md` + `docs/PLAN-operating-substrate-2026-12-27.md` + P2/README 当前读数。

## 逐项修复

| 复核项 | 修复 | 验证 |
|---|---|---|
| **R1** failed Task 无证据也通过 | `RuntimeTask` 增 `failure_evidence_refs`；`change_task_status` 对 `done` 与 `failed` 同样要求**非空且可展开**的 evidence（`runtime.py:440-455` 起）；failed 存 `failure_evidence_refs`，`task_close_evidence` fact 带 `references` | 测试新增 failed 无证据 → `EVIDENCE_REQUIRED`、不可展开 → `UNRESOLVED_REFERENCE`、有效证据 → ok 且记录；新 mutant `task_failed_evidence_guard_removed` |
| **R2** process/fact 同名混层、未用 `hitl_decision` | process 词典去掉 `approval_consumed`；消费只写 fact `approval_consumed`（不再写同名 process）；审批结论 ledger 全部改名 `hitl_decision`；fact 词典加 `hitl_decision`、去 `approval_decision` | 测试断言两词典交集为空、`hitl_decision` 实际写入、`approval_decision` 不再存在；新 mutant `process_fact_overlap_reintroduced` |
| **R3** `confirm_stopped("completed")` 缺 `job_completed` process | `confirm_stopped` 的 completed 分支 fact `job_exit` 后补 `self._stage("job_completed", ... stop_lost_race=True)`（`runtime.py:684`）；并把该路径的 `_bump_job` 提前到事件前，使 rev_scope 为事件当时的版本 | 新 case 走真实 `_stop_with_approval` → `confirm_stopped("completed")`，断言 exit seq < completed；新 mutant `confirm_completed_process_removed` |
| **R4** 事件公共字段/版本快照未落地 | `_stage`/`_ledger` 统一走 `_event_envelope_fields`（`runtime.py:324`）：自动补 `actor_id`、`policy_rev`、`rev_scope{task_revision?, job_revision?}`、`refs{}`；从 job 反查 task；`hitl_requested/hitl_decision` 带 `runtime_job_id` | 测试要求四个世界中**所有** stage/fact 事件含 common fields；`policy_rev` 等于世界当前值；`job_completed.rev_scope.job_revision` 等于当前 job revision；新 mutant `event_rev_scope_removed` |
| **R5** human 可直接 done/failed | 权限矩阵收紧为：done/failed = ControlPlane 或 Task owner；human 只能 cancelled；Supervisor/gate 始终拒绝（`runtime.py:425-437`） | 测试新增 human→done、human→failed 均 `UNAUTHORIZED_ISSUER`；human→cancelled 仍允许；新 mutant `human_task_done_permission_removed` |
| **R6** 计划 §3 仍是旧 priority-first | 计划改为 `(due_at, priority_rank, submission_seq, task_id, job_id)`，null due 最后；与合同 §5、runtime、README、P2 报告一致 | 直接用 `rg` 检查旧串；无新测试（文档） |

## 新读数

```text
python3 prototypes/rightbrain_gate/probe.py --all
SUMMARY passed=30 failed=0 total=30

python3 prototypes/rightbrain_gate/probe.py --case mutants
mutants 21, killed 21
```

- 本轮 mutant 从 16→**21**（原 16 + 5 条针对本复核的修复）。
- 两次 `--all --json` 字节一致；新 result sha256:
  `c1457f2cfa7ddc198bb290f87dd0a2a50cc28835752ae28244291ec50b080120`。
- `result.json` / `result.txt` 已重建；**旧 `5dad3c0a…` 是修复前证据，不再对应当前代码**。
- 固定 benign 场景 all-off before/after 仍逐字节相等，sha `8b98200b…` 未变；无新增 kind、计数仍 10 process/1 fact。
- 合同补：`failure_evidence_refs[]`（failed 必填）；§1.1 failed 行改成“close_reason + failure_evidence_refs 非空且可展开”。
- 解释器: Python 3.9 stdlib；all-off 仍是原型可观测基线，非产品基线。

## 非阻断注记（不再本轮扩工）

- evidence `has_ref` 仍只检“引用存在”，不验证 payload 客观性（原型限制）。
- `actor_id` 缺省由事件内 `principal/decided_by` 或 `control-plane` 提供；不是真实主体认证。
- all-off `after` 文件未在 case 里参与比对（case 只读 before 并重算 live）；独立复核已手动验证当前三者相等。保留为测试卫生注记。
- 真实 timer、持久化、真实 auth、并发、O3-B、Anaphase 改动均未做；修复时 Gate 2 仍待复核（随后已复审并窄签，见下）。
- 复核报告未改；它仍记录修复前的 `REQUEST_CHANGES`，作为反证/历史。

**当时的下一步**：请原独立复核者（`p2-light-reviewer`）对修复后的 HEAD 重看 R1–R6 + 新 mutant/新 sha；
随后复审 `PASS_WITH_NOTES`，Accountable 已窄签 Gate 2（见下）。不进入 P3。

---

**复审结果（2026-12-29）**：`PASS_WITH_NOTES`，R1–R6 全部闭合、无 Gate 2 阻断项；
见 [独立复审报告](rightbrain-task-p2-independent-light-review-recheck-2026-12-29.md)。
**Accountable 2026-12-29「窄签确认!」→ Gate 2 已窄签（仅 P2 内存语义证据）；不进入 P3。**

**当前状态：修复已复审 PASS_WITH_NOTES；Gate 2 已窄签（仅 P2）；P3 不授权。**
