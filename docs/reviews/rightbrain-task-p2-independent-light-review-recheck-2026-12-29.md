# 独立轻复核复审 · P2 修复后（R1–R6 闭合检查，2026-12-29）

- **复核身份**：原独立复核者；未参与 P2 实现，也未参与本次修复。只读代码/合同/计划/旧报告并自行运行命令；只新建本复审报告。
- **结论**：**PASS_WITH_NOTES**。R1–R6 全部闭合；30/30、两次 JSON 字节一致（sha `c1457f2c…`）、21/21 真实 mutants、all-off 仍 `8b98200b…` 均可复现。没有发现仍阻断 Gate 2 的 P2 语义缺口；剩下的是取消路径可选 refs 的校验等非阻断注记。**本复审不签 Gate 2**；是否签、何时签由 Accountable 按窄范围声明决定；不进入 P3。
- **复核锁定**：`helix-mind` HEAD `f796326`（`rs` 分支），工作区干净；真正的代码/合同/测试修复在 `d89e828`，`f796326` 只加入了首轮独立复核报告。首轮旧报告保持原样、未改；本文件是唯一新增文件。
- **范围**：`git diff b4bd270..d89e828 -- prototypes/rightbrain_gate docs/spec/rightbrain-task-contract-v0.md`，以及计划 §3、修复回应 [rightbrain-task-p2-review-response-2026-12-29.md](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/rightbrain-task-p2-review-response-2026-12-29.md)。

## 1. 复审结论

**PASS_WITH_NOTES**。逐项判断：

| 首轮项 | 闭合判断 | 关键证据 |
|---|---|---|
| R1 failed Task 必须证据 | **闭合** | failed 无 evidence → `EVIDENCE_REQUIRED`；引用不存在 → `UNRESOLVED_REFERENCE`；有效证据 → `failure_evidence_refs=["ev:out-1"]`，fact 带 `references`；新 mutant killed |
| R2 process/fact 分层与 `hitl_decision` | **闭合** | 两词典交集 `[]`；`approval_consumed` 只出现在 fact；`hitl_decision` 实际写入且 `approval_decision` 为 0；新 mutant killed |
| R3 `confirm_stopped("completed")` | **闭合** | `job_exit` fact seq 11 → `job_completed` process seq 12；状态 completed；二者 rev_scope 均为最终 job revision；新 mutant killed |
| R4 _stage/_ledger 公共 envelope 与 rev 快照 | **闭合** | 全部非 mutant case 共 597 个事件（542 process / 55 fact）均有公共字段；所有带 job/task 的事件 rev_scope 与事件发出时对象 revision 一致；新 mutant killed |
| R5 human 不能直接 done/failed | **闭合** | `human:owner` → done/failed 均 `UNAUTHORIZED_ISSUER`；human 仍可 cancel；owner/ControlPlane 可 done/failed；Supervisor/Gate/其他 worker 拒绝；新 mutant killed |
| R6 计划旧排序 | **闭合** | 计划 §3 已改为 due-first + nulls last；仓库内不再有旧的 priority-first 计划正文；合同/实现/README/P2 报告一致 |

没有阻断项。下面 §6 的注记均不改变 R1–R6 结论，也不要求 Gate 2 前继续扩工。

## 2. 锁定状态与边界

### 2.1 Git 状态

```text
$ git status --short --branch
## rs
$ git rev-parse --short HEAD
f796326
$ git log --oneline -5
f796326 docs(review): add P2 independent review and fix response
d89e828 fix(p2): close independent review blockers
2ddf471 docs: mark HANDOFF JW-Zen v1 as historical; record narrow Gate 2 scope
92fcfcf docs: record owner confirmation that JW-Zen v4 is current
b4bd270 fix(p2): unify canonical order to due_at then priority
```

- `d89e828` 的改动路径：计划、P2 证据结果/报告、修复回应、合同、README、`runtime.py`、`cases.py`，另有一处相关文档状态同步；**没有**生产代码、crate 清单、Anaphase 文件。
- `f796326` 只加入首轮复核报告；`git diff --exit-code f796326..HEAD -- docs/reviews/rightbrain-task-p2-independent-light-review-2026-12-29.md` 返回 0，旧报告未被修改。
- 只读核对 `/Users/jason/Developer/Jasonmilk/anaphase-helix`：HEAD `d25f713`，工作区干净（`rs` 相对 origin/rs ahead 10，但无未提交修改）；本次修复提交无 Anaphase 路径。
- 复核期间没有发现代码/文档再次变化；目标复审报告在写入前不存在，未覆盖任何文件。

### 2.2 文件锁定哈希

| 文件 | SHA-256 |
|---|---|
| [runtime.py](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py) | `761e5d65d82167c4b8433fe4d8774d74753ca8b5867c85f52705a16ef4842eb7` |
| [cases.py](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py) | `a8d87ebabbd9f71ddb2001dd7928e20ebb17c4a6f1de00044283876e00811080` |
| [probe.py](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/probe.py) | `4fc7fe37be67ee15ee888ce6e4abf391894a1c3109ccf0e61beeffe7105b16dc` |
| [rightbrain-task-contract-v0.md](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md) | `f8fd202f6327ccc05ca7ddcd96ca642759904cfbbe70522b692952d63e990c94` |
| [result.json](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/assets/rightbrain-task-p2-2026-12-27/result.json) | `c1457f2cfa7ddc198bb290f87dd0a2a50cc28835752ae28244291ec50b080120` |
| [result.txt](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/assets/rightbrain-task-p2-2026-12-27/result.txt) | `52df53147b3923289ae194b04875aa249528869bfd55715047e1644fe844e96e` |

- `b4bd270..d89e828` 没有 `crates/`、`src/`、Cargo/包清单或其他生产路径；没有新 crate；没有 WAL/storage/core 改动；没有 O3-B、真实 timer、真实持久化、真实进程/并发；没有进入 P3。
- 当前各文档仍写 Gate 2 待审签（[计划:3-7](/Users/jason/Developer/Jasonmilk/helix-mind/docs/PLAN-operating-substrate-2026-12-27.md#L3-L7)、[P2 报告:3](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/rightbrain-task-p2-2026-12-27.md#L3)、[README:31-36](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/README.md#L31-L36)）。这是正确的；本复审不把 PASS_WITH_NOTES 当签批。

## 3. 重跑命令与关键输出

### 3.1 `--all`

```text
$ python3 prototypes/rightbrain_gate/probe.py --all
...
PASS task_status_evidence_and_permissions   {"cancelled": "cancelled", "done": "done", "done_evidence": ["ev:out-1"], "failed": "failed", "failed_evidence": ["ev:out-1"], "human_direct_done": false}
PASS task_two_jobs_per_object_revision      {"job_revisions": [6, 6], "jobs": ["job-1", "job-2"], "task": "task-1", "task_revision_unchanged": true}
PASS task_priority_tie_break                {"no_preempt": ["job-1", "job-2"], "nulls_last": ["job-2", "job-1"], "order": ["job-2", "job-1", "job-3"], "scheduling_order_no_preempt": ["job-1", "job-2"]}
PASS event_dictionary_and_exit_order        {"dictionary": "process/fact", "exit_before_complete": true}
PASS p2_all_off_baseline_diff               {"baseline": "byte-equal", "facts": 1, "stage_events": 10, "timer_due": 1}
PASS mutants                                {"all_targeted_cases_red": true, ..., "killed": 21, "mutants": 21}
SUMMARY passed=30 failed=0 total=30
exit=0
```

### 3.2 两次 JSON 与提交产物

```text
$ python3 prototypes/rightbrain_gate/probe.py --all --json > run1.json   # exit 0
$ python3 prototypes/rightbrain_gate/probe.py --all --json > run2.json   # exit 0
cmp run1.json run2.json -> 0
sha256(run1.json) = c1457f2cfa7ddc198bb290f87dd0a2a50cc28835752ae28244291ec50b080120
sha256(run2.json) = c1457f2cfa7ddc198bb290f87dd0a2a50cc28835752ae28244291ec50b080120
cmp run1.json docs/reviews/assets/rightbrain-task-p2-2026-12-27/result.json -> 0
cmp fresh result.txt docs/reviews/assets/rightbrain-task-p2-2026-12-27/result.txt -> 0
```

- 新 sha 与请求中的 `c1457f2cfa7ddc198bb290f87dd0a2a50cc28835752ae28244291ec50b080120` 完全一致。
- 报告/README/计划中的新 sha 与提交的 `result.json` 一致；`result.txt` 与本次全量重跑逐字节一致。
- 旧 `5dad3c0a…` 只保留在未改的首轮复核报告中，作为修复前证据；当前文档已明确标注其失效。

### 3.3 `--case mutants`：21/21 及实际失败位置

```text
$ python3 prototypes/rightbrain_gate/probe.py --case mutants --json
status=pass  mutants=21  killed=21  all_targeted_cases_red=True
```

我同样在内存中包裹 `subprocess.run` 捕获了全部 21 个子进程的完整输出：**21 个子进程均为 rc=1，均输出 `FAIL <target>`**。新增 5 条的实际失败：

| 新 mutant | target case | 捕获到的失败 |
|---|---|---|
| task_failed_evidence_guard_removed | task_status_evidence_and_permissions | `AssertionError: failed allowed without evidence` |
| human_task_done_permission_removed | task_status_evidence_and_permissions | `AssertionError: human directly completed task` |
| event_rev_scope_removed | event_dictionary_and_exit_order | `AssertionError: event envelope missing common fields` |
| confirm_completed_process_removed | event_dictionary_and_exit_order | `StopIteration`（这是真实的行为失败；测试用 `next(...)` 取不到 `job_completed`，不是语法/导入错） |
| process_fact_overlap_reintroduced | event_dictionary_and_exit_order | `AssertionError: process/fact dictionaries overlap: ['approval_consumed']` |

原 16 条也仍全部在各自目标断言处失败，包括原有的 done evidence、permission、per-object revision、priority tie-break、idempotency payload、phase cap 等；不是只凭汇总 `pass` 判定。详见旧报告表格或本次捕获日志。**结论：21/21 真 mutant killed，无假 mutant。**

### 3.4 all-off 基线

```text
sha256(all-off-observables-before.json) = 8b98200b4995b173dda9a1bf8650394bc16efc706920f04102b6d1d93f32a812
sha256(all-off-observables-after.json)  = 8b98200b4995b173dda9a1bf8650394bc16efc706920f04102b6d1d93f32a812
cmp before after -> 0
```

独立用当前代码重算 `_all_off_observables()`，得到 **live == before == after**（三者 JSON 相同；canonical sha256 仍为 `9ee25ce5ceb00473a6b5cbabf2a99e870a1ab7fef15850bc2a54433d974628b0`，文件哈希 `8b98200b…` 是 canonical + 末尾换行）。场景仍是 10 process / 1 fact、1 次 timer_due、0 次升级/监督唤醒，hash 未变。

## 4. R1–R6 闭合的独立证据

### R1（闭合）failed Task 证据

- 合同新增 `failure_evidence_refs[]` 与 failed 行要求（[合同:28](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L28)、[42](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L42)）。
- 实现：[runtime.py:437-446](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L437-L446) 对 failed 校验非空与可展开；[runtime.py:447-464](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L447-L464) 写入 `failure_evidence_refs` 与 fact `references`。
- 独立复跑：

```text
无 reason / 无证据      -> (False, CLOSE_REASON_REQUIRED, open, [])
有 reason / 无证据      -> (False, EVIDENCE_REQUIRED, open, [])
有 reason / 引用不存在  -> (False, UNRESOLVED_REFERENCE, open, [])
有 reason / 有效证据    -> (True, TASK_STATUS_CHANGED, failed, ['ev:out-1'])
fact: task_close_evidence references=['ev:out-1']; rev_scope={'task_revision': 2}
```

- 测试 [cases.py:914-935](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L914-L935) 覆盖空证据、缺失引用、有效证据与 fact references；`task_failed_evidence_guard_removed` 在该断言处红。**R1 闭合。**
- 非阻断边界见 §6 注 1（cancelled 的可选 refs）。

### R2（闭合）process/fact 分层与 `hitl_decision`

- 实现词典 [runtime.py:31-42](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L31-L42) 交集为空；审批结论统一写 `hitl_decision` fact（[runtime.py:830](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L830)、[851](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L851)、[867](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L867)），消费只写 fact `approval_consumed`（[runtime.py:896-898](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L896-L898)），不再写同名 process。
- 独立复跑：

```text
dictionary overlap: []
has hitl_decision=True, approval_decision=False
approval_consumed layers: ['fact']
fact events in approval flow: [(hitl_decision, runtime_job_id=job-1), (approval_consumed, runtime_job_id=job-1)]
```

- 测试 [cases.py:1056-1083](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L1056-L1083) 直接断言交集为空、`hitl_decision` 存在且 `approval_decision` 不再出现于任何事件；新增 mutant 在交集断言处红。**R2 闭合。**

### R3（闭合）`confirm_stopped("completed")` 终态顺序

- [runtime.py:677-684](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L677-L684)：`completed` 分支先 bump job revision，再写 `job_exit` fact，再写 `job_completed` process。
- 独立复跑 `_stop_with_approval → confirm_stopped("completed")`：

```text
state=completed, job_revision=5
job_exit facts:      [(seq=11, layer=fact, rev_scope={'job_revision': 5})]
job_completed prc:   [(seq=12, layer=process, rev_scope={'job_revision': 5})]
counts: job_exit=1, job_completed=1; order_ok=True
```

- 测试 [cases.py:1085-1095](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L1085-L1095) 验证 fact seq < process seq；新 mutant `confirm_completed_process_removed` 以真实行为失败杀死。**R3 闭合。**
- `finish_job`、`fail_job`、`confirm_stopped(cancelled/unknown)`、`reconcile_unknown` 的 rev_scope 也都测到与最终 revision 一致。

### R4（闭合）公共 envelope 与 rev 快照

- `_event_envelope_fields` 在 [runtime.py:324-344](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L324-L344)：补 `actor_id`、`policy_rev`、`rev_scope`（从 job/task 当前对象取 revision）、`refs{}`；`_stage`/`_ledger` 所有入口统一调用（[288-311](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L288-L311)）。`confirm_stopped` 等变更路径把 `_bump_job` 放在事件前（如 [681-684](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L681-L684)）。
- 我的全 case 仪表化检查（只读，在内存中包裹 `_stage`/`_ledger`，不改源码）：跳过 `mutants` 的 29 个 case 共产生 **597 个事件（542 process / 55 fact）、43 种 (layer, kind)**；所有事件均含四个公共字段、layer 与词典一致、actor/policy/refs 类型正确；所有带 `runtime_job_id`/`runtime_task_id` 且对象存在的事件，其 `rev_scope` 与事件发出时对象 revision 一致。**0 个 envelope/revision 错误。** 其中 120 个事件无 job/task tie（如 notice/gate/hook 等），rev_scope 为 `{}`，符合这些事件没有对象目标的语义。
- 测试 [cases.py:1109-1117](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L1109-L1117) 覆盖四个世界所有事件的字段和 policy/rev；新增 mutant `event_rev_scope_removed` 在 field 断言处红。**R4 闭合。**
- 非阻断语义细节见 §6 注 2/3（actor_id fallback、refs 目前为空；不是字段缺失）。

### R5（闭合）Task 权限矩阵

- [runtime.py:426-434](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L426-L434)：done/failed 只允许 `cp or owner`；cancelled 允许 `cp or human`；其它状态只允许 cp。人类不能再直接 done/failed。
- 独立矩阵（每次新 Task）：

```text
control-plane -> done: True,  failed: True,  cancelled: True
owner-1       -> done: True,  failed: True,  cancelled: False UNAUTHORIZED_ISSUER
human:owner   -> done: False UNAUTHORIZED_ISSUER, failed: False UNAUTHORIZED_ISSUER, cancelled: True
supervisor:1  -> done/failed/cancelled 全部 False UNAUTHORIZED_ISSUER
gate          -> 全部 False UNAUTHORIZED_ISSUER
worker-2      -> 全部 False UNAUTHORIZED_ISSUER
```

- 测试 [cases.py:946-955](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L946-L955) 覆盖 human done/failed 拒绝、human cancel 仍允许；新 mutant `human_task_done_permission_removed` 在 human 直接完成断言处红。**R5 闭合。**

### R6（闭合）计划排序正文

- 计划当前正文 [PLAN:72](/Users/jason/Developer/Jasonmilk/helix-mind/docs/PLAN-operating-substrate-2026-12-27.md#L72) 已是：
  `(due_at, priority_rank: P0<P1<P2, submission_seq, task_id, job_id)`，`due_at=null` 排最后；同刻优先级只作 tie-break。
- 全仓搜索计划正文不再出现旧的 `(priority_rank, due_at, ...)` 定义；合同 §5 [119](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L119)、runtime job_order_key [760-766](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L760-L766)、README、P2 报告一致。旧字符串只留在“勘误历史”说明中。
- 独立排序边界：P0/P1 同 due=100 时，晚提交 P0 仍排在早提交 P1 前；due=200 的 P0 排后；null 的 P0 排最后且不被 `advance_to` 触发。**R6 闭合。**

## 5. 测试是否仍有自证/假绿

- **不是假 mutant**：21 个子进程均非零退出、输出目标 `FAIL`，新增 5 条除 `confirm_completed_process_removed` 用 `next()` 触发 StopIteration 外，其余均命中明确 `AssertionError`；旧 16 条仍在原目标断言处红。mutant harness 的 anchor count=1、子进程隔离与“rc 非零 + FAIL target”门槛仍有效。
- **R1/R2/R3/R5 的新断言都已直看 state/fact/seq/词典**，不是仅凭 detail 字段；新 mutant 也能让这些断言变红。
- **R4 的套件断言相对较窄**：它只检查四字段存在、四个世界的 policy、以及 `job_completed` 的 job revision；但实现把所有 `_stage`/`_ledger` 统一走同一 helper。本次独立仪表化跑完全部 597 个事件，未发现字段缺失或对象 rev 错配；未发现“绿灯但行为不对”的必需路径。`refs` 空占位、actor fallback 属于语义深度问题，见下。
- **all-off case 仍只读 before 文件**（[cases.py:1148-1155](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L1148-L1155)），不读 after；本次独立验证 live==before==after，且两文件 hash 相同，所以事实结论成立。测试卫生问题保留非阻断。
- **旧 25 个 O3-A case 全部仍通过**；没有删除、跳过或放宽旧断言来换取绿灯。

## 6. 新发现/非阻断注记

以下均**不构成 R1–R6 阻断**，也不改变 PASS_WITH_NOTES：

1. **取消路径的可选 refs 未校验（新边界）**：`change_task_status(HUMAN, tid, "cancelled", close_reason="user cancelled", evidence_refs=["ev:missing"])` 会成功，并在 `task_close_evidence` fact 中记录 `references=["ev:missing"]`。合同对 cancelled 只要求 `close_reason`，所以必需路径正确；但代码现在把取消时调用方顺手传入的 refs 原样写入 fact，未做 `has_ref` 检查。建议要么忽略取消时的 refs，要么只要非空就按 done/failed 同等校验。属数据卫生，不是 Gate 2 语义阻断。
2. **`actor_id` 是缺省值而非完整行为主体**：响应已声明“由 principal/decided_by 或 control-plane 提供，不是真实主体认证”。实测 `human_steer_queued` 的 `actor_id` 为 `control-plane`，而同一命令的 `command_settled` 记录 `principal=human:owner`；被拒的 spoof 命令也记 `actor_id=control-plane`。可经 `command_id` 关联真实 principal，且不是真实认证；若要靠 actor_id 单独做审计，后续需补齐。非阻断。
3. **`refs{}` 目前是空占位**：597 个事件中 `refs` 均存在但非空数为 0；证据引用仍放在 `references`、`output_ref` 等既有字段。合同只要求公共字段存在，测试也只查存在；实现满足本轮 R4，但未来若消费方期待统一从 `refs` 取引用，需要先冻结内容约定。非阻断。
4. **`confirm_completed_process_removed` 以 StopIteration 杀死**：测试 `next(...)` 没有 default，删掉 `job_completed` 后不是以命名 AssertionError 失败；仍是真实行为红、不是假 mutant。README 的 “own assertion” 描述对这一条略不精确，后续可加 `default=None` + 明确断言，使失败信息更清晰。非阻断。
5. **既有边界未被本次修复改变**：`has_ref` 仍只验证引用键存在，不验证 payload 客观性（例如 `ev:nil -> None` 仍可被 done 接受）；all-off 基线仍只是原型可观测读数，不是产品端到端基线；FakeClock/单 worker/内存状态、无真实 auth/OS kill/O3-B。这些在 P2 报告/README 中均已披露，不属于 R1–R6 回归。
6. **旧 O3-A 无 RuntimeTask 的兼容路径仍在**：旧 case 的 job 事件仍把字符串 `task_ref`（如 `task-1`）在 wire 上映射为 `runtime_task_id`，但没有对应 `RuntimeTask` 对象；本轮没有把它当 P2 外键证据。P2 新建的 Task→Job 路径及新测试均使用真实 Task。若未来要求所有事件 `runtime_task_id` 必须可解析到 RuntimeTask，需另立兼容清理，不阻塞本轮内存语义 Gate 2。

## 7. 最终意见

**PASS_WITH_NOTES**。R1–R6 已有独立代码阅读、重跑、反证和跨 case envelope 检查支撑；30/30、`c1457f2c…`、21/21、all-off `8b98200b…` 全部复现。仍保留取消时可选 refs 的校验等非阻断注记；**本复审不签 Gate 2、不启动 P3、不改 Anaphase 或生产层**。Accountable 可据此决定是否按窄范围声明签 Gate 2；首轮旧复核报告保持原样，仍记录修复前的 `REQUEST_CHANGES`。

---

**结论重申：`PASS_WITH_NOTES`；无 Gate 2 阻断项；本报告不构成 Gate 2 签署。**
