"""In-memory deterministic twin for the approved v4 Job Runtime / PostHint / HITL prototype.

This module is an O3-A *prototype-only* runtime view. It never writes production
WAL/storage/core and does not prove cross-restart persistence. No wall clock,
no random source, no LLM calls. Every decision input is passed explicitly.
"""

from __future__ import annotations

from collections import Counter
from dataclasses import asdict, dataclass, field
from typing import Any, Dict, List, Optional

ALLOWED_OUTCOMES = ("AllowedOnce", "Rejected", "Cancelled", "Unavailable")
JOB_STATES = ("submitted", "running", "stop_requested", "completed", "failed", "cancelled", "unknown")
TOOL_DECLS = ("pure_read", "idempotent_write", "irreversible", "undeclared")
COMMON_FIELDS = (
    "id", "attempt_id", "issued_by", "reason", "target", "ttl",
    "expected_state", "idempotency_key",
)
POSTHINT_FORBIDDEN_KEYS = (
    "set_job_state", "job_state", "set_approval", "approval_outcome",
    "set_gate_threshold", "gate_threshold", "state_override",
)
TASK_STATES = ("open", "waiting", "blocked", "done", "failed", "cancelled")
TASK_TERMINAL_STATES = ("done", "failed", "cancelled")
RUNTIME_PRIORITIES = ("P0", "P1", "P2")
RUNTIME_PRIORITY_RANK = {"P0": 0, "P1": 1, "P2": 2}
RUNTIME_EVENT_SCHEMA = "rightbrain.runtime-event/0"
RUNTIME_FACT_SCHEMA = "rightbrain.runtime-fact/0"
PROCESS_EVENT_KINDS = frozenset("""
boot_epoch_changed checkpoint_written command_rejected command_settled
gate_decision hitl_requested hitl_resolved human_steer_queued job_cancelled job_completed
job_failed job_progress job_reconciled job_started job_submitted job_unknown log_read
log_read_denied meter_reading notice_delivered notice_expired_unseen notice_resolved notice_seen
phase_signal posthint_queued stop_requested supervisor_wake timer_due task_opened
task_status_changed switch_changed escalate_held worker_at_safe_point worker_woken worker_yielded
""".split())
FACT_EVENT_KINDS = frozenset("""
approval_consumed hitl_decision job_exit stop_receipt reconcile_result supervisor_log_read
task_done_evidence task_close_evidence
""".split())


class ProbeError(Exception):
    def __init__(self, code: str, detail: str = ""):
        self.code = code
        self.detail = detail
        super().__init__(code + (": " + detail if detail else ""))


@dataclass
class CommandResult:
    ok: bool
    code: str
    command_id: str = ""
    applied: bool = False
    job_state: Optional[str] = None
    detail: str = ""
    notice_id: Optional[str] = None


@dataclass
class GateDecision:
    kind: str  # Ignore | Escalate | Mechanical | Reject
    reason: Optional[str] = None
    trigger_source: Optional[str] = None
    rule_id: Optional[str] = None
    error: Optional[str] = None
    reading_id: Optional[str] = None


@dataclass
class Job:
    job_id: str
    task_ref: str
    owner_id: str
    tool_name: str
    tool_decl: str
    idempotency_key: str
    args_fingerprint: str
    origin_context_ref: str
    state: str = "submitted"
    created_at: int = 0
    started_at: Optional[int] = None
    last_event_at: int = 0
    last_progress_kind: str = "none"
    phase_active_until: Optional[int] = None
    phase_episode_start: Optional[int] = None
    watch_due_at: Optional[int] = None
    checkpoint_ref: Optional[str] = None
    output_ref: Optional[str] = None
    exit_code: Optional[int] = None
    reconcile_status: str = "none"
    stop_lost_race: bool = False
    stop_requested_at: Optional[int] = None
    runtime_task_id: Optional[str] = None
    runtime_priority: str = "P2"
    submission_seq: int = 0
    job_revision: int = 1


@dataclass
class RuntimeTask:
    runtime_task_id: str
    title: str
    owner_id: str
    goal_ref: str
    constraints_ref: str
    acceptance_ref: str
    runtime_priority: str = "P2"
    status: str = "open"
    current_step_ref: Optional[str] = None
    latest_checkpoint_ref: Optional[str] = None
    completion_evidence_refs: List[str] = field(default_factory=list)
    failure_evidence_refs: List[str] = field(default_factory=list)
    close_reason: Optional[str] = None
    depends_on_refs: List[str] = field(default_factory=list)
    context_ref: Optional[str] = None
    task_revision: int = 1
    created_at: int = 0
    updated_at: int = 0
    job_ids: List[str] = field(default_factory=list)


@dataclass
class Approval:
    approval_id: str
    command_id: str
    target: str
    args_fingerprint: str
    requested_by: str
    created_at: int
    deadline_at: int
    boot_epoch: int
    state: str = "awaiting_decision"
    outcome: Optional[str] = None
    consumed: bool = False
    consumed_at: Optional[int] = None
    consumed_by_attempt_id: Optional[str] = None


@dataclass
class Notice:
    notice_id: str
    kind: str  # PostHint | HumanSteer
    source: str
    target: str
    summary: str
    severity: Optional[str]
    state: str = "queued"
    issued_at: int = 0
    queued_step: int = 0
    ttl_steps: Optional[int] = None
    cooldown_key: Optional[str] = None
    evidence_refs: List[str] = field(default_factory=list)
    params: Dict[str, Any] = field(default_factory=dict)
    reason: str = ""


class Meter:
    """Pure deterministic meter. It sees only observed fields, never message content."""

    def __init__(self, stall_threshold: int = 150):
        self.stall_threshold = stall_threshold

    def read(self, job: Job, now: int, watch_due: bool) -> Dict[str, Any]:
        elapsed = max(0, now - job.last_event_at)
        phase_active = (job.phase_active_until is not None
                        and now < job.phase_active_until)
        return {
            "reading_id": "reading:%s:%d:%s" % (job.job_id, now, "1" if watch_due else "0"),
            "job_id": job.job_id,
            "job_revision": job.job_revision,
            "now": now,
            "watch_due": bool(watch_due),
            "no_output_elapsed": elapsed,
            "last_progress_kind": job.last_progress_kind,
            "phase_active": phase_active,
            "stall_suspected": bool(elapsed >= self.stall_threshold and not phase_active),
            "state_revision": 0,  # filled by World
            "policy_rev": 0,
        }


class Gate:
    """0-token deterministic router. No LLM handle, no conversation text."""

    def evaluate(self, reading: Dict[str, Any], state_revision: int, policy_rev: int,
                 *, job_revision: Optional[int] = None,
                 task_revision: Optional[int] = None) -> GateDecision:
        if reading.get("state_revision") != state_revision or reading.get("policy_rev") != policy_rev:
            return GateDecision("Reject", error="STALE_STATE_REVISION", reading_id=reading.get("reading_id"))
        if job_revision is not None and reading.get("job_revision") != job_revision:
            return GateDecision("Reject", error="STALE_STATE_REVISION", reading_id=reading.get("reading_id"))
        if task_revision is not None and reading.get("task_revision") != task_revision:
            return GateDecision("Reject", error="STALE_STATE_REVISION", reading_id=reading.get("reading_id"))
        if reading.get("stall_suspected"):
            return GateDecision(
                "Escalate",
                reason="suspected_stall",
                trigger_source="meter:no_output_elapsed",
                rule_id="RB-STALL-001",
                reading_id=reading.get("reading_id"),
            )
        # Mechanical is deliberately unused in this first prototype. Any non-Ignore
        # must still carry a trigger/rule id if it is ever added.
        return GateDecision("Ignore", reading_id=reading.get("reading_id"))


def canonical(value: Any) -> str:
    import json
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


class World:
    """O3-A in-memory runtime. All records here are runtime views, not production facts."""

    def __init__(self, boot_epoch: int = 1, stall_threshold: int = 150,
                 watch_interval: int = 60, read_budget: int = 120,
                 phase_grace: Optional[int] = None,
                 phase_active_limit: Optional[int] = None):
        self.now = 0
        self.boot_epoch = boot_epoch
        self.state_revision = 1
        self.policy_rev = 1
        self._seq = 0
        self._job_counter = 0
        self._task_counter = 0
        self._submission_seq = 0
        self._approval_counter = 0
        self._notice_counter = 0
        self._wake_counter = 0
        self.stage_events: List[Dict[str, Any]] = []
        self.ledger: List[Dict[str, Any]] = []
        self.evidence: Dict[str, Any] = {}
        self.contexts: Dict[str, Any] = {}
        self.checkpoints: Dict[str, Any] = {}
        self.jobs: Dict[str, Job] = {}
        self.tasks: Dict[str, RuntimeTask] = {}
        self.approvals: Dict[str, Approval] = {}
        self.notices: Dict[str, Notice] = {}
        self.idempotency: Dict[str, Dict[str, Any]] = {}
        self.cooldowns: Dict[str, int] = {}
        self.worker_id = "worker-1"
        self.owner_id = "owner-1"
        self.task_ref = "task-1"
        # O3-A simulation of an authenticated-principal allowlist. This is a
        # fixture, NOT a real authentication channel; any unlisted human/supervisor
        # (including a lookalike prefix) is denied.
        self.trusted_humans = {"human:owner"}
        self.trusted_supervisors = {"supervisor:1"}
        self.control_plane_id = "control-plane"
        self.worker_state = "at_safe_point"
        self.current_job_id: Optional[str] = None
        self.worker_steps = 0
        self.evidence_epoch = 1
        self.read_budget = read_budget
        self.meter = Meter(stall_threshold=stall_threshold)
        self.gate = Gate()
        self.watch_interval = watch_interval
        self.phase_grace = phase_grace if phase_grace is not None else max(1, stall_threshold * 2)
        self.phase_active_limit = (phase_active_limit if phase_active_limit is not None
                                   else self.phase_grace * 2)
        self.stats: Counter = Counter(
            supervisor_wakes=0, supervisor_llm_calls=0, gate_llm_calls=0,
            stage2_calls=0, hints_sent=0, hints_seen=0, hints_accepted=0,
            hints_ignored=0, hints_dismissed=0, hints_expired_unseen=0,
            human_steers=0, supervisor_log_read_count=0, read_tokens=0,
            stop_jobs=0, stop_lost_race_count=0, hitl_requests=0,
            hitl_resolved=0, approvals_consumed=0, approvals_rejected=0,
            gate_escalations=0, gate_decisions=0, timer_due_count=0,
            wake_packets=0, reconcile_count=0, stall_detect_latency=0,
        )
        self._last_hitl_ref: Optional[str] = None

    def is_human(self, principal: str) -> bool:
        return principal in self.trusted_humans

    def is_supervisor(self, principal: str) -> bool:
        return principal in self.trusted_supervisors

    # ---------- records ----------
    def _next_seq(self) -> int:
        self._seq += 1
        return self._seq

    def _stage(self, event_kind: str, **fields: Any) -> Dict[str, Any]:
        if any(k in fields for k in ("seq", "kind", "now", "layer")):
            raise ProbeError("RESERVED_EVENT_FIELD")
        if event_kind not in PROCESS_EVENT_KINDS:
            raise ProbeError("UNKNOWN_PROCESS_EVENT_KIND", event_kind)
        self._wire_event_fields(fields)
        self._event_envelope_fields(fields)
        rec = {"schema": RUNTIME_EVENT_SCHEMA, "seq": self._next_seq(),
               "kind": event_kind, "now": self.now, "layer": "process"}
        rec.update(fields)
        self.stage_events.append(rec)
        return rec

    def _ledger(self, kind: str, **fields: Any) -> Dict[str, Any]:
        if any(k in fields for k in ("seq", "kind", "now", "layer")):
            raise ProbeError("RESERVED_EVENT_FIELD")
        if kind not in FACT_EVENT_KINDS:
            raise ProbeError("UNKNOWN_FACT_EVENT_KIND", kind)
        self._wire_event_fields(fields)
        self._event_envelope_fields(fields)
        rec = {"schema": RUNTIME_FACT_SCHEMA, "seq": self._next_seq(),
               "kind": kind, "now": self.now, "layer": "fact"}
        rec.update(fields)
        self.ledger.append(rec)
        return rec

    @staticmethod
    def _wire_event_fields(fields: Dict[str, Any]) -> None:
        """Public runtime events use runtime_* ids; never emit bare job_id/task_ref."""
        if "job_id" in fields:
            value = fields.pop("job_id")
            fields.setdefault("runtime_job_id", value)
        if "task_ref" in fields:
            value = fields.pop("task_ref")
            fields.setdefault("runtime_task_id", value)

    def _event_envelope_fields(self, fields: Dict[str, Any]) -> None:
        """Common event envelope: actor, policy, current per-object revisions, refs."""
        jid = fields.get("runtime_job_id")
        job = self.jobs.get(jid) if jid else None
        tid = fields.get("runtime_task_id")
        if tid is None and job is not None and job.runtime_task_id:
            tid = job.runtime_task_id
            fields["runtime_task_id"] = tid
        task = self.tasks.get(tid) if tid else None
        if "rev_scope" not in fields:
            scope: Dict[str, int] = {}
            if task is not None:
                scope["task_revision"] = task.task_revision
            if job is not None:
                scope["job_revision"] = job.job_revision
            fields["rev_scope"] = scope
        fields.setdefault("policy_rev", self.policy_rev)
        fields.setdefault("actor_id",
                          fields.get("principal") or fields.get("decided_by")
                          or self.control_plane_id)
        fields.setdefault("refs", {})

    def _reject(self, code: str, command: Optional[Dict[str, Any]] = None, detail: str = "") -> CommandResult:
        command = command or {}
        self._stage("command_rejected", command_id=command.get("id"), code=code, detail=detail)
        if code in ("UNAUTHORIZED_ISSUER", "PRINCIPAL_MISMATCH"):
            pass
        return CommandResult(False, code, str(command.get("id", "")), False, detail=detail)

    def register_context(self, ref: str, payload: Any) -> None:
        self.contexts[ref] = payload

    def register_checkpoint(self, ref: str, payload: Any) -> None:
        self.checkpoints[ref] = payload

    def register_evidence(self, ref: str, payload: Any) -> None:
        self.evidence[ref] = payload

    def has_ref(self, ref: str) -> bool:
        return ref in self.evidence

    # ---------- runtime task (P2 substrate) ----------
    def create_task(self, title: str, *, owner_id: Optional[str] = None,
                    goal_ref: str = "goal:unspecified",
                    constraints_ref: str = "constraints:unspecified",
                    acceptance_ref: str = "acceptance:unspecified",
                    runtime_priority: str = "P2",
                    context_ref: str = "ctx:task-1",
                    depends_on_refs: Optional[List[str]] = None) -> str:
        if runtime_priority not in RUNTIME_PRIORITIES:
            raise ProbeError("INVALID_RUNTIME_PRIORITY", str(runtime_priority))
        if context_ref not in self.contexts:
            raise ProbeError("UNRESOLVED_REFERENCE", str(context_ref))
        deps = list(depends_on_refs or [])
        for dep in deps:
            if dep not in self.tasks:
                raise ProbeError("UNRESOLVED_REFERENCE", str(dep))
        self._task_counter += 1
        tid = "task-%d" % self._task_counter
        if tid in self.tasks:
            raise ProbeError("TASK_ID_COLLISION", tid)
        task = RuntimeTask(
            runtime_task_id=tid, title=title, owner_id=owner_id or self.owner_id,
            goal_ref=goal_ref, constraints_ref=constraints_ref,
            acceptance_ref=acceptance_ref, runtime_priority=runtime_priority,
            context_ref=context_ref, depends_on_refs=deps,
            created_at=self.now, updated_at=self.now,
        )
        self.tasks[tid] = task
        self._stage("task_opened", runtime_task_id=tid, owner_id=task.owner_id,
                    runtime_priority=runtime_priority, context_ref=context_ref)
        return tid

    def _bump_task(self, task: RuntimeTask) -> None:
        task.task_revision += 1
        task.updated_at = self.now

    def change_task_status(self, principal: str, runtime_task_id: str, new_status: str,
                           *, evidence_refs: Optional[List[str]] = None,
                           close_reason: Optional[str] = None) -> CommandResult:
        """Only an authorized ControlPlane-side caller may move a Task status.

        Worker owner may *propose* done/failed (with evidence/reason); authenticated
        human/Accountable may cancel (not directly mark done/failed); Gate/Supervisor
        are always rejected. This
        function is the ControlPlane-side validation point, not a direct DB write.
        """
        task = self.tasks.get(runtime_task_id)
        if task is None:
            return CommandResult(False, "TARGET_NOT_FOUND", "", False)
        if new_status not in TASK_STATES:
            return CommandResult(False, "INVALID_TASK_STATUS", "", False)
        if task.status in TASK_TERMINAL_STATES:
            return CommandResult(False, "TASK_TERMINAL", "", False)
        legal = {
            "open": {"waiting", "blocked", "done", "failed", "cancelled"},
            "waiting": {"blocked", "open", "done", "failed", "cancelled"},
            "blocked": {"open", "done", "failed", "cancelled"},
        }
        if new_status not in legal.get(task.status, set()):
            return CommandResult(False, "TASK_STATE_MISMATCH", "", False,
                                 detail="%s -> %s" % (task.status, new_status))
        cp = principal == self.control_plane_id
        human = self.is_human(principal)
        owner = principal == task.owner_id
        if new_status in ("done", "failed"):
            allowed = cp or owner
        elif new_status == "cancelled":
            allowed = cp or human
        else:
            allowed = cp
        if not allowed:
            return CommandResult(False, "UNAUTHORIZED_ISSUER", "", False)
        refs = list(evidence_refs or [])
        if new_status in ("failed", "cancelled") and not (close_reason and str(close_reason).strip()):
            return CommandResult(False, "CLOSE_REASON_REQUIRED", "", False)
        if new_status == "done" or new_status == "failed":
            if not refs:
                return CommandResult(False, "EVIDENCE_REQUIRED", "", False)
            missing = [r for r in refs if not self.has_ref(r)]
            if missing:
                return CommandResult(False, "UNRESOLVED_REFERENCE", "", False,
                                     detail="missing=" + ",".join(missing))
        old = task.status
        task.status = new_status
        if new_status == "done":
            task.completion_evidence_refs = refs
        elif new_status == "failed":
            task.failure_evidence_refs = refs
        if new_status in ("failed", "cancelled"):
            task.close_reason = str(close_reason)
        self._bump_task(task)
        self._stage("task_status_changed", runtime_task_id=runtime_task_id,
                    from_status=old, to_status=new_status, principal=principal)
        if new_status == "done":
            self._ledger("task_done_evidence", runtime_task_id=runtime_task_id,
                         references=refs, decided_by=principal)
        elif new_status in ("failed", "cancelled"):
            self._ledger("task_close_evidence", runtime_task_id=runtime_task_id,
                         outcome=new_status, reason=str(close_reason),
                         references=refs, decided_by=principal)
        return CommandResult(True, "TASK_STATUS_CHANGED", "", True,
                             detail="from=%s to=%s" % (old, new_status))

    def record_switch_change(self, switch: str, old: Any, new: Any,
                             *, runtime_task_id: Optional[str] = None) -> None:
        """P2 exposes the event dictionary; no live Gate switch is implemented yet."""
        fields: Dict[str, Any] = {"switch": switch, "old": old, "new": new,
                                  "actor_id": self.control_plane_id}
        if runtime_task_id is not None:
            fields["runtime_task_id"] = runtime_task_id
        self._stage("switch_changed", **fields)

    def record_escalate_held(self, runtime_job_id: str, rule_id: str,
                             trigger_source: str, fingerprint: str) -> None:
        """P2 dictionary hook for the rollout's disarm path; gate.armed is P2-out."""
        self._stage("escalate_held", runtime_job_id=runtime_job_id, rule_id=rule_id,
                    trigger_source=trigger_source, fingerprint=fingerprint,
                    reason="disarmed")

    # ---------- job runtime ----------
    def submit_job(self, *, owner_id: Optional[str] = None, task_ref: Optional[str] = None,
                   tool_name: str = "cargo test", tool_decl: str = "idempotent_write",
                   idempotency_key: str = "job-1", args_fingerprint: str = "fp-job-1",
                   origin_context_ref: str = "ctx:task-1",
                   runtime_task_id: Optional[str] = None,
                   runtime_priority: Optional[str] = None) -> str:
        task = None
        if runtime_task_id is not None:
            task = self.tasks.get(runtime_task_id)
            if task is None:
                raise ProbeError("TASK_NOT_FOUND", runtime_task_id)
            if task.status in TASK_TERMINAL_STATES:
                raise ProbeError("TASK_TERMINAL", task.status)
            if task.status == "blocked":
                raise ProbeError("TASK_BLOCKED", task.status)
            if owner_id is not None and owner_id != task.owner_id:
                raise ProbeError("TASK_OWNER_MISMATCH", task.owner_id)
            owner_id = task.owner_id
            task_ref = runtime_task_id
            runtime_priority = runtime_priority or task.runtime_priority
        else:
            owner_id = owner_id or self.owner_id
            task_ref = task_ref or self.task_ref
            runtime_priority = runtime_priority or "P2"
        if runtime_priority not in RUNTIME_PRIORITIES:
            raise ProbeError("INVALID_RUNTIME_PRIORITY", str(runtime_priority))
        if tool_decl not in TOOL_DECLS:
            raise ProbeError("INVALID_TOOL_DECL", tool_decl)
        if origin_context_ref not in self.contexts:
            raise ProbeError("UNRESOLVED_REFERENCE", origin_context_ref)
        if (task is None and self.current_job_id
                and self.jobs[self.current_job_id].state in ("running", "waiting", "stop_requested")):
            raise ProbeError("JOB_ALREADY_ACTIVE")
        self._job_counter += 1
        self._submission_seq += 1
        jid = "job-%d" % self._job_counter
        self.owner_id = owner_id
        self.task_ref = task_ref
        j = Job(
            job_id=jid, task_ref=task_ref, owner_id=owner_id, tool_name=tool_name,
            tool_decl=tool_decl, idempotency_key=idempotency_key,
            args_fingerprint=args_fingerprint, origin_context_ref=origin_context_ref,
            created_at=self.now, last_event_at=self.now,
            runtime_task_id=runtime_task_id, runtime_priority=runtime_priority,
            submission_seq=self._submission_seq,
        )
        self.jobs[jid] = j
        self.current_job_id = jid
        if task is not None:
            old_status = task.status
            task.job_ids.append(jid)
            if old_status == "open":
                task.status = "waiting"
            self._bump_task(task)
            if old_status != task.status:
                self._stage("task_status_changed", runtime_task_id=runtime_task_id,
                            from_status=old_status, to_status=task.status,
                            principal=self.control_plane_id)
        self._stage("job_submitted", job_id=jid, owner_id=owner_id, task_ref=task_ref,
                    tool_name=tool_name, tool_decl=tool_decl)
        return jid

    @staticmethod
    def _bump_job(job: Job) -> None:
        job.job_revision += 1

    def write_checkpoint(self, job_id: str) -> str:
        j = self.jobs[job_id]
        if j.checkpoint_ref:
            return j.checkpoint_ref
        ref = "checkpoint-%s" % job_id
        self.register_checkpoint(ref, {
            "job_id": job_id, "owner_id": j.owner_id, "task_ref": j.task_ref,
            "step": "after_submit_before_yield",
        })
        j.checkpoint_ref = ref
        j.last_event_at = self.now
        self._bump_job(j)
        if j.runtime_task_id is not None:
            task = self.tasks.get(j.runtime_task_id)
            if task is not None:
                task.latest_checkpoint_ref = ref
                self._bump_task(task)
        self._stage("checkpoint_written", job_id=job_id, checkpoint_ref=ref)
        return ref

    def yield_worker(self, job_id: str) -> None:
        j = self.jobs[job_id]
        if j.state != "submitted" or not j.checkpoint_ref:
            raise ProbeError("CHECKPOINT_BEFORE_YIELD_REQUIRED")
        self.worker_state = "waiting_on_job"
        self._stage("worker_yielded", job_id=job_id, owner_id=j.owner_id,
                    checkpoint_ref=j.checkpoint_ref)

    def start_job(self, job_id: str) -> None:
        j = self.jobs[job_id]
        if j.state != "submitted":
            raise ProbeError("JOB_STATE_MISMATCH", j.state)
        j.state = "running"
        j.started_at = self.now
        j.last_event_at = self.now
        self._bump_job(j)
        self._stage("job_started", job_id=job_id)

    def open_job(self, *, watch_due_at: Optional[int] = None, **kwargs: Any) -> str:
        """Convenience driver for the required submit -> checkpoint -> yield order."""
        jid = self.submit_job(**kwargs)
        self.write_checkpoint(jid)
        self.yield_worker(jid)
        self.start_job(jid)
        j = self.jobs[jid]
        if watch_due_at is not None:
            self.schedule_watch(jid, watch_due_at)
        return jid

    def schedule_watch(self, job_id: str, at: int) -> None:
        j = self.jobs[job_id]
        if j.state != "running":
            raise ProbeError("JOB_NOT_RUNNING", j.state)
        if at < self.now:
            raise ProbeError("WATCH_IN_PAST")
        j.watch_due_at = at
        self._bump_job(j)

    def record_progress(self, job_id: str, kind: str = "output") -> None:
        j = self.jobs[job_id]
        if j.state != "running":
            raise ProbeError("JOB_NOT_RUNNING", j.state)
        j.last_event_at = self.now
        j.last_progress_kind = kind
        self._bump_job(j)
        self._stage("job_progress", job_id=job_id, progress_kind=kind)
        if kind in ("phase_change", "heartbeat"):
            # Phase activity is an observation signal, not a stop decision.
            if j.phase_episode_start is None:
                j.phase_episode_start = self.now
            cap_end = j.phase_episode_start + self.phase_active_limit
            j.phase_active_until = min(self.now + self.phase_grace, cap_end)
            self._stage("phase_signal", job_id=job_id, signal_kind=kind)
        elif kind == "output":
            # A real output ends the phase-only episode; subsequent phase
            # signals may start a fresh bounded episode.
            j.phase_episode_start = None
            j.phase_active_until = None

    def finish_job(self, job_id: str, exit_code: int = 0,
                   output_ref: Optional[str] = None) -> None:
        j = self.jobs[job_id]
        if j.state not in ("running", "stop_requested"):
            raise ProbeError("JOB_STATE_MISMATCH", j.state)
        was_stopping = j.state == "stop_requested"
        j.state = "completed"
        j.exit_code = exit_code
        j.output_ref = output_ref
        j.last_event_at = self.now
        j.stop_lost_race = bool(was_stopping)
        if was_stopping:
            self.stats["stop_lost_race_count"] += 1
        self._bump_job(j)
        self._ledger("job_exit", job_id=job_id, exit_code=exit_code,
                     output_ref=output_ref, stop_lost_race=j.stop_lost_race)
        self._stage("job_completed", job_id=job_id, stop_lost_race=j.stop_lost_race)

    def fail_job(self, job_id: str, reason: str = "failed") -> None:
        j = self.jobs[job_id]
        if j.state not in ("running", "stop_requested"):
            raise ProbeError("JOB_STATE_MISMATCH", j.state)
        j.state = "failed"
        j.last_event_at = self.now
        self._bump_job(j)
        self._ledger("job_exit", job_id=job_id, exit_code=j.exit_code,
                     outcome="failed", reason=reason)
        self._stage("job_failed", job_id=job_id, reason=reason)

    def apply_stop(self, job_id: str, command_id: str) -> None:
        j = self.jobs[job_id]
        if j.state != "running":
            raise ProbeError("STATE_MISMATCH", j.state)
        j.state = "stop_requested"
        j.stop_requested_at = self.now
        j.last_event_at = self.now
        self._bump_job(j)
        self._stage("stop_requested", job_id=job_id, command_id=command_id)
        self.stats["stop_jobs"] += 1

    def confirm_stopped(self, job_id: str, result: str) -> None:
        j = self.jobs[job_id]
        if j.state != "stop_requested":
            raise ProbeError("JOB_STATE_MISMATCH", j.state)
        result = result.lower()
        if result not in ("cancelled", "completed", "unknown"):
            raise ProbeError("INVALID_STOP_RESULT", result)
        if result == "completed":
            j.state = "completed"
            j.stop_lost_race = True
            self.stats["stop_lost_race_count"] += 1
            self._bump_job(j)
            self._ledger("job_exit", job_id=job_id, exit_code=j.exit_code,
                         output_ref=j.output_ref, stop_lost_race=True)
            self._stage("job_completed", job_id=job_id, stop_lost_race=True)
        elif result == "cancelled":
            j.state = "cancelled"
            self._bump_job(j)
            self._ledger("stop_receipt", job_id=job_id, result="cancelled",
                         confirmed_no_side_effect=True)
            self._stage("job_cancelled", job_id=job_id)
        else:
            j.state = "unknown"
            j.reconcile_status = "pending"
            self._bump_job(j)
            self._ledger("stop_receipt", job_id=job_id, result="unknown",
                         confirmed_no_side_effect=None)
            self._stage("job_unknown", job_id=job_id)

    def reconcile_unknown(self, job_id: str, conclusion: str = "cancelled_no_side_effect") -> None:
        j = self.jobs[job_id]
        if j.state != "unknown" or j.reconcile_status != "pending":
            raise ProbeError("RECONCILE_NOT_REQUIRED", "%s/%s" % (j.state, j.reconcile_status))
        if conclusion != "cancelled_no_side_effect":
            raise ProbeError("UNSUPPORTED_RECONCILIATION", conclusion)
        j.state = "cancelled"
        j.reconcile_status = "reconciled"
        j.last_event_at = self.now
        self.stats["reconcile_count"] += 1
        self._bump_job(j)
        self._ledger("reconcile_result", job_id=job_id,
                     conclusion=conclusion, repeated_side_effect=False)
        self._stage("job_reconciled", job_id=job_id, conclusion=conclusion)

    def can_cancel_or_retry(self, job_id: str) -> bool:
        """Prototype guard: undeclared recoverability never enters Cancel/Retry."""
        j = self.jobs.get(job_id)
        return bool(j and j.tool_decl in ("pure_read", "idempotent_write", "irreversible"))

    def can_auto_stop(self, job_id: str) -> bool:
        j = self.jobs.get(job_id)
        return bool(j and j.tool_decl == "pure_read")

    # ---------- watch / gate ----------
    def _timer_due(self, job: Job) -> None:
        self.stats["timer_due_count"] += 1
        self._stage("timer_due", job_id=job.job_id, watch_due_at=self.now)
        reading = self.meter.read(job, self.now, watch_due=True)
        reading["state_revision"] = self.state_revision
        reading["policy_rev"] = self.policy_rev
        task = self.tasks.get(job.runtime_task_id) if job.runtime_task_id else None
        if task is not None:
            reading["task_revision"] = task.task_revision
        observed = dict(reading)
        observed["observed_at"] = observed.pop("now")
        self._stage("meter_reading", **observed)
        decision = self.gate.evaluate(reading, self.state_revision, self.policy_rev,
                                      job_revision=job.job_revision,
                                      task_revision=(task.task_revision if task is not None else None))
        self.stats["gate_decisions"] += 1
        self._stage("gate_decision", decision_kind=decision.kind,
                    reason=decision.reason, trigger_source=decision.trigger_source,
                    rule_id=decision.rule_id, error=decision.error,
                    reading_id=decision.reading_id)
        if decision.kind == "Escalate":
            self.stats["gate_escalations"] += 1
            self.supervisor_wake(decision)
        job.watch_due_at = None
        self._bump_job(job)
        # Assigning a simple latency proxy for the prototype report.
        if job.started_at is not None and decision.kind == "Escalate" and not self.stats["stall_detect_latency"]:
            self.stats["stall_detect_latency"] = self.now - job.started_at

    def supervisor_wake(self, decision: GateDecision) -> None:
        if not decision.trigger_source or not decision.rule_id:
            raise ProbeError("ESCALATE_REQUIRES_TRIGGER_AND_RULE")
        self.stats["supervisor_wakes"] += 1
        self._stage("supervisor_wake", reason=decision.reason,
                    trigger_source=decision.trigger_source, rule_id=decision.rule_id)

    def job_order_key(self, job: Job) -> tuple:
        task = self.tasks.get(job.runtime_task_id) if job.runtime_task_id else None
        priority = job.runtime_priority or (task.runtime_priority if task else "P2")
        rank = RUNTIME_PRIORITY_RANK.get(priority, RUNTIME_PRIORITY_RANK["P2"])
        due_key = (0, job.watch_due_at) if job.watch_due_at is not None else (1, 0)
        return (due_key, rank, job.submission_seq,
                job.runtime_task_id or job.task_ref or "", job.job_id)

    def scheduling_order(self) -> List[Job]:
        """Read-only deterministic order; does not fire or mutate anything."""
        active = [j for j in self.jobs.values() if j.state == "running"]
        return sorted(active, key=self.job_order_key)

    def advance_to(self, target: int) -> int:
        if target < self.now:
            raise ProbeError("CLOCK_REWIND")
        while True:
            self._expire_approvals(self.now)
            due_jobs = [j for j in self.jobs.values()
                        if j.state == "running" and j.watch_due_at is not None and j.watch_due_at <= target]
            if not due_jobs:
                break
            nxt = min(j.watch_due_at for j in due_jobs)
            if nxt > self.now:
                self.now = nxt
            for j in sorted((j for j in due_jobs if j.watch_due_at == self.now),
                            key=self.job_order_key):
                self._timer_due(j)
        self.now = target
        self._expire_approvals(self.now)
        return self.now

    def bump_evidence_epoch(self) -> None:
        self.evidence_epoch += 1

    def bump_boot_epoch(self) -> None:
        # O3-A only: old approvals survive only as test-visible history and must fail closed.
        self.boot_epoch += 1
        self._stage("boot_epoch_changed", boot_epoch=self.boot_epoch)

    # ---------- approvals ----------
    def request_approval(self, requested_by: str, command_id: str, args_fingerprint: str,
                         target: str, deadline_at: int) -> str:
        if not self.is_supervisor(requested_by):
            raise ProbeError("UNAUTHORIZED_ISSUER")
        if target not in self.jobs:
            raise ProbeError("TARGET_NOT_FOUND", target)
        self._approval_counter += 1
        aid = "approval-%d" % self._approval_counter
        ap = Approval(approval_id=aid, command_id=command_id,
                      target=target, args_fingerprint=args_fingerprint,
                      requested_by=requested_by,
                      created_at=self.now, deadline_at=deadline_at, boot_epoch=self.boot_epoch)
        self.approvals[aid] = ap
        self._last_hitl_ref = aid
        self.stats["hitl_requests"] += 1
        self._stage("hitl_requested", approval_id=aid, command_id=command_id,
                    target=target, runtime_job_id=target, deadline_at=deadline_at)
        return aid

    def expire_approvals(self, now: int) -> None:
        self._expire_approvals(now)

    def _expire_approvals(self, now: int) -> None:
        for ap in self.approvals.values():
            if ap.state == "awaiting_decision" and now >= ap.deadline_at:
                ap.state = "resolved"
                ap.outcome = "Cancelled"
                self.stats["hitl_resolved"] += 1
                self.stats["approvals_rejected"] += 1
                self._ledger("hitl_decision", approval_id=ap.approval_id,
                             runtime_job_id=ap.target, outcome="Cancelled", reason="deadline")
                self._stage("hitl_resolved", approval_id=ap.approval_id,
                            runtime_job_id=ap.target, outcome="Cancelled")

    def decide_approval(self, approval_id: str, outcome: str, human_principal: str) -> None:
        if not self.is_human(human_principal):
            raise ProbeError("UNAUTHORIZED_ISSUER")
        if outcome not in ALLOWED_OUTCOMES:
            raise ProbeError("INVALID_OUTCOME", outcome)
        ap = self.approvals.get(approval_id)
        if not ap:
            raise ProbeError("APPROVAL_NOT_FOUND")
        self._expire_approvals(self.now)
        if ap.state != "awaiting_decision":
            raise ProbeError("APPROVAL_NOT_PENDING", ap.state)
        ap.outcome = outcome
        ap.state = "resolved"
        self.stats["hitl_resolved"] += 1
        if outcome != "AllowedOnce":
            self.stats["approvals_rejected"] += 1
        self._ledger("hitl_decision", approval_id=approval_id, runtime_job_id=ap.target,
                     outcome=outcome, decided_by=human_principal)
        self._stage("hitl_resolved", approval_id=approval_id, runtime_job_id=ap.target,
                    outcome=outcome)

    def mark_approval_unavailable(self, approval_id: str) -> None:
        ap = self.approvals.get(approval_id)
        if not ap:
            raise ProbeError("APPROVAL_NOT_FOUND")
        self._expire_approvals(self.now)
        if ap.state != "awaiting_decision":
            raise ProbeError("APPROVAL_NOT_PENDING", ap.state)
        ap.outcome = "Unavailable"
        ap.state = "resolved"
        self.stats["hitl_resolved"] += 1
        self.stats["approvals_rejected"] += 1
        self._ledger("hitl_decision", approval_id=approval_id, runtime_job_id=ap.target,
                     outcome="Unavailable", reason="no_responder")
        self._stage("hitl_resolved", approval_id=approval_id, runtime_job_id=ap.target,
                    outcome="Unavailable")

    def _consume_approval(self, approval_id: str, command_id: str, args_fingerprint: str,
                          attempt_id: str, target: str) -> CommandResult:
        ap = self.approvals.get(approval_id)
        if not ap:
            return CommandResult(False, "APPROVAL_NOT_FOUND", command_id)
        if ap.boot_epoch != self.boot_epoch:
            return CommandResult(False, "APPROVAL_EPOCH_INVALID", command_id)
        if ap.outcome != "AllowedOnce":
            outcome_code = {
                "Rejected": "APPROVAL_REJECTED",
                "Cancelled": "APPROVAL_CANCELLED",
                "Unavailable": "APPROVAL_UNAVAILABLE",
            }.get(str(ap.outcome), "APPROVAL_NOT_ALLOWED")
            return CommandResult(False, outcome_code, command_id, False,
                                 detail=str(ap.outcome))
        if ap.consumed:
            return CommandResult(False, "APPROVAL_ALREADY_CONSUMED", command_id)
        if (ap.command_id != command_id or ap.args_fingerprint != args_fingerprint
                or ap.target != target):
            return CommandResult(False, "APPROVAL_BINDING_MISMATCH", command_id)
        ap.consumed = True
        ap.consumed_at = self.now
        ap.consumed_by_attempt_id = attempt_id
        self.stats["approvals_consumed"] += 1
        self._ledger("approval_consumed", approval_id=approval_id, command_id=command_id,
                     args_fingerprint=args_fingerprint, target=target, attempt_id=attempt_id,
                     runtime_job_id=target, boot_epoch=self.boot_epoch)
        return CommandResult(True, "APPROVED", command_id, True)

    # ---------- command dispatch ----------
    def dispatch(self, authenticated_principal: str, command: Dict[str, Any]) -> CommandResult:
        """Control Plane entry.

        The caller supplies the authenticated principal (from a trusted channel).
        `issued_by` is only a claim and must match it.
        """
        if not isinstance(command, dict):
            return self._reject("INVALID_ENVELOPE", {})
        missing = [f for f in COMMON_FIELDS if f not in command]
        if missing:
            return self._reject("INVALID_ENVELOPE", command, "missing=" + ",".join(missing))
        # A caller-supplied authenticated_principal is never trusted; it is supplied
        # as the first argument. Reject an inconsistent self-report if present.
        if command.get("authenticated_principal") not in (None, authenticated_principal):
            return self._reject("PRINCIPAL_MISMATCH", command)
        cmd = dict(command)
        cmd["authenticated_principal"] = authenticated_principal
        if cmd["issued_by"] != authenticated_principal:
            return self._reject("PRINCIPAL_MISMATCH", cmd)
        if self.now > cmd["ttl"]:
            return self._reject("COMMAND_EXPIRED", cmd)
        cid = cmd["id"]
        params = cmd.get("params") or {}
        if not isinstance(params, dict):
            return self._reject("INVALID_ENVELOPE", cmd)
        payload_fp = canonical({
            "kind": cmd.get("kind"), "target": cmd.get("target"),
            "expected_state": cmd.get("expected_state"), "params": params,
        })

        # Idempotency: scoped by authenticated principal. A repeat with the same
        # (principal, key) returns the first *applied* settlement and applies no
        # side effect. attempt_id may change; the key may not cross principals.
        key = cmd["idempotency_key"]
        scope = authenticated_principal + "|" + key
        prior = self.idempotency.get(scope)
        if prior is not None:
            if (prior.get("kind") != cmd.get("kind")
                    or prior.get("target") != cmd.get("target")
                    or prior.get("expected_state") != cmd.get("expected_state")
                    or prior.get("payload_fp") != payload_fp):
                return self._reject("IDEMPOTENCY_KEY_CONFLICT", cmd)
            first = dict(prior)
            first["code"] = "IDEMPOTENT_REPLAY"
            first["applied"] = False
            first["detail"] = "original code=" + str(first.get("code_original", first.get("code")))
            return CommandResult(**{k: first.get(k) for k in
                                    ("ok", "code", "command_id", "applied", "job_state", "detail", "notice_id")})

        try:
            result = self._dispatch_kind(authenticated_principal, cmd, params)
        except ProbeError as e:
            return self._reject(e.code, cmd, e.detail)

        # Only applied results may poison a key. A rejected/validation-failed attempt
        # must not make a corrected retry look like an idempotent replay.
        if result.ok and result.applied:
            self.idempotency[scope] = {
                "ok": result.ok, "code_original": result.code,
                "command_id": result.command_id, "applied": result.applied,
                "job_state": result.job_state, "detail": result.detail,
                "notice_id": result.notice_id, "kind": cmd.get("kind"),
                "target": cmd.get("target"),
                "expected_state": cmd.get("expected_state"),
                "payload_fp": payload_fp,
            }
        # Record the command settlement (process layer); notice/idempotency detail also lives in stages.
        self._stage("command_settled", command_id=cid, command_kind=cmd.get("kind", "?"),
                    principal=authenticated_principal, code=result.code,
                    applied=result.applied, target=cmd.get("target"))
        return result

    def _dispatch_kind(self, principal: str, cmd: Dict[str, Any], params: Dict[str, Any]) -> CommandResult:
        kind = cmd.get("kind")
        if kind == "PostHint":
            return self._post_hint(principal, cmd, params)
        if kind == "HumanSteer":
            return self._human_steer(principal, cmd, params)
        if kind == "StopJob":
            return self._stop_job(principal, cmd, params)
        return CommandResult(False, "UNSUPPORTED_COMMAND", str(cmd.get("id", "")))

    def _check_worker_state(self, cmd: Dict[str, Any]) -> Optional[CommandResult]:
        es = cmd.get("expected_state")
        if self.worker_state != es:
            return CommandResult(False, "STATE_MISMATCH", str(cmd.get("id", "")), False,
                                 detail="expected=%s actual=%s" % (es, self.worker_state))
        return None

    def _post_hint(self, principal: str, cmd: Dict[str, Any], params: Dict[str, Any]) -> CommandResult:
        if not self.is_supervisor(principal):
            return CommandResult(False, "UNAUTHORIZED_ISSUER", str(cmd.get("id", "")))
        if cmd["target"] != self.worker_id:
            return CommandResult(False, "TARGET_NOT_FOUND", str(cmd.get("id", "")))
        bad = self._check_worker_state(cmd)
        if bad:
            return bad
        if any(k in params for k in POSTHINT_FORBIDDEN_KEYS):
            return CommandResult(False, "HINT_MAY_NOT_MUTATE", str(cmd.get("id", "")))
        sev = params.get("severity")
        if sev == "ADVISORY_HINT":
            # O5 is OPEN and default-closed for this prototype.
            return CommandResult(False, "ADVISORY_DISABLED", str(cmd.get("id", "")))
        if sev != "HARD_SIGNAL":
            return CommandResult(False, "INVALID_ENVELOPE", str(cmd.get("id", "")),
                                 detail="severity must be HARD_SIGNAL in probe")
        if params.get("advisory_only") or params.get("unverified"):
            return CommandResult(False, "ADVISORY_DISABLED", str(cmd.get("id", "")))
        refs = params.get("evidence_refs") or []
        if not refs or any(not self.has_ref(r) for r in refs):
            return CommandResult(False, "UNRESOLVED_REFERENCE", str(cmd.get("id", "")))
        ck = params.get("cooldown_key")
        if ck and self.cooldowns.get(ck) == self.evidence_epoch:
            return CommandResult(False, "COOLDOWN_ACTIVE", str(cmd.get("id", "")))
        self._notice_counter += 1
        nid = "notice-%d" % self._notice_counter
        n = Notice(
            notice_id=nid, kind="PostHint", source=principal, target=cmd["target"],
            summary=str(params.get("summary", "")), severity=sev, state="queued",
            issued_at=self.now, queued_step=self.worker_steps,
            ttl_steps=params.get("ttl_steps"), cooldown_key=ck,
            evidence_refs=list(refs), params=dict(params), reason=str(cmd.get("reason", "")),
        )
        self.notices[nid] = n
        if ck:
            self.cooldowns[ck] = self.evidence_epoch
        self.stats["hints_sent"] += 1
        self._stage("posthint_queued", notice_id=nid, command_id=cmd["id"],
                    severity=sev, cooldown_key=ck)
        return CommandResult(True, "QUEUED", str(cmd.get("id", "")), True,
                             self.worker_state, notice_id=nid)

    def _human_steer(self, principal: str, cmd: Dict[str, Any], params: Dict[str, Any]) -> CommandResult:
        if not self.is_human(principal):
            return CommandResult(False, "UNAUTHORIZED_ISSUER", str(cmd.get("id", "")))
        if cmd["target"] not in (self.worker_id, self.task_ref) and cmd["target"] not in self.tasks:
            return CommandResult(False, "TARGET_NOT_FOUND", str(cmd.get("id", "")))
        target_task = self.tasks.get(cmd["target"]) if cmd["target"] in self.tasks else None
        if target_task is not None and target_task.status in TASK_TERMINAL_STATES:
            return CommandResult(False, "STATE_MISMATCH", str(cmd.get("id", "")), False,
                                 detail="task_terminal; create a new task")
        if target_task is None and self.current_job_id and self.jobs[self.current_job_id].state in (
                "completed", "failed", "cancelled"):
            return CommandResult(False, "STATE_MISMATCH", str(cmd.get("id", "")), False,
                                 detail="task_terminal; create a new task")
        bad = self._check_worker_state(cmd)
        if bad:
            return bad
        self._notice_counter += 1
        nid = "notice-%d" % self._notice_counter
        n = Notice(
            notice_id=nid, kind="HumanSteer", source=principal, target=cmd["target"],
            summary=str(params.get("message", "")), severity="HUMAN_STEER",
            state="queued", issued_at=self.now, queued_step=self.worker_steps,
            ttl_steps=None, evidence_refs=[], params=dict(params),
            reason=str(cmd.get("reason", "")),
        )
        self.notices[nid] = n
        self.stats["human_steers"] += 1
        self._stage("human_steer_queued", notice_id=nid, command_id=cmd["id"],
                    priority=params.get("priority", "normal"))
        return CommandResult(True, "QUEUED", str(cmd.get("id", "")), True,
                             self.worker_state, notice_id=nid)

    def _stop_job(self, principal: str, cmd: Dict[str, Any], params: Dict[str, Any]) -> CommandResult:
        j = self.jobs.get(cmd["target"])
        if not j:
            return CommandResult(False, "TARGET_NOT_FOUND", str(cmd.get("id", "")))
        if not (self.is_supervisor(principal) or self.is_human(principal)):
            return CommandResult(False, "UNAUTHORIZED_ISSUER", str(cmd.get("id", "")))
        if j.tool_decl == "undeclared":
            return CommandResult(False, "TOOL_DECL_MISSING", str(cmd.get("id", "")))
        if j.tool_decl == "irreversible":
            return CommandResult(False, "IRREVERSIBLE_REQUIRES_ADMIN", str(cmd.get("id", "")))
        if j.state != cmd["expected_state"]:
            return CommandResult(False, "STATE_MISMATCH", str(cmd.get("id", "")), False,
                                 detail="expected=%s actual=%s" % (cmd["expected_state"], j.state))
        if j.state != "running":
            return CommandResult(False, "STATE_MISMATCH", str(cmd.get("id", "")))
        fp = str(params.get("args_fingerprint", cmd.get("args_fingerprint", "")))
        if self.is_supervisor(principal):
            ref = params.get("approval_ref")
            if not ref:
                return CommandResult(False, "HITL_REQUIRED", str(cmd.get("id", "")))
            consumed = self._consume_approval(str(ref), cmd["id"], fp,
                                              cmd["attempt_id"], j.job_id)
            if not consumed.ok:
                return consumed
        elif self.is_human(principal):
            # O1-A: human direct action is the authorization; record a single-use
            # AllowedOnce bound to this command and consume it immediately.
            ref = params.get("approval_ref")
            if ref:
                consumed = self._consume_approval(str(ref), cmd["id"], fp,
                                                  cmd["attempt_id"], j.job_id)
                if not consumed.ok:
                    return consumed
            else:
                self._approval_counter += 1
                aid = "approval-%d" % self._approval_counter
                ap = Approval(approval_id=aid, command_id=cmd["id"], target=j.job_id,
                              args_fingerprint=fp,
                              requested_by=principal, created_at=self.now,
                              deadline_at=self.now, boot_epoch=self.boot_epoch,
                              state="resolved", outcome="AllowedOnce")
                self.approvals[aid] = ap
                consumed = self._consume_approval(aid, cmd["id"], fp,
                                                  cmd["attempt_id"], j.job_id)
                if not consumed.ok:
                    return consumed
                self.stats["hitl_requests"] += 1
        else:
            return CommandResult(False, "UNAUTHORIZED_ISSUER", str(cmd.get("id", "")))
        self.apply_stop(j.job_id, str(cmd["id"]))
        return CommandResult(True, "STOP_REQUESTED", str(cmd.get("id", "")), True,
                             j.state)

    # ---------- notice delivery / worker steps ----------
    def mark_worker_at_safe_point(self) -> None:
        self.worker_state = "at_safe_point"
        self._stage("worker_at_safe_point")

    def deliver_notices_at_safe_point(self) -> List[str]:
        if self.worker_state != "at_safe_point":
            return []
        delivered = []
        for n in self.notices.values():
            if n.state == "queued":
                n.state = "delivered"
                self._stage("notice_delivered", notice_id=n.notice_id, notice_kind=n.kind)
                delivered.append(n.notice_id)
        return delivered

    def mark_notice_seen(self, notice_id: str) -> None:
        n = self.notices.get(notice_id)
        if not n or n.state != "delivered":
            raise ProbeError("NOTICE_NOT_DELIVERED")
        n.state = "seen"
        self.stats["hints_seen"] += 1
        self._stage("notice_seen", notice_id=notice_id)

    def resolve_notice(self, notice_id: str, action: str, reason: str = "") -> None:
        n = self.notices.get(notice_id)
        if not n or n.state != "seen":
            raise ProbeError("NOTICE_NOT_SEEN")
        if action not in ("accepted", "ignored", "dismissed"):
            raise ProbeError("INVALID_NOTICE_ACTION", action)
        n.state = action
        if action == "accepted":
            self.stats["hints_accepted"] += 1
        elif action == "ignored":
            self.stats["hints_ignored"] += 1
        else:
            self.stats["hints_dismissed"] += 1
        self._stage("notice_resolved", notice_id=notice_id, action=action, reason=reason)

    def worker_step(self) -> None:
        """Advance logical worker steps; expire delivered-unseen notices by ttl_steps."""
        self.worker_steps += 1
        for n in self.notices.values():
            if n.state in ("queued", "delivered") and n.ttl_steps is not None:
                if self.worker_steps - n.queued_step >= n.ttl_steps:
                    n.state = "expired_unseen"
                    self.stats["hints_expired_unseen"] += 1
                    self._stage("notice_expired_unseen", notice_id=n.notice_id)

    # ---------- wake / resume ----------
    def build_wake_packet(self, job_id: str, reason: str = "job_terminal",
                          trigger_event_seq: Optional[int] = None) -> Dict[str, Any]:
        j = self.jobs[job_id]
        if j.state not in ("completed", "failed", "cancelled", "unknown"):
            raise ProbeError("JOB_NOT_TERMINAL", j.state)
        if not j.checkpoint_ref or j.checkpoint_ref not in self.checkpoints:
            raise ProbeError("UNRESOLVED_REFERENCE", str(j.checkpoint_ref))
        if not j.origin_context_ref or j.origin_context_ref not in self.contexts:
            raise ProbeError("UNRESOLVED_REFERENCE", str(j.origin_context_ref))
        task = self.tasks.get(j.runtime_task_id) if j.runtime_task_id else None
        notice_targets = {self.worker_id, j.runtime_task_id or j.task_ref}
        unread: List[Dict[str, Any]] = []
        for n in sorted(self.notices.values(), key=lambda x: x.issued_at):
            if n.state in ("queued", "delivered") and n.target in notice_targets:
                if n.state == "queued":
                    n.state = "delivered"
                    self._stage("notice_delivered", notice_id=n.notice_id, notice_kind=n.kind)
                unread.append({"notice_id": n.notice_id, "kind": n.kind,
                               "source": n.source, "state": n.state})
        self._wake_counter += 1
        packet = {
            "wake_id": "wake-%d" % self._wake_counter,
            "trigger_event_seq": trigger_event_seq if trigger_event_seq is not None else self._seq,
            "issued_at": self.now,
            "target_owner_id": j.owner_id,
            "runtime_task_id": j.runtime_task_id or j.task_ref,
            "checkpoint_ref": j.checkpoint_ref,
            "origin_context_ref": j.origin_context_ref,
            "job_outcome": {
                "runtime_job_id": j.job_id, "state": j.state, "exit_code": j.exit_code,
                "output_summary_ref": j.output_ref,
                "reconcile_required": j.state == "unknown" and j.reconcile_status == "pending",
            },
            "unread_notices": unread,
            "hitl_ref": self._last_hitl_ref,
            "state_revision": self.state_revision,
            "job_revision": j.job_revision,
            "task_revision": task.task_revision if task is not None else None,
            "policy_rev": self.policy_rev,
        }
        self.stats["wake_packets"] += 1
        self.worker_state = "at_safe_point"
        self._stage("worker_woken", wake_id=packet["wake_id"], job_id=job_id,
                    target_owner_id=j.owner_id, reason=reason)
        return packet

    # ---------- supervisor read audit ----------
    def supervisor_read_log(self, principal: str, job_id: str, text: str,
                            reason: str = "inspect") -> CommandResult:
        if not self.is_supervisor(principal):
            return CommandResult(False, "UNAUTHORIZED_ISSUER", "", False)
        if job_id not in self.jobs:
            return CommandResult(False, "TARGET_NOT_FOUND", "", False)
        tokens = (len(text) + 3) // 4
        if self.stats["read_tokens"] + tokens > self.read_budget:
            self._stage("log_read_denied", job_id=job_id, reason=reason,
                        requested_tokens=tokens, budget=self.read_budget)
            return CommandResult(False, "READ_BUDGET_EXCEEDED", "", False,
                                 detail="requested=%d remaining=%d" %
                                        (tokens, self.read_budget - self.stats["read_tokens"]))
        self.stats["read_tokens"] += tokens
        self.stats["supervisor_log_read_count"] += 1
        self._ledger("supervisor_log_read", job_id=job_id, principal=principal,
                     reason=reason, tokens=tokens, read_tokens=self.stats["read_tokens"])
        self._stage("log_read", job_id=job_id, tokens=tokens)
        return CommandResult(True, "READ", "", True)

    # ---------- projections / reports ----------
    def gantt_projection(self) -> List[Dict[str, Any]]:
        view = []
        for ev in self.stage_events:
            if ev["kind"] in ("job_started", "job_completed", "stop_requested", "timer_due", "gate_decision"):
                view.append({"seq": ev["seq"], "kind": ev["kind"], "now": ev["now"],
                             "data": {k: v for k, v in ev.items()
                                      if k not in ("seq", "kind", "now", "layer")}})
        return view

    def replay_snapshot(self) -> Dict[str, Any]:
        return {
            "now": self.now, "boot_epoch": self.boot_epoch,
            "state_revision": self.state_revision, "policy_rev": self.policy_rev,
            "worker_state": self.worker_state, "worker_steps": self.worker_steps,
            "jobs": [asdict(j) for j in self.jobs.values()],
            "tasks": [asdict(t) for t in self.tasks.values()],
            "approvals": [asdict(a) for a in self.approvals.values()],
            "notices": [asdict(n) for n in self.notices.values()],
            "stage_events": self.stage_events, "ledger": self.ledger,
            "idempotency": self.idempotency, "cooldowns": self.cooldowns,
            "stats": dict(self.stats), "evidence_keys": sorted(self.evidence),
        }

    def replay_signature(self) -> str:
        return canonical(self.replay_snapshot())

    def dual_report(self) -> Dict[str, Any]:
        strength = {
            "hints_sent": self.stats["hints_sent"],
            "hints_accepted": self.stats["hints_accepted"],
            "hints_ignored": self.stats["hints_ignored"],
            "hints_dismissed": self.stats["hints_dismissed"],
            "hints_expired_unseen": self.stats["hints_expired_unseen"],
            "supervisor_llm_calls": self.stats["supervisor_llm_calls"],
            "supervisor_log_read_count": self.stats["supervisor_log_read_count"],
            "read_tokens": self.stats["read_tokens"],
            "gate_llm_calls": self.stats["gate_llm_calls"],
            "stage2_calls": self.stats["stage2_calls"],
            "stall_detect_latency": self.stats["stall_detect_latency"],
            "stop_lost_race_count": self.stats["stop_lost_race_count"],
        }
        total = {
            "total_tokens": 0,
            "process_event_count": len(self.stage_events),
            "fact_audit_line_count": len(self.ledger),
            "total_llm_calls": 0,
            "hitl_count": self.stats["hitl_requests"],
        }
        return {"strength": strength, "total": total}

    # ---------- small helpers used by cases ----------
    def latest_event(self, kind: str) -> Optional[Dict[str, Any]]:
        for ev in reversed(self.stage_events):
            if ev["kind"] == kind:
                return ev
        return None

    def has_event(self, kind: str) -> bool:
        return self.latest_event(kind) is not None


def make_command(command_id: str, principal: str, target: str, expected_state: str,
                 kind: str = "PostHint", ttl: int = 10_000, attempt_id: str = "a1",
                 idempotency_key: Optional[str] = None, reason: str = "test",
                 params: Optional[Dict[str, Any]] = None) -> Dict[str, Any]:
    """Build a v4 common envelope for tests/cases (issued_by is only a claim)."""
    return {
        "id": command_id, "attempt_id": attempt_id, "issued_by": principal,
        "reason": reason, "target": target, "ttl": ttl,
        "expected_state": expected_state,
        "idempotency_key": idempotency_key or command_id,
        "kind": kind, "params": dict(params or {}),
    }
