# rightbrain_gate — O3-A Job Runtime / PostHint / HITL prototype + P2 Task substrate twin

This directory is the **scripted, in-memory twin** for the Accountable-approved
v4 Job Runtime / PostHint / HITL technical guidance. It is **not production code**.

- **Scope**: O3-A only (runtime memories, no production WAL/storage/core writes,
  no cross-restart persistence promise), O1-A (all StopJob need human AllowedOnce),
  O5 closed (no unverified advisory hints), O2 aligned to the existing four-value
  HITL outcome set. The 2026-12-27 P2 extension adds RuntimeTask, two concurrent
  in-memory jobs per Task, per-object revisions, deterministic priority order,
  and the process/fact event dictionary — still fake-clock only.
- **No** `MemoryTriage`, Gate LLM, dynamic-depth formula, auto threshold change,
  real OS kill, network, wall clock, or random source.
- **No claim**: a green probe is a scripted-twin sanity check, not a product
  acceptance, not `runtime_fact`, and not O3-B evidence.

## Run

```bash
# from Helix-Mind repo root
python3 prototypes/rightbrain_gate/probe.py --list
python3 prototypes/rightbrain_gate/probe.py --case job_yield_resume
python3 prototypes/rightbrain_gate/probe.py --all
python3 prototypes/rightbrain_gate/probe.py --all --json > /tmp/rightbrain-probe.json
```

Python 3.9+ standard library only. Exit 0 means every selected case passed;
any failed or unknown case makes the command exit 1. A failure prints the
assertion and traceback; there is no skip-green path.

**Current reading (2026-12-29, P2 after independent review fixes; Gate 1 signed, Gate 2 narrow-signed)**: `--all` → `SUMMARY passed=30 failed=0 total=30`;
the JSON output is byte-identical across two runs. This is a P2 twin reading,
not production acceptance; Gate 2 approval is narrow to the P2 in-memory twin only. See
`docs/reviews/rightbrain-task-p2-2026-12-27.md` and
`docs/reviews/assets/rightbrain-task-p2-2026-12-27/result.json` (sha256 begins `c1457f2cfa7ddc19`).
The independent light review first returned `REQUEST_CHANGES`; see
`docs/reviews/rightbrain-task-p2-review-response-2026-12-29.md`.
The recheck returned `PASS_WITH_NOTES` (R1–R6 closed; Accountable gave narrow Gate 2 sign-off on 2026-12-29; P3 not authorized).
The earlier 25/25 O3-A evidence remains at `docs/reviews/rightbrain-gate-probe-2026-12-26.md`.

`--case mutants` is now a **real source mutation** check: it copies the three
code files to a temporary directory, replaces a real branch in the copied
`runtime.py` (AllowedOnce, epoch, undeclared, irreversible, issued_by, single-use,
approval target, human allowlist, idempotency scope/caching/payload fingerprint,
phase cap, task-done evidence guard, task-failed evidence guard, task-status permission guard,
human-task-done permission guard, per-object job-revision guard, priority tie-break,
event rev_scope, confirm-completed process, process/fact dictionary overlap),
and runs the target case in a subprocess. It accepts only a non-zero
exit **with** `FAIL <target>` (a syntax/import error does not count). Current
result: 21 mutants, 21 killed. This is still a bounded mutant set, not exhaustive
mutation testing.

## What is simulated

- `FakeClock`/`World.advance_to(t)` — explicit integer time; zero wall clock.
  `TimerDue` is fired by the driver at `watch_due_at`; there is no polling loop.
- `Job` state machine — `submitted → running → stop_requested → completed |
  cancelled | unknown`; the `stop_lost_race` flag lives on `completed`.
- `Meter` — only observed fields (age, progress kind, watched due).
- `Gate` — 0-token deterministic routing; returns `Ignore | Escalate` in this
  prototype (the v2 `Mechanical` enum is reserved and never dispatches worker
  commands here).
- `Control Plane` — common command envelope, authenticated-principal check,
  expected state, TTL, idempotency, validation of tool declarations.
  Idempotency is scoped by authenticated principal and only applied results may
  become replayable; different command kinds/targets/expected-state/params under
  the same key conflict.
- HITL — request state (`awaiting_decision → resolved`) separate from the
  four-value outcome: `AllowedOnce | Rejected | Cancelled | Unavailable`.
  `AllowedOnce` is single-use and bound to command id + target job + args
  fingerprint. Human/supervisor principals come from an in-process allowlist
  fixture (`trusted_humans`/`trusted_supervisors`), not prefix checks; this is a
  prototype fixture, not real authentication.
- `PostHint` / `HumanSteer` — queued → delivered → seen → accepted/ignored/
  dismissed; `expired_unseen` for a delivered but never-seen hint. In this
  prototype O5 is closed, so only evidence-backed `HARD_SIGNAL` hints are
  accepted.
- `WakePacket` — derived from the in-memory runtime views and checkpoints;
  original owner id, context and checkpoint refs; missing refs ⇒
  `UNRESOLVED_REFERENCE`.
- Reports — lightweight strength + total counters; Gate/hint/MemoryTriage
  counters must remain zero where specified.
- `phase_active_until` is bounded per phase episode by `phase_active_limit`;
  sustained `phase_change`/`heartbeat` cannot suppress stall forever. A real
  `output` progress starts a new episode.
- **P2 `RuntimeTask`** — `open | waiting | blocked | done | failed | cancelled`;
  `done` needs expandable `completion_evidence_refs`; `failed` needs
  `failure_evidence_refs`; failed/cancelled need `close_reason`;
  human can cancel but cannot directly mark done/failed; Gate/Supervisor cannot
  change status. A Task can link two
  concurrent in-memory Jobs via `runtime_task_id`; `task_revision` and per-Job
  `job_revision` are independent. Canonical order is
  `(due_at, runtime_priority_rank, submission_seq, runtime_task_id, runtime_job_id)`
  with null `due_at` last; priority only breaks a same-due tie and never preempts an earlier due.
- **P2 event dictionary** — process and fact are separate, all events carry a
  schema, `runtime_*` IDs, `actor_id`, `policy_rev`, `rev_scope`, `refs{}`;
  the dictionaries are disjoint and use `hitl_decision`; `job_exit` fact is
  ordered before `job_completed` (including `confirm_stopped("completed")`);
  `switch_changed`/`escalate_held` are dictionary entries only (no live Gate switch is implemented in P2).

## Case map

| Case | What it checks |
|---|---|
| `baseline`, `all_off` | minimal sanity only; not a full v2 acceptance |
| `job_yield_resume` | submit → checkpoint → yield; owner/context-aware WakePacket; unread notices |
| `watch_due_no_events` | TimerDue fires with no other events; explicit-clock replay |
| `stop_completed_race` | natural completion after stop_requested converges to completed + flag |
| `stall_stop_and_reconcile` | suspected-stall → supervisor → AllowedOnce → StopJob → unknown → reconcile |
| `silent_compile_no_false_alarm` | phase-signalled long compile must not auto-stop |
| `undeclared_blocked_even_with_hitl` | `TOOL_DECL_MISSING` even with AllowedOnce |
| `irreversible_no_auto_stop` | no auto-stop; ordinary stop rejected for irreversible |
| `hitl_closed_set_and_single_use` | four outcomes distinct; timeout→Cancelled; AllowedOnce single use |
| `approval_target_binding` | AllowedOnce for job1 cannot be redeemed on job2 |
| `principal_spoofing` | self-reported `issued_by` / gate cannot impersonate; unlisted human/supervisor prefixes and worker StopJob are denied (allowlist fixture) |
| `supervisor_log_read_audit` | read tokens budget + ledger audit; over-budget blocked |
| `post_hint_lifecycle` | full notice lifecycle, unseen vs ignored, evidence, cooldown, O5 closed |
| `hint_no_authority` | hints cannot mutate task/approval/revision; human must use HumanSteer |
| `quiet_checkpoint` | no supervisor/LLM/hint on a benign checkpoint; HumanSteer not swallowed |
| `gate_purity` | no content fields/LLM handle; no MemoryTriage; gate_llm_calls=0 |
| `stale_revision` | state/policy revision mismatch → STALE_STATE_REVISION, no decision |
| `window_overlap` | late StopJob fails state check; overlapping stop records time inside window |
| `projection_drop` | building/deleting Gantt projection leaves the replay signature unchanged |
| `explicit_clock_replay` | same explicit clock scenario yields byte-identical replay signature |
| `approval_replay_after_restart` | O3-A boot_epoch bump invalidates old AllowedOnce; O3-B UNMEASURABLE |
| `envelope_replay_and_expiry` | missing/TTL/state failures; idempotent replay = one side effect; terminal HumanSteer rejected |
| `dual_report_extended` | required strength/total counters present and readable |
| `task_status_evidence_and_permissions` | Task done/failed/cancelled, evidence/reason requirements, actor permissions, per-Task revision |
| `task_two_jobs_per_object_revision` | one Task links two concurrent Jobs; jobA progress bumps neither jobB nor task revision |
| `task_priority_tie_break` | same-time P0→P1→submission order, byte-identical replay, nulls last, no preemption across due times |
| `event_dictionary_and_exit_order` | switch_changed/escalate_held in process dictionary; job_exit fact before job_completed process |
| `p2_all_off_baseline_diff` | pre/post P2 all-off observable JSON is byte-equal |
| `mutants` | 21 real source mutants: every target case must fail with its own assertion |

## Explicit non-claims

- A green run is **not** production acceptance, not `runtime_fact`, and not
  permission to modify WAL/storage/core or `anaphase-helix`.
- O3-B persistent ledger, N/D/A amendment, and v2 §5 command-table revision are
  **not** implemented here; they remain a separate approval.
- No real process is killed and no real `cargo test` is launched. `StopJob` is
  simulated in the state machine/cardinality only.
- The HITL enum names mirror `anaphase-helix/src/hitl.rs`; the real serialized
  field wiring is still `TO_VERIFY_HITL_SCHEMA` and is out of this prototype.
- This prototype uses a `prototype-only` runtime view and does **not** provide
  cross-restart continuity; the "month-long context" requirement needs O3-B.
- The independent review's remaining O3-A limits are recorded in
  `docs/reviews/rightbrain-gate-redteam-response-2026-12-26.md`: real auth,
  real restart, real OS stop, real concurrency, and structural LLM counters are
  not proven by this prototype.

See `docs/PLAN-job-runtime-v4-prototype-2026-12-26.md` for the approved plan and
omission review, and `docs/reviews/rightbrain-gate-probe-2026-12-26.md` for the
actual run readings after implementation.
