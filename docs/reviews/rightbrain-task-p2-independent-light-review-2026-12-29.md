# 独立轻复核 · Helix-Mind P2（RuntimeTask / 两 Job / per-object revision，2026-12-29）

- **复核身份**：独立复核者；未参与 P2 实现。本次只读源码与既有文档，自行运行命令并尝试证伪；没有修改代码、合同、计划或任何既有文件，只新建本报告。
- **结论**：**REQUEST_CHANGES**。P2 的 30/30、确定性哈希和 16/16 mutants 都能复现，但当前实现仍有与已签合同直接冲突的行为，且其中两处被现有测试的绿灯掩盖；另有 1 处计划文档仍保留已被 `b4bd270` 勘误掉的旧排序定义。**本复核不签 Gate 2**；是否、何时签仍由 Accountable 决定。
- **复核锁定**：`helix-mind` HEAD `2ddf471`（开始时 HEAD 为 `92fcfcf`，期间仅新增文档提交 `2ddf471`；锁定时代码文件与 `b4bd270` 字节一致，详见 §2）。以下行号均以该锁定版本为准。
- **范围**：`1b3d0d0`（两条旧残留）、`9f046d2`（P2）、`b4bd270`（排序勘误）；合同 v0、P2 计划与 Gate 2 段、P2/inventory/probe 复核文档、原型四文件。

## 1. 结论先行

**REQUEST_CHANGES**，不是 `PASS`，也不只是 `PASS_WITH_NOTES`。阻断项：

1. **`failed` Task 不要求失败证据/读数**：只给 `close_reason` 即成功；即使传入 `evidence_refs` 也被忽略。这违反合同 §1.1，且 P2 验收明确要求 failed/cancelled/done 的证据。
2. **process/fact 并没有真正分层**：`approval_consumed` 同时在两套词典里，`_consume_approval` 也确实分别向 fact 和 process 写了同名事件；合同明确“禁止同名混层”。此外事实侧使用 `approval_decision`，未采用合同/计划共用的 `hitl_decision`。
3. **`confirm_stopped(..., "completed")` 缺 `job_completed` process**：公共 API 能把 Job 写成 `completed` 并只写一条 `job_exit` fact，但没有对应的终态 process；违反合同“任一 Job 状态迁移写 process”和 §3.1“所有终态”的回执→终态规则。
4. **事件公共字段未落地**：合同 §3 的 `rev_scope{task_revision?, job_revision?}`、`policy_rev`、`actor_id`、`refs{}` 在当前事件中基本不存在；P2 现有断言只查了 `schema` 与“不叫 `job_id`/`task_ref`”。
5. **受信人类权限超出合同**：`human:owner` 可以直接把 Task 推到 `done`/`failed`；合同只明确授予已认证人类“取消/终止”，`done`/`failed` 是 owner 提交并交 ControlPlane 验证，不是人类直接完成。

另有必须随本轮修正的文档不一致：**计划 §3 仍写 priority-first 排序**，与合同 §5、代码及 P2 复核报告冲突；`b4bd270` 的“统一排序”只改了计划里的证据行，漏了 §3 的定义。

## 2. 锁定状态与边界

### 2.1 Git 与文件锁定

- 开始时：`HEAD=92fcfcf`，工作区有他人未提交的 `docs/helixECO/handoff/HANDOFF.md` 修改；目标报告不存在。
- 复核期间：出现文档提交 `2ddf471`（新增计划顶部 3 行 Gate 2 范围声明、调整 HANDOFF/Anaphase 复核文档），**未改 P2 代码、合同或 P2 复核报告**。复核结束时工作区干净。
- `git diff b4bd270..HEAD` 仅涉及 7 个文档路径；对 `prototypes/rightbrain_gate/`、合同、P2 报告与 inventory/probe 报告做 diff 时，唯一差异是计划顶部新增的 Gate 2 范围说明（+3 行）。原型与合同相对 `b4bd270` 字节未变。
- 复核锁定 SHA-256：

| 文件 | SHA-256 |
|---|---|
| [runtime.py](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py) | `075e974029736cbfcd22af7342a6a018fb2647b820ffdd389af3c47d4aca181d` |
| [cases.py](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py) | `4b27d3600afce3c4d9d2d02339b3c1d1a6d059f7f4ff7341dd255ddeac9872b4` |
| [probe.py](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/probe.py) | `4fc7fe37be67ee15ee888ce6e4abf391894a1c3109ccf0e61beeffe7105b16dc` |
| [rightbrain-task-contract-v0.md](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md) | `a4eac798ab5631ed02a3fda1c11b9246b6642c94d55bbb74efcbe81dd7b1cbbf` |
| [result.json](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/assets/rightbrain-task-p2-2026-12-27/result.json) | `5dad3c0a8f6d04391088bbd206872de0385d3ac511a74a1ef8888b19d7166d12` |
| [result.txt](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/assets/rightbrain-task-p2-2026-12-27/result.txt) | `bb9b9aa006bf5016a9a36b6bd3ccd18e49e7233daf0db79497b0bc8b358a5212` |

### 2.2 边界

- `1b3d0d0^..b4bd270` 的改动路径只有 `prototypes/rightbrain_gate/` 与 `docs/` 下的计划/合同/复核及证据文件；没有 `crates/`、`src/`、Cargo/包清单或其他生产路径，**无新 crate、无生产 WAL/storage/core 改动**。
- **没有改 Anaphase**：`b4bd270` 及两个 P2 提交的路径里没有 Anaphase 文件；只读核对 `/Users/jason/Developer/Jasonmilk/anaphase-helix` 工作区干净、HEAD `d25f713`（`rs` 分支相对 origin/rs ahead 10，但无未提交修改）。
- **没有进入 P3**：没有真实 timer、持久化、真实进程/OS kill/并发、O3-B；`runtime.py` 只 import 标准库的 `collections`/`dataclasses`/`typing`，没有 wall clock、random、网络或文件/存储写入。证据仍是假时钟内存 twin。
- **文档没有声称 Gate 2 已签**：[计划](/Users/jason/Developer/Jasonmilk/helix-mind/docs/PLAN-operating-substrate-2026-12-27.md#L3-L7)、[合同](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L3-L4)、[P2 报告](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/rightbrain-task-p2-2026-12-27.md#L91-L100)、[README](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/README.md#L31-L35) 都写 Gate 2 待审签/尚未独立复核；P3 未开始。计划当前顶部明确 Gate 2 仅确认 P2 内存语义证据。

## 3. 实际运行的命令与关键输出

### 3.1 全量 probe 与确定性

```text
$ python3 prototypes/rightbrain_gate/probe.py --all
...
SUMMARY passed=30 failed=0 total=30
exit=0

$ python3 prototypes/rightbrain_gate/probe.py --all --json > run1.json   # exit=0
$ python3 prototypes/rightbrain_gate/probe.py --all --json > run2.json   # exit=0
cmp run1.json run2.json            -> 0
sha256(run1.json) = 5dad3c0a8f6d04391088bbd206872de0385d3ac511a74a1ef8888b19d7166d12
sha256(run2.json) = 5dad3c0a8f6d04391088bbd206872de0385d3ac511a74a1ef8888b19d7166d12
cmp run1.json docs/reviews/assets/rightbrain-task-p2-2026-12-27/result.json -> 0
cmp fresh result.txt docs/.../result.txt -> 0
```

- 30 个 case 全部保留，无 skip/unknown；JSON 的 `passed=30, failed=0, total=30`。
- 与报告声明的 `5dad3c0a...` 精确一致；提交的 `result.json` 也是同一文件；`result.txt` 与重跑输出逐字节一致。
- P2 关键 case detail 与报告一致：`task_two_jobs_per_object_revision` 两个 Job revision `[6, 6]` 且 task revision 未变；`task_priority_tie_break` 的 `order=["job-2","job-1","job-3"]`、`no_preempt=["job-1","job-2"]`、`nulls_last=["job-2","job-1"]`、`scheduling_order_no_preempt=["job-1","job-2"]`；`event_dictionary_and_exit_order` 为 `exit_before_complete=true`；`p2_all_off_baseline_diff` 为 `byte-equal`、facts=1、stage_events=10、timer_due=1。

### 3.2 mutants：不只看 PASS 汇总

`python3 prototypes/rightbrain_gate/probe.py --case mutants` 退出 0，输出 16/16。为检查“红灯发生在哪里”，我在内存中包裹 `subprocess.run` 捕获了 16 个子进程的完整输出：**16 个子进程全部 rc=1，均打印 `FAIL <target>`，且都是目标 case 的 AssertionError，不是语法/导入错误**。

| mutant | target case | 捕获到的失败断言（截断） |
|---|---|---|
| allowed_once_branch_removed | hitl_closed_set_and_single_use | `Rejected was treated as approval` |
| boot_epoch_guard_removed | approval_replay_after_restart | `post-restart replay not epoch-invalid: APPROVAL_ALREADY_CONSUMED` |
| undeclared_guard_removed | undeclared_blocked_even_with_hitl | `undeclared stop was not rejected: STOP_REQUESTED` |
| irreversible_guard_removed | irreversible_no_auto_stop | `ordinary StopJob allowed for irreversible` |
| issued_by_consistency_removed | principal_spoofing | `worker spoof not rejected: UNAUTHORIZED_ISSUER` |
| single_use_guard_removed | hitl_closed_set_and_single_use | `reuse not rejected: APPROVED` |
| approval_target_guard_removed | approval_target_binding | `approval crossed job targets: STOP_REQUESTED` |
| human_allowlist_removed | principal_spoofing | `unlisted human prefix accepted: QUEUED` |
| idempotency_scope_removed | envelope_replay_and_expiry | `supervisor same key was swallowed by human scope: IDEMPOTENCY_KEY_CONFLICT` |
| idempotency_cache_rejections_restored | envelope_replay_and_expiry | `rejected result poisoned key: IDEMPOTENCY_KEY_CONFLICT` |
| idempotency_payload_guard_removed | envelope_replay_and_expiry | `changed params reused key as replay: IDEMPOTENT_REPLAY` |
| phase_active_cap_removed | silent_compile_no_false_alarm | `phase cap did not end suppression` |
| task_done_evidence_guard_removed | task_status_evidence_and_permissions | `done accepted without evidence` |
| task_status_permission_guard_removed | task_status_evidence_and_permissions | `supervisor changed task status` |
| per_object_job_revision_guard_removed | task_two_jobs_per_object_revision | `own jobB progress did not stale its old reading` |
| priority_tie_break_key_removed | task_priority_tie_break | `same-time order is not P0 then submission order: ['job-1','job-2','job-3']` |

结论：mutation harness 本身不是假 mutant，也不是只抓 red exit；但它是**有界**的，只覆盖已写出的分支，不能证明未写出的合同要求（见 §6）。

### 3.3 all-off before/after

```text
sha256(before.json) = 8b98200b4995b173dda9a1bf8650394bc16efc706920f04102b6d1d93f32a812
sha256(after.json)  = 8b98200b4995b173dda9a1bf8650394bc16efc706920f04102b6d1d93f32a812
cmp before.json after.json -> 0
```

独立用当前代码重算该固定 benign 场景，得到 live JSON **同时等于 before 与 after**（三者 canonical JSON 相同，canonical sha256 `9ee25ce5ceb00473a6b5cbabf2a99e870a1ab7fef15850bc2a54433d974628b0`；文件哈希另含末尾换行）。因此“before/after 可观测 JSON 相等”这一事实为真。限制见 §7。

## 4. 独立验证通过/部分通过的项目

- **RuntimeTask 基本模型与证据框架**：Task 字段、`open/waiting/blocked/done/failed/cancelled`、终态拒绝回写、done 空证据/不可展开证据拒绝、cancelled 必须有非空 reason、done/cancelled fact、per-task revision 均能工作。`failed` 缺口见 R1，人类权限越界见 R5。
- **同 Task 两并发 Job**：同一 Task 可挂两个 running Job，`job_ids` 两者均记录；jobA progress 只增 jobA revision，不增 jobB 和 task_revision；旧 jobB reading 在 jobA progress 后仍可用，在 jobB 自己 progress 后被 `STALE_STATE_REVISION` 拒绝。另测 Task 字段变化（新增 checkpoint/link）后，Task revision 变化会使带旧 task revision 的 reading 被拒；这符合“实际读到的对象变更才 stale”。
- **排序**：独立用更苛刻的组合验证——同 due=100 的晚提交 P0（job-4，seq=4）排在早提交 P1（job-1，seq=1）前；due=200 的 P0 排在它们之后；**null due 的 P0 虽优先级最高仍排最后，且 `advance_to` 永不触发它**。实测 `scheduling_order=[('job-4','P0',100,4), ('job-1','P1',100,1), ('job-3','P0',200,3), ('job-2','P0',None,2)]`，`timer_due=[('job-4',100),('job-1',100),('job-3',200)]`。due 先于 priority、同 due 才按 priority、nulls last、不抢占更早 due 均成立。
- **终态回执顺序（已覆盖的路径）**：`finish_job` 和 `fail_job` 都是 `job_exit` fact seq 小于 `job_completed`/`job_failed` process；failed/cancelled/unknown 的停止路径也有 `stop_receipt` fact 在前。未覆盖的 `confirm_stopped("completed")` 见 R3。
- **switch_changed / escalate_held 不是运行开关**：调用两个写入钩子后，去掉 `stage_events` 的 replay snapshot 逐项完全不变（job/task/approval、stats、状态、revision 都未变）；Gate 对象没有 `armed`/`mode`/`auto_continue` 属性；只新增两条 process 事件。它们确为词典/审计钩子，不是 P2 开灯或改 Gate 行为。
- **1b3d0d0 两条旧修复仍有效**，不是过时痕迹：见 §7。
- **测试并非全靠返回字面量**：关键路径确实检查 stats、job/task state、revision 和真实事件列表；30/30 不是纯 detail 字符串自证。但存在下述断言覆盖盲区形成的假绿。

## 5. 发现的问题（含 file:line 与重现）

### R1（阻断）failed Task 缺证据/失败读数，测试把无证据行为当作正确

- 合同要求：[rightbrain-task-contract-v0.md:41](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L41) 对 `failed` 明确写“要求 `close_reason` + 证据/失败读数”；任务计划 Gate 2 也写“Task（含 failed/cancelled/done 证据）”。
- 实现：[runtime.py:411-420](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L411-L420) 只对 `done` 检查 refs；对 `failed`/`cancelled` 只检查 reason。[runtime.py:423-435](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L423-L435) 对 failed 只写 `task_close_evidence`，字段为 `outcome/reason/decided_by`，没有 evidence refs/失败读数；调用方传入的 `evidence_refs` 对 failed 直接被忽略。
- 测试：[cases.py:914-923](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L914-L923) 在“failed task”中用空 evidence 加一个 reason，断言成功，并把它当作正确读数；[P2 报告:37](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/rightbrain-task-p2-2026-12-27.md#L37) 也只列 close_reason。于是该缺口既被测试放过，也不会被任何 mutant 抓到。
- 重现：

```bash
python3 - <<'PY'
import sys; sys.path.insert(0, 'prototypes/rightbrain_gate')
import cases
w = cases._fresh()
tid = w.create_task('failed without evidence')
r = w.change_task_status(cases.OWNER, tid, 'failed', close_reason='build broke')
t = w.tasks[tid]
print(r.ok, r.code, t.status, t.close_reason, t.completion_evidence_refs)
print([e for e in w.ledger if e['kind'] == 'task_close_evidence'])
PY
# 输出首行：True TASK_STATUS_CHANGED failed build broke []
# 即使传 evidence_refs=['ev:out-1']，completion_evidence_refs 仍为 []，fact 仍只有 reason。
```

### R2（阻断）process/fact 仍同名混层，且事实词典未对齐 `hitl_decision`

- 合同：[rightbrain-task-contract-v0.md:74-91](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L74-L91) 把词典分成 process/fact，并明确“禁止同名混层”，列出 `hitl_requested`（process）与 `hitl_decision`（fact），还说 `hitl_resolved` 不是唯一词典。
- 实现：[runtime.py:31-42](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L31-L42) 的 `PROCESS_EVENT_KINDS` 与 `FACT_EVENT_KINDS` 交集包含 `approval_consumed`；[runtime.py:861-864](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L861-L864) 对同一次消费先写 fact `approval_consumed`，再写 process `approval_consumed`。事实侧审批结论事件实际叫 `approval_decision`（[runtime.py:798](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L798)、[818](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L818)、[833](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L833)），合同/计划写的共用名 `hitl_decision` 没有实现。
- 测试：[cases.py:1050-1053](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L1050-L1053) 只做“每个 stage kind 在自己的集合里、每个 fact kind 在自己的集合里”的 membership 断言；**只要 kind 同时在两个集合里，这个断言仍全绿**，没有交集为空、也没有 `hitl_decision` 的检查。这是典型假绿。
- 重现：

```bash
python3 - <<'PY'
import sys; sys.path.insert(0, 'prototypes/rightbrain_gate')
import runtime, cases
print('dictionary overlap:', sorted(runtime.PROCESS_EVENT_KINDS & runtime.FACT_EVENT_KINDS))
w = cases._fresh(); jid = w.open_job()
r, aid = cases._stop_with_approval(w, jid, 'stop-overlap', 'fp-overlap')
print([(e['seq'], e['layer'], e['kind']) for e in (w.stage_events + w.ledger)
       if e['kind'] in ('approval_consumed', 'approval_decision')])
print('membership-only checks pass:',
      all(e['kind'] in runtime.PROCESS_EVENT_KINDS for e in w.stage_events) and
      all(e['kind'] in runtime.FACT_EVENT_KINDS for e in w.ledger))
PY
# overlap: ['approval_consumed']
# 输出同时含 (fact, approval_consumed) 和 (process, approval_consumed)
```

### R3（阻断）`confirm_stopped("completed")` 只写 job_exit fact，没有 job_completed process

- 合同：[rightbrain-task-contract-v0.md:71](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L71) “任一 Job 状态迁移写 process”；[§3.1:94-103](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L94-L103) 要求所有终态都遵守“回执 fact 先于/原子同提交终态 process”。只有 `job_exit` 而没有终态 process 的路径不成立。
- 实现：[runtime.py:641-665](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L641-L665) 的 `confirm_stopped` 在 `result=="completed"` 分支只把状态置为 completed、写 `job_exit`、再 bump revision；没有 `_stage("job_completed", ...)`。canonical 的 `finish_job` 则在 [runtime.py:615-617](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L615-L617) 正确先 fact 后 process。
- 测试：[cases.py:1031-1044](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L1031-L1044) 的 exit-order case 只走 `finish_job` 和 `fail_job`，没有走 `confirm_stopped("completed")`；[P2 报告:87](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/rightbrain-task-p2-2026-12-27.md#L87) 也只提 cancelled/unknown 停止路径。
- 重现：

```bash
python3 - <<'PY'
import sys; sys.path.insert(0, 'prototypes/rightbrain_gate')
import cases
w = cases._fresh(); jid = w.open_job()
r, aid = cases._stop_with_approval(w, jid, 'stop-cc', 'fp-cc')
w.confirm_stopped(jid, 'completed')
print('state=', w.jobs[jid].state,
      'job_exit=', sum(e['kind']=='job_exit' for e in w.ledger),
      'job_completed=', sum(e['kind']=='job_completed' for e in w.stage_events))
PY
# state= completed job_exit= 1 job_completed= 0
```

### R4（阻断，或需 Accountable 明确豁免）事件公共字段/版本快照未实现

- 合同：[rightbrain-task-contract-v0.md:59](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L59) 要求事件存 `rev_scope{task_revision?, job_revision?}` 快照；[§3:76-77](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L76-L77) 把 `actor_id`、`runtime_task_id?`、`runtime_job_id?`、`rev_scope`、`policy_rev`、`refs{}` 列为公共字段。
- 实现：[runtime.py:287-309](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L287-L309) 的 `_stage`/`_ledger` 只构造 `schema/seq/kind/now/layer` 再叠加调用方给的字段；全文件没有 `rev_scope`，也没有事件 `policy_rev`/`refs`。P2 新增事件同样不符合：`task_opened`（[runtime.py:368-369](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L368-L369)）、`task_status_changed`（[428-429](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L428-L429)）、`escalate_held`（[448-453](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L448-L453)）都没有公共 actor/revision 包装；只有 `switch_changed` 手工塞了 `actor_id`。另外，HITL 事件把 Job 身份放在通用 `target` 字段（如 `hitl_requested` 的 [784-785](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L784-L785)、`approval_consumed` fact 的 [861-863](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L861-L863)），并没有 `runtime_job_id` 可供按字段 join。
- 测试：[cases.py:1054-1056](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L1054-L1056) 只断言 `schema` 存在且没有名为 `job_id`/`task_ref` 的键；因此即使 0 个事件带 `rev_scope`/`policy_rev`，仍会通过。P2 报告 [82-84](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/rightbrain-task-p2-2026-12-27.md#L82-L84) 也没有声称实现这些公共字段。
- 重现：

```bash
python3 - <<'PY'
import sys; sys.path.insert(0, 'prototypes/rightbrain_gate')
import cases
w = cases._fresh(); tid = w.create_task('dict'); jid = w.open_job(runtime_task_id=tid)
w.finish_job(jid, 0, 'ev:out-1')
w.record_switch_change('gate.mode', 'off', 'shadow', runtime_task_id=tid)
w.record_escalate_held(jid, 'RB-STALL-001', 'meter:no_output_elapsed', 'fp')
evs = w.stage_events + w.ledger
for f in ('rev_scope', 'policy_rev', 'actor_id', 'refs'):
    print(f, sum(f in e for e in evs), '/', len(evs))
PY
# 实测：rev_scope 0/10, policy_rev 0/10, actor_id 1/10, refs 0/10
```

### R5（阻断权限项）受信人类可以直接把 Task 标为 done/failed，超出合同授权

- 合同：[rightbrain-task-contract-v0.md:40-47](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L40-L47)：done 由 owner 提证据、ControlPlane 验证；failed 由 owner/ControlPlane；已认证人类授权的是取消/终止。
- 实现：[runtime.py:400-406](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L400-L406) 对 `done`/`failed` 写 `allowed = cp or human or owner`，没有区分“人类只能 cancel/terminate”。`human:owner` 不是该默认 Task 的 owner，却可以直接完成带证据的 done。
- 测试：[cases.py:883-934](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L883-L934) 只测了 Supervisor 拒绝、owner done/failed、owner cancel 拒绝、human cancel 允许，没有测 human done/failed。独立 actor 矩阵实测：`human:owner -> done` 和 `human:owner -> failed` 均为 `True TASK_STATUS_CHANGED`；Supervisor/gate/其它 worker 均拒绝。若产品意图确实是允许已认证人类代 owner 完成，应先改合同/授权矩阵；否则这是越权入口。
- 重现：

```bash
python3 - <<'PY'
import sys; sys.path.insert(0, 'prototypes/rightbrain_gate')
import cases
w = cases._fresh(); tid = w.create_task('matrix')
r = w.change_task_status(cases.HUMAN, tid, 'done', evidence_refs=['ev:out-1'])
print(r.ok, r.code, w.tasks[tid].status)
PY
# True TASK_STATUS_CHANGED done
```

### R6（文档不一致，须随本轮修正）计划 §3 仍是 priority-first 旧排序

- [计划:71](/Users/jason/Developer/Jasonmilk/helix-mind/docs/PLAN-operating-substrate-2026-12-27.md#L71) 仍写：
  `(priority_rank: P0<P1<P2, due_at, submission_seq, task_id, job_id)`。
- 这与已签合同 [§5:118](/Users/jason/Developer/Jasonmilk/helix-mind/docs/spec/rightbrain-task-contract-v0.md#L118) 的 `(due_at, runtime_priority_rank, ...)`、代码 [runtime.py:728-734](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L728-L734) 的 due-first、P2 报告 [27-31](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/rightbrain-task-p2-2026-12-27.md#L27-L31) 的勘误说明冲突。
- `b4bd270` 只改了计划的证据行（当前 [161-165](/Users/jason/Developer/Jasonmilk/helix-mind/docs/PLAN-operating-substrate-2026-12-27.md#L161-L165)）和合同/README/report，漏了 §3 的定义。实现没有因此出错，但“已统一排序”的文档状态不成立，且会误导 P3/后续实现。重现：`sed -n '71p' docs/PLAN-operating-substrate-2026-12-27.md`。

## 6. 测试自证/过拟合与假绿分析

**成立的部分**：

- mutation harness 确实复制当前三个源码、对 `runtime.py` 做一个精确替换（要求 anchor count=1）、在子进程运行目标 case，并要求“非零退出且输出含 `FAIL <target>`”。我捕获了全部子进程的实际 AssertionError，16/16 是真实红，不是导入失败或只靠 PASS 汇总。
- 关键状态机 case 主要看 `w.jobs[...]`, `w.tasks[...]`, `w.stats[...]`, 事件 seq/layer 等可观察状态，不是只检查 detail 字符串。
- all-off case 不是静态比较两个文件：它用当前代码重算 live observables 再与 before 比；我另验证 after 也与两者相等。

**主要假绿/盲区**：

1. **词典互斥未测**（R2）：`cases.py:1050-1053` 的 membership 检查对交集 `approval_consumed` 完全无感。mutant 集里也没有“去掉 process/fact 交集”这类 mutant，因为代码没有这个不变量。
2. **failed 证据未测**（R1）：`cases.py:914-923` 反而把 reason-only failed 当作正确；所以 30/30 不能支持 Gate 2 的“failed 证据”验收。mutant 只测了 done 的 `if not refs`。
3. **终态路径覆盖不全**（R3）：exit-order case 只测 `finish_job`/`fail_job`，漏掉公共的 `confirm_stopped("completed")`；`stop_completed_race` 走的是 `finish_job` 而非 `confirm_stopped`。
4. **公共字段未测**（R4）：`cases.py:1054-1056` 只查 schema 和裸键名；`rev_scope`/`policy_rev`/`refs` 缺失不影响绿灯。
5. **权限矩阵不全**（R5）：没有 human -> done/failed 的反向断言。
6. **all-off 只读 before**：[cases.py:1091-1094](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L1091-L1094) 没有读取 `all-off-observables-after.json`；若 after 与 before 不同，该 case 仍会通过。本次独立核对证明当前三者确实相等，所以这是**测试卫生问题**，不改变事实结论。

结论：现有测试很好地证明了“已写出的分支会按预期红/绿”，但没有完整覆盖合同。mutant 16/16 证明的是分支牙齿，不是验收完备性。

## 7. 非阻断注记与未验证项

- **all-off 仍是原型可观测基线**：不是产品端到端用户响应/真实 job exit/turn/LLM 调用基线；P2 报告已明确这一点。`before.json` 与 `after.json` 是在同一个 `9f046d2` 提交中加入的，因此无法从 git 历史独立证明 before 是在改代码之前捕获；只能用当前 live 重算证明三者在当前代码下相等。作为内存 twin 的 Gate 2 证据可接受，但不能外推为生产保证。
- **证据验证仅到“引用存在”**：`has_ref` 只检查 evidence 字典中有该 key（[runtime.py:337-338](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L337-L338)），不验证 payload 的客观性/结构；例如注册 `None` 也能被 has_ref 接受。原型阶段可接受，但不构成真实证据验证。
- **旧全局 `state_revision` 基本惰性**：world 中除测试手动加一外没有递增点；保留兼容字段，新的 per-object job/task revision 才是有效判定。报告已披露“旧全局字段未删除”，不是 P2 新增缺陷。
- **真实并发/认证/重启/OS kill/真实 timer 未证明**：这不在 P2 范围；`trusted_humans`/`trusted_supervisors` 与 `control-plane` 都是 in-process fixture，`_stop_job` 是同步顺序模拟。P2 报告/README 对这些有明确 non-claim，我没有把它们当生产证据。
- **未验证**：跨 Python 版本/不同解释器的字节稳定性（本次同一环境两次运行）、真实持久化重放、事务原子性、真实多 worker；这些均不应被 Gate 2 的内存语义证据覆盖。

## 8. 1b3d0d0 两条旧修复的轻核

两条都还在当前代码中，且被当前测试/变异实际覆盖，不是过时痕迹：

- **幂等 payload 指纹**：[runtime.py:893-909](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L893-L909) 将 `kind/target/expected_state/params` 规范化成 `payload_fp`，对同 principal+key 的重放任一字段变化报 `IDEMPOTENCY_KEY_CONFLICT`。独立测：同 payload 重放 `IDEMPOTENT_REPLAY`、改 message `IDEMPOTENCY_KEY_CONFLICT`、改 expected_state `IDEMPOTENCY_KEY_CONFLICT`，且只产生 1 次 human steer。对应测试 [cases.py:820-830](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L820-L830)、mutant `idempotency_payload_guard_removed` 均在位。
- **phase_active 累计上限**：[runtime.py:588-599](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/runtime.py#L588-L599) 有 `phase_episode_start`/`phase_active_limit`，持续 phase 最多延到 episode 起点+上限；真实 output 会结束 episode。独立复跑：limit=200 时 watch 250 升级 1 次，limit=1000 时 0 次；output 重置后 episode_start=60、active_until=160。测试 [cases.py:300-304](/Users/jason/Developer/Jasonmilk/helix-mind/prototypes/rightbrain_gate/cases.py#L300-L304) 有有/无 cap 对照，mutant `phase_active_cap_removed` 在目标断言处被杀。

## 9. 建议处置

1. **修 R1**：failed Task 必须同时校验并记录证据/失败读数（或合同若确有意只要求 reason，须先由 Accountable 改合同并同步 Gate 2 验收措辞；不能靠当前绿灯冒充已满足）。
2. **修 R2**：保证 process/fact kind 集合互斥，移除/改名 process 侧 `approval_consumed`；按合同落实 `hitl_decision`（或先明确词典变更），并增加交集为空与真实事件层检查。
3. **修 R3**：`confirm_stopped("completed")` 在 `job_exit` fact 后补 `job_completed` process（或同一原子），并补该路径的 exit-order case。
4. **处理 R4**：落实 `rev_scope`/`actor_id`/`policy_rev`/`refs` 的事件 envelope（至少对 P2 新事件与 rev 快照）；若 P2 明确不做，应由 Accountable 在 Gate 2 范围声明中显式豁免并修改合同，否则测试应覆盖。
5. **处理 R5**：按合同收紧 human 对 done/failed 的直接权限，或取得明确合同变更；补 human/owner/Supervisor/Gate 的完整 actor × status 矩阵。
6. **修 R6**：更新计划 §3 排序键，确保计划、合同、实现、README、P2 报告五处一致。
7. 修复后重跑 `probe.py --all`、两次 `--all --json`、mutants 和 all-off；更新结果文件与各位报告中的 sha 时，保留原始失败/反证记录，不覆盖历史证据。**在 Accountable 签带范围声明的 Gate 2 之前，不进入 P3，不改 Anaphase/生产层。**

---

**复核结论重申：`REQUEST_CHANGES`。** 30/30 与 16/16 是真实、可复现的，但不足以抵消上述已签合同项上的实际缺口；本复核不签 Gate 2，也不修任何代码或文档（除本报告）。
