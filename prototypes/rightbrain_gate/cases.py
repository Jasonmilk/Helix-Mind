"""Acceptance cases for the O3-A Job Runtime / PostHint / HITL prototype.

All cases are in-memory and deterministic. They are the v4 acceptance cases,
not production evidence. `probe.py --case NAME` exits 0 only when the case passes.
"""

from __future__ import annotations

from typing import Any, Callable, Dict

import runtime
from runtime import CommandResult, World, make_command

OWNER = "owner-1"
SUP = "supervisor:1"
HUMAN = "human:owner"


def _assert(cond: bool, message: str) -> None:
    if not cond:
        raise AssertionError(message)


def _fresh(**kwargs: Any) -> World:
    w = World(**kwargs)
    w.register_context("ctx:task-1", {"goal": "repair the failing test", "constraints": ["keep api"]})
    w.register_evidence("ev:log-1", {"excerpt": "test output excerpt"})
    w.register_evidence("ev:out-1", {"artifact": "output"})
    return w


def _events(w: World, kind: str) -> list:
    return [e for e in w.stage_events if e["kind"] == kind]


def _last(w: World, kind: str):
    evs = _events(w, kind)
    return evs[-1] if evs else None


def _event_index(w: World, kind: str) -> int:
    for i, e in enumerate(w.stage_events):
        if e["kind"] == kind:
            return i
    return -1


def _posthint(w: World, cid: str, expected: str, *, refs=None, extra=None,
              cooldown: str = None, ttl_steps: int = 5, severity: str = "HARD_SIGNAL",
              principal: str = SUP, idempotency_key: str = None) -> CommandResult:
    params = {
        "category": "Liveness",
        "severity": severity,
        "summary": "read this signal",
        "evidence_refs": list(refs if refs is not None else ["ev:log-1"]),
        "observed_metrics": {"no_output_elapsed": 120},
        "suggested_action": "inspect the job",
        "quick_check": "read the log",
        "ttl_steps": ttl_steps,
        "cooldown_key": cooldown,
        "advisory_only": severity != "HARD_SIGNAL",
        "unverified": severity != "HARD_SIGNAL",
    }
    if extra:
        params.update(extra)
    cmd = make_command(cid, principal, w.worker_id, expected, kind="PostHint",
                       idempotency_key=idempotency_key or cid, params=params)
    return w.dispatch(principal, cmd)


def _human_steer(w: World, cid: str, expected: str, *, message: str = "please look",
                 idempotency_key: str = None, priority: str = "normal") -> CommandResult:
    cmd = make_command(cid, HUMAN, w.worker_id, expected, kind="HumanSteer",
                       idempotency_key=idempotency_key or cid,
                       params={"message": message, "priority": priority})
    return w.dispatch(HUMAN, cmd)


def _stop_with_approval(w: World, jid: str, cid: str, fp: str, *,
                        expected: str = "running", deadline_delta: int = 100,
                        attempt: str = "a1") -> tuple:
    aid = w.request_approval(SUP, cid, fp, jid, w.now + deadline_delta)
    w.decide_approval(aid, "AllowedOnce", HUMAN)
    cmd = make_command(cid, SUP, jid, expected, kind="StopJob",
                       idempotency_key="idem-" + cid, attempt_id=attempt,
                       params={"approval_ref": aid, "args_fingerprint": fp,
                               "stop_mode": "graceful",
                               "tool_decl_ref": w.jobs[jid].tool_decl})
    return w.dispatch(SUP, cmd), aid


def _consumed_approval_error(w: World, aid: str, cid: str, fp: str,
                             target: str) -> runtime.CommandResult:
    return w._consume_approval(aid, cid, fp, "reuse-attempt", target)


def _signature_for_watch() -> str:
    w = _fresh(stall_threshold=9999)
    jid = w.open_job(watch_due_at=60)
    w.advance_to(59)
    w.advance_to(60)
    _assert(w.stats["timer_due_count"] == 1, "timer_due must fire exactly once")
    return w.replay_signature()


def _silent_compile_world(with_phase: bool) -> tuple:
    """watch_at=300 is > stall_threshold=100, so silence alone would escalate."""
    w = _fresh(stall_threshold=100, phase_grace=200)
    jid = w.open_job(watch_due_at=300, tool_decl="pure_read")
    if with_phase:
        w.advance_to(200)
        w.record_progress(jid, "phase_change")  # phase_active_until = 400
    w.advance_to(300)
    return w, jid


def _signature_for_silent_compile() -> str:
    w, _jid = _silent_compile_world(with_phase=True)
    _assert(w.stats["gate_escalations"] == 0, "phase activity must not escalate")
    return w.replay_signature()


def _phase_cap_world(phase_active_limit: int) -> tuple:
    """threshold 50, grace 100, signals t=0..200 every 50 -> last event 200.

    With cap 200 the episode ends at t=200, and watch at 250 sees elapsed=50>=50.
    With an effectively unbounded cap the phase stays active through 250.
    """
    w = _fresh(stall_threshold=50, phase_grace=100,
               phase_active_limit=phase_active_limit)
    jid = w.open_job(watch_due_at=250, tool_decl="pure_read")
    for t in (0, 50, 100, 150, 200):
        if t:
            w.advance_to(t)
        w.record_progress(jid, "phase_change")
    w.advance_to(250)
    return w, jid


def _quiet_invariant(w: World) -> None:
    _assert(w.stats["supervisor_wakes"] == 0, "quiet path called supervisor")
    _assert(w.stats["supervisor_llm_calls"] == 0, "quiet path used supervisor LLM")
    _assert(w.stats["hints_sent"] == 0, "quiet path sent hints")
    _assert(w.stats["gate_llm_calls"] == 0, "quiet path had Gate LLM calls")


# ---------------------------------------------------------------------------
# baseline / all-off
# ---------------------------------------------------------------------------

def case_baseline() -> Dict[str, Any]:
    w = _fresh(stall_threshold=9999)
    jid = w.open_job(watch_due_at=200)
    w.advance_to(20)
    w.record_progress(jid, "output")
    w.advance_to(220)
    w.finish_job(jid, 0, "ev:out-1")
    packet = w.build_wake_packet(jid)
    _assert(packet["job_outcome"]["state"] == "completed", "job did not complete")
    _assert(w.stats["gate_escalations"] == 0, "baseline unexpectedly escalated")
    _assert(w.stats["supervisor_wakes"] == 0, "baseline woke supervisor")
    return {"job": jid, "state": w.jobs[jid].state, "packet": packet["wake_id"]}


def case_all_off() -> Dict[str, Any]:
    w = _fresh(stall_threshold=9999)
    jid = w.open_job()  # no watch, no optional observer path
    w.advance_to(5)
    w.finish_job(jid, 0, "ev:out-1")
    packet = w.build_wake_packet(jid)
    _assert(not _events(w, "gate_decision"), "all-off path had Gate decisions")
    _assert(not _events(w, "supervisor_wake"), "all-off path woke supervisor")
    _assert(not _events(w, "posthint_queued") and not _events(w, "human_steer_queued"),
            "all-off path had optional notices")
    _assert(packet["job_outcome"]["state"] == "completed", "all-off baseline did not complete")
    return {"job": jid, "state": w.jobs[jid].state, "optional_paths": "off"}


# ---------------------------------------------------------------------------
# v4 cases
# ---------------------------------------------------------------------------

def case_job_yield_resume() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job()
    idx = [_event_index(w, k) for k in ("job_submitted", "checkpoint_written", "worker_yielded", "job_started")]
    _assert(all(i >= 0 for i in idx), "missing submit/checkpoint/yield/start event")
    _assert(idx == sorted(idx), "submit -> checkpoint -> yield -> start order broken")
    _assert(w.worker_state == "waiting_on_job", "worker was not waiting on job")
    _assert(w.jobs[jid].state == "running", "job did not start")

    h = _posthint(w, "hint-yield", "waiting_on_job", cooldown="yield-cool")
    _assert(h.ok and h.applied, "PostHint was not queued: %s" % h.code)
    hs = _human_steer(w, "steer-yield", "waiting_on_job", message="after tests, inspect flaky failure")
    _assert(hs.ok and hs.applied, "HumanSteer was not queued: %s" % hs.code)

    w.record_progress(jid, "output")
    w.advance_to(5)
    w.finish_job(jid, 0, "ev:out-1")
    packet = w.build_wake_packet(jid)
    _assert(packet["target_owner_id"] == OWNER, "wake packet changed owner")
    _assert(packet["checkpoint_ref"] in w.checkpoints, "checkpoint ref not expandable")
    _assert(packet["origin_context_ref"] in w.contexts, "origin context ref not expandable")
    ids = {n["notice_id"] for n in packet["unread_notices"]}
    _assert(ids == {h.notice_id, hs.notice_id}, "unread notices missing from WakePacket")
    _assert(w.worker_state == "at_safe_point", "worker did not resume at safe point")
    return {"owner": packet["target_owner_id"], "unread": len(ids),
            "checkpoint": packet["checkpoint_ref"]}


def case_watch_due_no_events() -> Dict[str, Any]:
    w = _fresh(stall_threshold=9999)
    jid = w.open_job(watch_due_at=60)
    w.advance_to(59)
    _assert(w.stats["timer_due_count"] == 0, "TimerDue fired before due")
    _assert(not _events(w, "meter_reading"), "meter ran before due")
    w.advance_to(60)
    _assert(w.stats["timer_due_count"] == 1, "TimerDue did not fire at due with no other events")
    _assert(_event_index(w, "timer_due") < _event_index(w, "meter_reading") <
            _event_index(w, "gate_decision"), "due->meter->gate order broken")
    _assert(_last(w, "gate_decision")["decision_kind"] == "Ignore", "benign watch did not Ignore")
    _assert(w.stats["supervisor_wakes"] == 0, "benign watch woke supervisor")
    _assert(w.now == 60, "clock did not advance to watch due")
    sig_a = _signature_for_watch()
    sig_b = _signature_for_watch()
    _assert(sig_a == sig_b, "watch_due replay signature differs")
    return {"due": w.now, "timer_due": w.stats["timer_due_count"],
            "decision": _last(w, "gate_decision")["decision_kind"]}


def case_stop_completed_race() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job()
    r, aid = _stop_with_approval(w, jid, "stop-race", "fp-race")
    _assert(r.ok and r.applied, "StopJob not applied in race case: %s" % r.code)
    _assert(w.jobs[jid].state == "stop_requested", "job not stop_requested")
    w.advance_to(5)
    w.finish_job(jid, 0, "ev:out-1")
    j = w.jobs[jid]
    _assert(j.state == "completed", "race must converge to completed")
    _assert(j.stop_lost_race is True, "stop_lost_race flag not set")
    _assert(not _events(w, "job_cancelled"), "completed job was also marked cancelled")
    _assert(w.stats["stop_lost_race_count"] == 1, "race count not 1")
    threw = False
    try:
        w.confirm_stopped(jid, "cancelled")
    except runtime.ProbeError:
        threw = True
    _assert(threw, "late cancel after completion was accepted")
    return {"final": j.state, "stop_lost_race": j.stop_lost_race}


def case_stall_stop_and_reconcile() -> Dict[str, Any]:
    w = _fresh(stall_threshold=100)
    jid = w.open_job(watch_due_at=100, tool_decl="idempotent_write")
    w.advance_to(100)
    esc = [e for e in _events(w, "gate_decision") if e.get("decision_kind") == "Escalate"]
    _assert(len(esc) == 1, "stall did not escalate exactly once")
    _assert(esc[0]["rule_id"] == "RB-STALL-001" and esc[0]["trigger_source"],
            "escalation lacks rule/trigger")
    _assert(w.stats["stop_jobs"] == 0, "stall auto-stopped without authorization")
    _assert(w.jobs[jid].state == "running", "job changed before StopJob")

    r, aid = _stop_with_approval(w, jid, "stop-stall", "fp-stall")
    _assert(r.ok and r.applied, "authorized StopJob failed: %s" % r.code)
    _assert(w.jobs[jid].state == "stop_requested", "StopJob did not stop_request")
    w.advance_to(105)
    w.confirm_stopped(jid, "unknown")
    _assert(w.jobs[jid].state == "unknown", "uncertain stop must be unknown")
    packet = w.build_wake_packet(jid)
    _assert(packet["job_outcome"]["reconcile_required"] is True, "unknown needs reconcile first")
    w.reconcile_unknown(jid)
    _assert(w.jobs[jid].state == "cancelled", "reconcile did not settle to cancelled")
    _assert(w.jobs[jid].reconcile_status == "reconciled", "reconcile status not reconciled")
    _assert(w.stats["reconcile_count"] == 1, "reconcile count not 1")
    _assert(len(_events(w, "job_started")) == 1, "unknown job was blindly started again")
    thr = 0
    try:
        w.reconcile_unknown(jid)
    except runtime.ProbeError:
        thr = 1
    _assert(thr == 1, "second reconcile unexpectedly succeeded")
    return {"escalate": esc[0]["rule_id"], "stop": "unknown->reconciled",
            "starts": len(_events(w, "job_started"))}


def case_silent_compile_no_false_alarm() -> Dict[str, Any]:
    w, jid = _silent_compile_world(with_phase=True)
    _assert(w.stats["gate_escalations"] == 0, "phase signals still escalated")
    _assert(w.stats["stop_jobs"] == 0, "false auto-stop occurred")
    _assert(w.jobs[jid].state == "running", "job was wrongly stopped")
    reading = _last(w, "meter_reading")
    _assert(reading and reading.get("phase_active") is True, "phase_active not observed")
    # Negative control: identical watch, no phase signal -> must escalate at 300
    # because elapsed 300 > threshold 100. This makes the case non-tautological.
    wn, jn = _silent_compile_world(with_phase=False)
    _assert(wn.stats["gate_escalations"] == 1, "no-phase control did not escalate")
    _assert(wn.jobs[jn].state == "running", "no-phase control auto-stopped (O1-A)")
    # Cumulative cap: continuous phase heartbeat cannot suppress stall forever.
    wc, jc = _phase_cap_world(phase_active_limit=200)
    _assert(wc.stats["gate_escalations"] == 1, "phase cap did not end suppression")
    _assert(wc.jobs[jc].state == "running", "capped phase case auto-stopped (O1-A)")
    wu, ju = _phase_cap_world(phase_active_limit=1000)
    _assert(wu.stats["gate_escalations"] == 0, "uncapped control unexpectedly escalated")
    sig_a = _signature_for_silent_compile()
    sig_b = _signature_for_silent_compile()
    _assert(sig_a == sig_b, "silent compile replay signature differs")
    return {"phase_case_escalations": w.stats["gate_escalations"],
            "no_phase_control_escalations": wn.stats["gate_escalations"],
            "capped_escalations": wc.stats["gate_escalations"],
            "uncapped_escalations": wu.stats["gate_escalations"],
            "phase_active": reading.get("phase_active"),
            "stops": w.stats["stop_jobs"]}


def case_undeclared_blocked_even_with_hitl() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job(tool_decl="undeclared")
    r, aid = _stop_with_approval(w, jid, "stop-undeclared", "fp-undeclared")
    _assert(r.code == "TOOL_DECL_MISSING", "undeclared stop was not rejected: %s" % r.code)
    _assert(not r.applied, "undeclared stop applied")
    _assert(w.jobs[jid].state == "running", "undeclared job state changed")
    _assert(w.stats["stop_jobs"] == 0, "undeclared stop counted as applied")
    _assert(not w.can_cancel_or_retry(jid), "undeclared entered cancel/retry guard")
    _assert(not w.can_auto_stop(jid), "undeclared auto stop allowed")
    return {"code": r.code, "job_state": w.jobs[jid].state,
            "can_cancel_retry": w.can_cancel_or_retry(jid),
            "can_auto_stop": w.can_auto_stop(jid)}


def case_irreversible_no_auto_stop() -> Dict[str, Any]:
    w = _fresh(stall_threshold=100)
    jid = w.open_job(watch_due_at=100, tool_decl="irreversible")
    w.advance_to(100)
    _assert(w.stats["gate_escalations"] == 1, "irreversible stall did not escalate")
    _assert(w.stats["stop_jobs"] == 0, "irreversible job auto-stopped")
    _assert(w.jobs[jid].state == "running", "irreversible job state changed")
    r, aid = _stop_with_approval(w, jid, "stop-irreversible", "fp-irrev")
    _assert(r.code == "IRREVERSIBLE_REQUIRES_ADMIN", "ordinary StopJob allowed for irreversible")
    _assert(not r.applied, "irreversible ordinary stop applied")
    return {"auto_stop": w.stats["stop_jobs"], "ordinary_stop_code": r.code}


def case_hitl_closed_set_and_single_use() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job()
    codes = {}
    for outcome in ("Rejected", "Cancelled", "Unavailable"):
        cid = "stop-%s" % outcome.lower()
        fp = "fp-%s" % outcome.lower()
        aid = w.request_approval(SUP, cid, fp, jid, w.now + 10)
        if outcome == "Unavailable":
            w.mark_approval_unavailable(aid)
        else:
            w.decide_approval(aid, outcome, HUMAN)
        cmd = make_command(cid, SUP, jid, "running", kind="StopJob",
                           idempotency_key="idem-" + cid,
                           params={"approval_ref": aid, "args_fingerprint": fp,
                                   "stop_mode": "graceful"})
        r = w.dispatch(SUP, cmd)
        codes[outcome] = r.code
        _assert(not r.applied and w.jobs[jid].state == "running",
                "%s was treated as approval" % outcome)
    _assert(len(set(codes.values())) == 3, "three outcomes folded to one code: %r" % codes)
    _assert(codes["Rejected"] == "APPROVAL_REJECTED", codes["Rejected"])
    _assert(codes["Cancelled"] == "APPROVAL_CANCELLED", codes["Cancelled"])
    _assert(codes["Unavailable"] == "APPROVAL_UNAVAILABLE", codes["Unavailable"])

    # timeout -> resolved(Cancelled), never a hang.
    aid_to = w.request_approval(SUP, "stop-timeout", "fp-timeout", jid, w.now + 5)
    w.advance_to(w.now + 5)
    ap_to = w.approvals[aid_to]
    _assert(ap_to.state == "resolved" and ap_to.outcome == "Cancelled",
            "timeout approval did not resolve to Cancelled")
    rto = w.dispatch(SUP, make_command("stop-timeout", SUP, jid, "running",
                                       kind="StopJob", idempotency_key="idem-timeout",
                                       params={"approval_ref": aid_to,
                                               "args_fingerprint": "fp-timeout",
                                               "stop_mode": "graceful"}))
    _assert(rto.code == "APPROVAL_CANCELLED", "timed-out approval not rejected with code")

    # AllowedOnce works exactly once; reuse is red.
    r, aid = _stop_with_approval(w, jid, "stop-allowed", "fp-allowed")
    _assert(r.ok and r.applied, "AllowedOnce did not allow: %s" % r.code)
    _assert(w.approvals[aid].consumed, "AllowedOnce not consumed")
    reuse = _consumed_approval_error(w, aid, "stop-allowed", "fp-allowed", jid)
    _assert(reuse.code == "APPROVAL_ALREADY_CONSUMED", "reuse not rejected: %s" % reuse.code)
    _assert(w.stats["stop_jobs"] == 1, "stop applied more than once")
    return {"outcomes": codes, "timeout": ap_to.outcome,
            "allowed_once": {"code": r.code, "applied": r.applied,
                             "consumed": w.approvals[aid].consumed},
            "reuse": reuse.code}


def case_principal_spoofing() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job()
    cases = []

    # Worker claims to be human.
    cmd = make_command("spoof-worker", SUP, w.worker_id, "waiting_on_job",
                       kind="HumanSteer", params={"message": "hi"})
    cmd["issued_by"] = HUMAN
    r = w.dispatch("worker-1", cmd)
    cases.append(r.code)
    _assert(r.code == "PRINCIPAL_MISMATCH", "worker spoof not rejected: %s" % r.code)

    # Gate cannot issue a command.
    cmd = make_command("spoof-gate", "gate", w.worker_id, "waiting_on_job",
                       kind="PostHint", params={"severity": "HARD_SIGNAL",
                                               "evidence_refs": ["ev:log-1"],
                                               "summary": "x"})
    r = w.dispatch("gate", cmd)
    cases.append(r.code)
    _assert(r.code == "UNAUTHORIZED_ISSUER", "gate command not rejected: %s" % r.code)

    # Supervisor claims to be human.
    cmd = make_command("spoof-sup", SUP, w.worker_id, "waiting_on_job",
                       kind="HumanSteer", params={"message": "hi"})
    cmd["issued_by"] = HUMAN
    r = w.dispatch(SUP, cmd)
    cases.append(r.code)
    _assert(r.code == "PRINCIPAL_MISMATCH", "supervisor spoof not rejected: %s" % r.code)

    # A caller-supplied authenticated_principal cannot override the channel.
    cmd = make_command("spoof-auth", SUP, w.worker_id, "waiting_on_job",
                       kind="HumanSteer", params={"message": "hi"})
    cmd["authenticated_principal"] = HUMAN
    r = w.dispatch(SUP, cmd)
    cases.append(r.code)
    _assert(r.code == "PRINCIPAL_MISMATCH", "self-reported auth principal accepted")

    # A look-alike prefix is NOT an authenticated human/supervisor.
    cmd = make_command("spoof-unlisted-human", "human:not-the-owner", w.worker_id,
                       "waiting_on_job", kind="HumanSteer", params={"message": "hi"})
    r = w.dispatch("human:not-the-owner", cmd)
    cases.append(r.code)
    _assert(r.code == "UNAUTHORIZED_ISSUER", "unlisted human prefix accepted: %s" % r.code)
    cmd = make_command("spoof-unlisted-sup", "supervisor:999", w.worker_id,
                       "waiting_on_job", kind="PostHint",
                       params={"severity": "HARD_SIGNAL", "evidence_refs": ["ev:log-1"]})
    r = w.dispatch("supervisor:999", cmd)
    cases.append(r.code)
    _assert(r.code == "UNAUTHORIZED_ISSUER", "unlisted supervisor accepted: %s" % r.code)

    # A worker may not issue StopJob directly either.
    cmd = make_command("spoof-worker-stop", "worker-1", jid, "running", kind="StopJob",
                       params={"args_fingerprint": "fp-job-1", "stop_mode": "graceful"})
    r = w.dispatch("worker-1", cmd)
    cases.append(r.code)
    _assert(r.code == "UNAUTHORIZED_ISSUER", "worker direct StopJob accepted: %s" % r.code)

    _assert(not w.notices, "spoof created a notice")
    _assert(w.jobs[jid].state == "running", "spoof changed job state")
    return {"rejected": cases}


def case_approval_target_binding() -> Dict[str, Any]:
    w = _fresh()
    jid1 = w.open_job(idempotency_key="job-1")
    cid = "stop-target"
    fp = "fp-target"
    aid = w.request_approval(SUP, cid, fp, jid1, w.now + 10)
    w.decide_approval(aid, "AllowedOnce", HUMAN)
    w.finish_job(jid1, 0, "ev:out-1")
    jid2 = w.open_job(idempotency_key="job-2", args_fingerprint="fp-job-2")
    cmd = make_command(cid, SUP, jid2, "running", kind="StopJob",
                       idempotency_key="stop-target-for-job2",
                       params={"approval_ref": aid, "args_fingerprint": fp,
                               "stop_mode": "graceful"})
    r = w.dispatch(SUP, cmd)
    _assert(r.code == "APPROVAL_BINDING_MISMATCH",
            "approval crossed job targets: %s" % r.code)
    _assert(not r.applied and w.jobs[jid2].state == "running",
            "cross-target approval applied")
    _assert(not w.approvals[aid].consumed, "cross-target attempt consumed approval")
    return {"code": r.code, "job2_state": w.jobs[jid2].state,
            "approval_consumed": w.approvals[aid].consumed}


def case_supervisor_log_read_audit() -> Dict[str, Any]:
    w = _fresh(read_budget=20)
    jid = w.open_job()
    r1 = w.supervisor_read_log(SUP, jid, "A" * 40, "inspect first slice")   # 10 tokens
    r2 = w.supervisor_read_log(SUP, jid, "B" * 40, "inspect second slice")  # 10 tokens
    r3 = w.supervisor_read_log(SUP, jid, "C", "one token too far")          # 1 token
    _assert(r1.ok and r2.ok, "authorized read failed")
    _assert(r3.code == "READ_BUDGET_EXCEEDED", "over-budget read not blocked: %s" % r3.code)
    _assert(not r3.applied, "over-budget read applied")
    _assert(w.stats["supervisor_log_read_count"] == 2, "read count wrong")
    _assert(w.stats["read_tokens"] == 20, "read token total wrong")
    facts = [e for e in w.ledger if e["kind"] == "supervisor_log_read"]
    _assert(len(facts) == 2, "missing ledger read audit")
    _assert(all(e.get("principal") == SUP and e.get("reason") for e in facts),
            "read audit lacks principal/reason")
    r4 = w.supervisor_read_log("human:owner", jid, "x", "unauthorized")
    _assert(r4.code == "UNAUTHORIZED_ISSUER", "non-supervisor read allowed")
    return {"read_tokens": w.stats["read_tokens"], "facts": len(facts),
            "denied": r3.code}


def case_post_hint_lifecycle() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job()
    # 1. queued -> delivered -> expired_unseen (must not be ignored).
    h1 = _posthint(w, "hint-ttl", "waiting_on_job", ttl_steps=2)
    _assert(h1.ok and h1.applied, "hint-ttl not queued")
    _assert(w.notices[h1.notice_id].state == "queued", "not queued")
    w.mark_worker_at_safe_point()
    _assert(w.deliver_notices_at_safe_point() == [h1.notice_id], "hint not delivered")
    _assert(w.notices[h1.notice_id].state == "delivered", "not delivered")
    w.worker_step()
    _assert(w.notices[h1.notice_id].state == "delivered", "expired before ttl")
    w.worker_step()
    _assert(w.notices[h1.notice_id].state == "expired_unseen", "ttl did not expire unseen")
    _assert(w.stats["hints_expired_unseen"] == 1 and w.stats["hints_ignored"] == 0,
            "unseen folded into ignored")

    # 2. seen -> dismissed.
    h2 = _posthint(w, "hint-dismiss", "at_safe_point", cooldown="cool-dismiss")
    _assert(h2.ok and h2.applied, "dismiss hint not queued")
    w.deliver_notices_at_safe_point()
    _assert(w.notices[h2.notice_id].state == "delivered", "h2 not delivered")
    w.mark_notice_seen(h2.notice_id)
    w.resolve_notice(h2.notice_id, "dismissed", "not relevant")
    _assert(w.notices[h2.notice_id].state == "dismissed", "h2 not dismissed")

    # 3. seen -> accepted.
    h3 = _posthint(w, "hint-accept", "at_safe_point")
    _assert(h3.ok and h3.applied, "accept hint not queued")
    w.deliver_notices_at_safe_point()
    w.mark_notice_seen(h3.notice_id)
    w.resolve_notice(h3.notice_id, "accepted")
    _assert(w.notices[h3.notice_id].state == "accepted", "h3 not accepted")

    # 4. missing evidence is rejected with a named code.
    bad = _posthint(w, "hint-no-ref", "at_safe_point", refs=["ev:missing"])
    _assert(bad.code == "UNRESOLVED_REFERENCE" and not bad.applied,
            "missing evidence not rejected: %s" % bad.code)

    # 5. cooldown: same key + no new evidence -> COOLDOWN_ACTIVE; bump evidence -> allowed.
    h5 = _posthint(w, "hint-cool-1", "at_safe_point", cooldown="cool-key")
    _assert(h5.ok and h5.applied, "first cooldown hint not accepted")
    h6 = _posthint(w, "hint-cool-2", "at_safe_point", cooldown="cool-key")
    _assert(h6.code == "COOLDOWN_ACTIVE" and not h6.applied, "cooldown did not block")
    w.bump_evidence_epoch()
    h7 = _posthint(w, "hint-cool-3", "at_safe_point", cooldown="cool-key")
    _assert(h7.ok and h7.applied, "new evidence did not release cooldown")

    # 6. O5 remains closed in this prototype.
    adv = _posthint(w, "hint-advisory", "at_safe_point", severity="ADVISORY_HINT")
    _assert(adv.code == "ADVISORY_DISABLED", "advisory hint allowed while O5 closed")

    _assert(w.stats["hints_dismissed"] == 1 and w.stats["hints_accepted"] == 1,
            "hint outcomes not counted")
    return {"expired_unseen": w.stats["hints_expired_unseen"],
            "dismissed": w.stats["hints_dismissed"], "accepted": w.stats["hints_accepted"],
            "cooldown": "blocked->released", "missing_ref": bad.code}


def case_hint_no_authority() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job()
    before_job = w.jobs[jid].state
    before_approvals = len(w.approvals)
    r = _posthint(w, "hint-mutate", "waiting_on_job",
                  extra={"set_job_state": "completed", "approval_outcome": "AllowedOnce",
                         "gate_threshold": 0})
    _assert(r.code == "HINT_MAY_NOT_MUTATE", "hint mutation not rejected: %s" % r.code)
    _assert(w.jobs[jid].state == before_job, "hint mutated job state")
    _assert(len(w.approvals) == before_approvals, "hint mutated approvals")
    _assert(w.policy_rev == 1 and w.state_revision == 1, "hint mutated revisions")
    _assert(not w.notices, "rejected hint was queued")
    r2 = _posthint(w, "hint-from-human", "waiting_on_job", principal=HUMAN)
    _assert(r2.code == "UNAUTHORIZED_ISSUER", "human used PostHint instead of HumanSteer")
    return {"mutation": r.code, "job_state": before_job, "human_posthint": r2.code}


def case_quiet_checkpoint() -> Dict[str, Any]:
    w = _fresh(stall_threshold=1000)
    jid = w.open_job(watch_due_at=200)
    w.advance_to(20)
    w.record_progress(jid, "output")
    hs = _human_steer(w, "quiet-steer", "waiting_on_job", message="take a look after this")
    _assert(hs.ok, "human steer swallowed in quiet path: %s" % hs.code)
    w.advance_to(100)
    w.record_progress(jid, "output")
    w.advance_to(200)
    w.advance_to(250)
    w.finish_job(jid, 0, "ev:out-1")
    packet = w.build_wake_packet(jid)
    _quiet_invariant(w)
    _assert(w.stats["human_steers"] == 1, "human steer missing")
    _assert(any(n["notice_id"] == hs.notice_id for n in packet["unread_notices"]),
            "human steer missing from WakePacket")
    _assert(w.stats["gate_llm_calls"] == 0 and w.stats["supervisor_llm_calls"] == 0,
            "LLM used on quiet path")
    return {"supervisor_wakes": w.stats["supervisor_wakes"],
            "supervisor_llm": w.stats["supervisor_llm_calls"],
            "human_steer_in_wake": any(n["notice_id"] == hs.notice_id
                                       for n in packet["unread_notices"])}


def case_gate_purity() -> Dict[str, Any]:
    w = _fresh(stall_threshold=100)
    jid = w.open_job(watch_due_at=100)
    w.advance_to(100)
    readings = _events(w, "meter_reading")
    _assert(readings, "no meter reading produced")
    forbidden = {"text", "content", "message", "conversation", "prompt"}
    for r in readings:
        _assert(not (forbidden & set(r)), "meter/gate saw content fields")
    _assert(not hasattr(w.gate, "llm"), "Gate has an LLM handle")
    _assert(w.stats["gate_llm_calls"] == 0, "Gate LLM calls nonzero")
    _assert(not any("memory" in e["kind"].lower() for e in w.stage_events),
            "MemoryTriage leaked into Gate")
    _assert(_last(w, "gate_decision")["decision_kind"] == "Escalate",
            "stall did not escalate for purity test")
    return {"gate_llm_calls": w.stats["gate_llm_calls"], "readings": len(readings),
            "memory_triage_events": sum(1 for e in w.stage_events if "memory" in e["kind"].lower())}


def case_stale_revision() -> Dict[str, Any]:
    w = _fresh(stall_threshold=100)
    jid = w.open_job(watch_due_at=100)
    reading = w.meter.read(w.jobs[jid], w.now + 100, True)
    reading["state_revision"] = w.state_revision
    reading["policy_rev"] = w.policy_rev
    w.state_revision += 1
    d = w.gate.evaluate(reading, w.state_revision, w.policy_rev)
    _assert(d.kind == "Reject" and d.error == "STALE_STATE_REVISION",
            "stale state did not reject: %s" % d.kind)
    # policy mismatch too
    reading2 = w.meter.read(w.jobs[jid], w.now + 100, True)
    reading2["state_revision"] = w.state_revision
    reading2["policy_rev"] = w.policy_rev
    w.policy_rev += 1
    d2 = w.gate.evaluate(reading2, w.state_revision, w.policy_rev)
    _assert(d2.kind == "Reject" and d2.error == "STALE_STATE_REVISION",
            "stale policy did not reject")
    _assert(w.jobs[jid].state == "running", "stale evaluation mutated job")
    _assert(w.stats["gate_decisions"] == 0, "stale evaluation counted as a decision")
    return {"state_error": d.error, "policy_error": d2.error}


def case_window_overlap() -> Dict[str, Any]:
    # non-overlap: command after completion must not be successful.
    w = _fresh()
    jid = w.open_job()
    w.advance_to(1)
    w.finish_job(jid, 0, "ev:out-1")
    r, aid = _stop_with_approval(w, jid, "stop-late", "fp-late")
    _assert(r.code == "STATE_MISMATCH" and not r.applied,
            "late stop counted as overlapping success: %s" % r.code)
    _assert(w.stats["stop_jobs"] == 0, "late stop applied")

    # overlap: command while running; event timestamps within [start, finish]
    w2 = _fresh()
    j2 = w2.open_job()
    w2.advance_to(2)
    r2, aid2 = _stop_with_approval(w2, j2, "stop-on-time", "fp-ontime")
    _assert(r2.ok and r2.applied, "running-window stop not applied: %s" % r2.code)
    j = w2.jobs[j2]
    _assert(j.stop_requested_at is not None and j.started_at <= j.stop_requested_at <= w2.now,
            "stop_requested_at outside run window")
    w2.advance_to(3)
    w2.confirm_stopped(j2, "cancelled")
    _assert(w2.jobs[j2].state == "cancelled", "confirmed stop not cancelled")
    return {"late_code": r.code, "overlap_applied": r2.applied,
            "stop_at": j.stop_requested_at}


def case_projection_drop() -> Dict[str, Any]:
    w = _fresh(stall_threshold=100)
    jid = w.open_job(watch_due_at=100)
    w.advance_to(100)
    r, aid = _stop_with_approval(w, jid, "stop-view", "fp-view")
    _assert(r.ok, "stop for projection case failed")
    w.advance_to(101)
    w.confirm_stopped(jid, "cancelled")
    _assert(w.build_wake_packet(jid)["target_owner_id"] == OWNER, "wake failed")
    sig_before = w.replay_signature()
    view = w.gantt_projection()
    _assert(view, "gantt view empty")
    view_rows = len(view)
    _assert(w.replay_signature() == sig_before, "building view mutated state")
    # deleting the view material and building it again cannot change state.
    view.clear()
    sig_after = w.replay_signature()
    _assert(sig_after == sig_before, "deleting projection changed state")
    _assert(all(e["kind"] != "gantt" for e in w.stage_events), "projection wrote a stage event")
    return {"view_rows_before_drop": view_rows,
            "signature_equal": sig_after == sig_before}


def case_explicit_clock_replay() -> Dict[str, Any]:
    def scenario() -> str:
        w = _fresh(stall_threshold=100)
        jid = w.open_job(watch_due_at=100)
        w.advance_to(100)
        r, aid = _stop_with_approval(w, jid, "stop-replay", "fp-replay")
        _assert(r.ok, "replay stop failed")
        w.advance_to(101)
        w.confirm_stopped(jid, "unknown")
        w.build_wake_packet(jid)
        w.reconcile_unknown(jid)
        return w.replay_signature()
    a = scenario()
    b = scenario()
    _assert(a == b, "same explicit clock scenario produced different bytes")
    return {"bytes_equal": a == b, "signature_chars": len(a)}


def case_approval_replay_after_restart() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job()
    r, aid = _stop_with_approval(w, jid, "stop-restart", "fp-restart")
    _assert(r.ok and r.applied, "setup stop failed")
    _assert(w.approvals[aid].consumed, "approval was not consumed before restart")
    w.bump_boot_epoch()
    reuse = _consumed_approval_error(w, aid, "stop-restart", "fp-restart", jid)
    _assert(reuse.code == "APPROVAL_EPOCH_INVALID" and not reuse.ok,
            "post-restart replay not epoch-invalid: %s" % reuse.code)
    _assert(w.stats["approvals_consumed"] == 1, "restart replay consumed twice")

    # Public-path variant: an unconsumed AllowedOnce must also be invalid after
    # the epoch changes, and dispatch must not apply the StopJob.
    w2 = _fresh()
    jid2 = w2.open_job()
    cid2, fp2 = "stop-public-epoch", "fp-public-epoch"
    aid2 = w2.request_approval(SUP, cid2, fp2, jid2, w2.now + 10)
    w2.decide_approval(aid2, "AllowedOnce", HUMAN)
    w2.bump_boot_epoch()
    cmd = make_command(cid2, SUP, jid2, "running", kind="StopJob",
                       idempotency_key="idem-" + cid2,
                       params={"approval_ref": aid2, "args_fingerprint": fp2,
                               "stop_mode": "graceful"})
    r2 = w2.dispatch(SUP, cmd)
    _assert(r2.code == "APPROVAL_EPOCH_INVALID" and not r2.applied,
            "public epoch path not rejected: %s" % r2.code)
    _assert(w2.jobs[jid2].state == "running", "public epoch path changed job")
    return {"code": reuse.code, "public_unconsumed": r2.code,
            "o3b": "UNMEASURABLE (not implemented)"}


def case_envelope_replay_and_expiry() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job()
    # missing field
    cmd = make_command("env-missing", SUP, w.worker_id, "waiting_on_job",
                       kind="PostHint", params={"severity": "HARD_SIGNAL",
                                               "evidence_refs": ["ev:log-1"]})
    del cmd["reason"]
    r = w.dispatch(SUP, cmd)
    _assert(r.code == "INVALID_ENVELOPE", "missing field not rejected: %s" % r.code)
    invalid_code = r.code
    # ttl expired (advance explicit clock to 5)
    w.advance_to(5)
    cmd = make_command("env-expired", HUMAN, w.worker_id, "waiting_on_job",
                       kind="HumanSteer", ttl=0, params={"message": "too late"})
    r = w.dispatch(HUMAN, cmd)
    _assert(r.code == "COMMAND_EXPIRED" and not r.applied, "expired command applied")
    expired_code = r.code
    # state mismatch
    cmd = make_command("env-state", HUMAN, w.worker_id, "running",
                       kind="HumanSteer", params={"message": "wrong state"})
    r = w.dispatch(HUMAN, cmd)
    _assert(r.code == "STATE_MISMATCH", "state mismatch not rejected: %s" % r.code)
    state_code = r.code
    # same idempotency key, new attempt/id -> first result, no second notice.
    first = _human_steer(w, "env-steer-1", "waiting_on_job",
                         idempotency_key="env-idem")
    _assert(first.ok, "first human steer failed")
    second = _human_steer(w, "env-steer-2", "waiting_on_job",
                          idempotency_key="env-idem")
    _assert(second.code == "IDEMPOTENT_REPLAY" and not second.applied,
            "idempotent replay not recognized: %s" % second.code)
    _assert(w.stats["human_steers"] == 1, "idempotent replay created second steer")

    # terminal task: human steer must be rejected.
    w.finish_job(jid, 0, "ev:out-1")
    w.build_wake_packet(jid)
    term = _human_steer(w, "env-term", "at_safe_point", message="too late")
    _assert(term.code == "STATE_MISMATCH", "human steer accepted on terminal task: %s" % term.code)

    # Rejection must not poison an idempotency key: after correcting the state,
    # the same key (new attempt/id) must be allowed to apply once.
    wr = _fresh()
    wr.open_job()
    bad = wr.dispatch(HUMAN, make_command("retry-bad", HUMAN, wr.worker_id, "running",
                                          kind="HumanSteer", idempotency_key="retry-key",
                                          params={"message": "retry"}))
    _assert(bad.code == "STATE_MISMATCH", "bad retry not rejected")
    good = wr.dispatch(HUMAN, make_command("retry-good", HUMAN, wr.worker_id,
                                           "waiting_on_job", kind="HumanSteer",
                                           idempotency_key="retry-key", attempt_id="a2",
                                           params={"message": "retry"}))
    _assert(good.ok and good.applied, "rejected result poisoned key: %s" % good.code)

    # Same key string from two principals must not collide (principal scoping).
    wx = _fresh()
    jx = wx.open_job()
    h_shared = _human_steer(wx, "shared-human", "waiting_on_job",
                            idempotency_key="shared-key")
    _assert(h_shared.ok, "human shared key not accepted")
    s_shared = _posthint(wx, "shared-sup", "waiting_on_job",
                         idempotency_key="shared-key", cooldown=None)
    _assert(s_shared.ok and s_shared.applied,
            "supervisor same key was swallowed by human scope: %s" % s_shared.code)
    _assert(wx.stats["human_steers"] == 1 and wx.stats["hints_sent"] == 1,
            "cross-principal idempotency collided")
    # Same principal/key with a different command kind is a conflict, not a replay.
    _human_steer(wx, "conflict-human", "waiting_on_job", idempotency_key="conflict-key")
    rc = wx.dispatch(HUMAN, make_command("conflict-stop", HUMAN, jx, "running",
                                         kind="StopJob", idempotency_key="conflict-key",
                                         params={"args_fingerprint": "fp-conflict"}))
    _assert(rc.code == "IDEMPOTENCY_KEY_CONFLICT",
            "same-principal different-kind key not conflicted: %s" % rc.code)

    # Same principal/key/kind/target, changed params must also conflict.
    wp = _fresh()
    wp.open_job()
    p1 = _human_steer(wp, "param-key-1", "waiting_on_job", message="first",
                      idempotency_key="param-key")
    _assert(p1.ok, "first params message not accepted")
    p2 = _human_steer(wp, "param-key-2", "waiting_on_job", message="second",
                      idempotency_key="param-key")
    _assert(p2.code == "IDEMPOTENCY_KEY_CONFLICT",
            "changed params reused key as replay: %s" % p2.code)
    _assert(wp.stats["human_steers"] == 1, "params conflict created a second notice")
    return {"invalid": invalid_code, "expired": expired_code, "state_mismatch": state_code,
            "idempotent": {"first": first.code, "replay": second.code,
                           "human_steers": w.stats["human_steers"]},
            "terminal": term.code,
            "retry_after_reject": good.code,
            "cross_principal": {"human_steers": wx.stats["human_steers"],
                                "hints_sent": wx.stats["hints_sent"]},
            "idempotency_conflict": rc.code, "payload_conflict": p2.code}


def case_dual_report_extended() -> Dict[str, Any]:
    w = _fresh()
    jid = w.open_job()
    h = _posthint(w, "report-hint", "waiting_on_job", ttl_steps=4)
    _assert(h.ok, "report hint not accepted")
    w.mark_worker_at_safe_point()
    w.deliver_notices_at_safe_point()
    w.mark_notice_seen(h.notice_id)
    w.resolve_notice(h.notice_id, "accepted")
    rep = w.dual_report()
    strength, total = rep["strength"], rep["total"]
    needed = {"hints_sent", "hints_accepted", "hints_ignored", "hints_dismissed",
              "hints_expired_unseen", "supervisor_llm_calls", "supervisor_log_read_count",
              "read_tokens", "gate_llm_calls", "stage2_calls", "stall_detect_latency",
              "stop_lost_race_count"}
    missing = needed - set(strength)
    _assert(not missing, "dual report missing: %r" % sorted(missing))
    _assert(strength["gate_llm_calls"] == 0 and strength["stage2_calls"] == 0,
            "forbidden LLM calls in report")
    _assert(strength["hints_sent"] == 1 and strength["hints_accepted"] == 1,
            "hint counters wrong")
    _assert(all(k in total for k in ("total_tokens", "process_event_count",
                                    "fact_audit_line_count", "total_llm_calls",
                                    "hitl_count")), "total report missing")
    return {"strength_keys": len(strength), "total_keys": len(total),
            "hints_sent": strength["hints_sent"]}


# ---------------------------------------------------------------------------
# P2 substrate cases (RuntimeTask / two jobs / per-object revision)
# ---------------------------------------------------------------------------

def _job_reading(w: World, jid: str) -> Dict[str, Any]:
    j = w.jobs[jid]
    reading = w.meter.read(j, w.now, True)
    reading["state_revision"] = w.state_revision
    reading["policy_rev"] = w.policy_rev
    t = w.tasks[j.runtime_task_id]
    reading["task_revision"] = t.task_revision
    return reading


def case_task_status_evidence_and_permissions() -> Dict[str, Any]:
    w = _fresh()
    tid = w.create_task(
        "fix the failing test", goal_ref="goal:test", constraints_ref="constraints:keep",
        acceptance_ref="acceptance:pass", runtime_priority="P1",
        context_ref="ctx:task-1",
    )
    task = w.tasks[tid]
    rev0 = task.task_revision
    _assert(task.status == "open" and task.task_revision == 1, "task did not open cleanly")
    r = w.change_task_status(SUP, tid, "done", evidence_refs=["ev:out-1"])
    _assert(r.code == "UNAUTHORIZED_ISSUER" and task.status == "open",
            "supervisor changed task status")
    r = w.change_task_status(OWNER, tid, "done", evidence_refs=[])
    _assert(r.code == "EVIDENCE_REQUIRED" and task.status == "open",
            "done accepted without evidence")
    r = w.change_task_status(OWNER, tid, "done", evidence_refs=["ev:missing"])
    _assert(r.code == "UNRESOLVED_REFERENCE" and task.status == "open",
            "done accepted unresolved evidence")
    r = w.change_task_status(OWNER, tid, "done", evidence_refs=["ev:out-1"])
    _assert(r.ok and r.code == "TASK_STATUS_CHANGED", "valid done refused")
    _assert(task.status == "done" and task.completion_evidence_refs == ["ev:out-1"],
            "done evidence not recorded")
    _assert(task.task_revision == rev0 + 1, "done did not bump task_revision exactly once")
    ev = _last(w, "task_status_changed")
    _assert(ev and ev["runtime_task_id"] == tid and ev["to_status"] == "done",
            "task_status_changed event missing namespaced id")
    facts = [e for e in w.ledger if e["kind"] == "task_done_evidence"]
    _assert(facts and facts[-1]["runtime_task_id"] == tid, "task_done_evidence missing")
    _assert(not w.change_task_status(OWNER, tid, "open").ok, "terminal task re-opened")

    tf = w.create_task("failed task", runtime_priority="P2")
    r = w.change_task_status(OWNER, tf, "failed", close_reason="")
    _assert(r.code == "CLOSE_REASON_REQUIRED" and w.tasks[tf].status == "open",
            "failed allowed without close reason")
    r = w.change_task_status(OWNER, tf, "failed", close_reason="build broke")
    _assert(r.code == "EVIDENCE_REQUIRED" and w.tasks[tf].status == "open",
            "failed allowed without evidence")
    r = w.change_task_status(OWNER, tf, "failed", close_reason="build broke",
                             evidence_refs=["ev:missing"])
    _assert(r.code == "UNRESOLVED_REFERENCE" and w.tasks[tf].status == "open",
            "failed allowed unresolved evidence")
    r = w.change_task_status(OWNER, tf, "failed", close_reason="build broke",
                             evidence_refs=["ev:out-1"])
    _assert(r.ok and w.tasks[tf].status == "failed", "failed task not recorded")
    _assert(w.tasks[tf].failure_evidence_refs == ["ev:out-1"],
            "failed evidence not recorded")
    _assert(not any(e["kind"] == "task_done_evidence" and e["runtime_task_id"] == tf
                    for e in w.ledger), "failed task got done evidence")
    failed_fact = next((e for e in w.ledger if e["kind"] == "task_close_evidence"
                        and e["outcome"] == "failed" and e["runtime_task_id"] == tf), None)
    _assert(failed_fact is not None and failed_fact.get("references") == ["ev:out-1"],
            "failed fact missing evidence refs")

    tc = w.create_task("cancelled task", runtime_priority="P2")
    r = w.change_task_status(OWNER, tc, "cancelled", close_reason="owner tried")
    _assert(r.code == "UNAUTHORIZED_ISSUER" and w.tasks[tc].status == "open",
            "worker cancelled task without human")
    r = w.change_task_status(HUMAN, tc, "cancelled", close_reason="user cancelled")
    _assert(r.ok and w.tasks[tc].status == "cancelled", "human cancel refused")
    _assert(any(e["kind"] == "task_close_evidence" and e["outcome"] == "cancelled"
                and e["runtime_task_id"] == tc for e in w.ledger), "cancel fact missing")

    th = w.create_task("human cannot directly finish", runtime_priority="P2")
    r = w.change_task_status(HUMAN, th, "done", evidence_refs=["ev:out-1"])
    _assert(r.code == "UNAUTHORIZED_ISSUER" and w.tasks[th].status == "open",
            "human directly completed task")
    r = w.change_task_status(HUMAN, th, "failed", evidence_refs=["ev:out-1"],
                             close_reason="human says failed")
    _assert(r.code == "UNAUTHORIZED_ISSUER" and w.tasks[th].status == "open",
            "human directly failed task")
    r = w.change_task_status(w.control_plane_id, th, "blocked")
    _assert(r.ok and w.tasks[th].status == "blocked", "control plane could not block")

    return {"done": w.tasks[tid].status, "failed": w.tasks[tf].status,
            "cancelled": w.tasks[tc].status, "done_evidence": task.completion_evidence_refs,
            "failed_evidence": w.tasks[tf].failure_evidence_refs,
            "human_direct_done": False}


def case_task_two_jobs_per_object_revision() -> Dict[str, Any]:
    w = _fresh(stall_threshold=9999)
    tid = w.create_task("two independent jobs", runtime_priority="P1",
                        goal_ref="goal:two", constraints_ref="constraints:c",
                        acceptance_ref="acceptance:a")
    ja = w.open_job(runtime_task_id=tid, watch_due_at=100, idempotency_key="two-a",
                    args_fingerprint="fp-two-a")
    jb = w.open_job(runtime_task_id=tid, watch_due_at=100, idempotency_key="two-b",
                    args_fingerprint="fp-two-b")
    task = w.tasks[tid]
    _assert(w.jobs[ja].runtime_task_id == tid and w.jobs[jb].runtime_task_id == tid,
            "jobs not linked to runtime task")
    _assert(task.job_ids == [ja, jb] and task.status == "waiting",
            "task did not record both jobs as waiting")
    a0, b0, t0 = w.jobs[ja].job_revision, w.jobs[jb].job_revision, task.task_revision
    reading_b = _job_reading(w, jb)
    w.record_progress(ja, "output")
    _assert(w.jobs[ja].job_revision == a0 + 1, "jobA progress did not bump jobA revision")
    _assert(w.jobs[jb].job_revision == b0, "jobA progress bumped jobB revision")
    _assert(task.task_revision == t0, "jobA progress bumped task_revision")
    d = w.gate.evaluate(reading_b, w.state_revision, w.policy_rev,
                        job_revision=w.jobs[jb].job_revision,
                        task_revision=task.task_revision)
    _assert(d.kind != "Reject", "jobA progress made jobB reading stale: %s" % d.kind)
    w.record_progress(jb, "output")
    d_stale = w.gate.evaluate(reading_b, w.state_revision, w.policy_rev,
                              job_revision=w.jobs[jb].job_revision,
                              task_revision=task.task_revision)
    _assert(d_stale.kind == "Reject" and d_stale.error == "STALE_STATE_REVISION",
            "own jobB progress did not stale its old reading")
    w.finish_job(ja, 0, "ev:out-a")
    w.finish_job(jb, 0, "ev:out-b")
    pa, pb = w.build_wake_packet(ja), w.build_wake_packet(jb)
    _assert(pa["target_owner_id"] == task.owner_id == pb["target_owner_id"],
            "wake packet lost task owner")
    _assert("runtime_task_id" in pa and "task_ref" not in pa,
            "wake packet is not runtime_task_id namespaced")
    return {"task": tid, "jobs": [ja, jb], "task_revision_unchanged": True,
            "job_revisions": [w.jobs[ja].job_revision, w.jobs[jb].job_revision]}


def _priority_scenario_signature() -> tuple:
    w = _fresh(stall_threshold=9999)
    tlow = w.create_task("low", runtime_priority="P1")
    thigh = w.create_task("high", runtime_priority="P0")
    tlow2 = w.create_task("low-2", runtime_priority="P1")
    jlow = w.open_job(runtime_task_id=tlow, watch_due_at=100,
                      idempotency_key="ord-low", args_fingerprint="fp-ord-low")
    jhigh = w.open_job(runtime_task_id=thigh, watch_due_at=100,
                       idempotency_key="ord-high", args_fingerprint="fp-ord-high")
    jlow2 = w.open_job(runtime_task_id=tlow2, watch_due_at=100,
                       idempotency_key="ord-low2", args_fingerprint="fp-ord-low2")
    w.advance_to(100)
    due = [e["runtime_job_id"] for e in w.stage_events if e["kind"] == "timer_due"]
    return due, [jhigh, jlow, jlow2], w.replay_signature()


def case_task_priority_tie_break() -> Dict[str, Any]:
    due, expected, sig1 = _priority_scenario_signature()
    _assert(due == expected, "same-time order is not P0 then submission order: %r" % due)
    _due2, _expected2, sig2 = _priority_scenario_signature()
    _assert(sig1 == sig2, "same-time replay signature differs")
    # null due sorts last within the same priority rank.
    w = _fresh(stall_threshold=9999)
    tnull = w.create_task("no-due", runtime_priority="P2")
    tdue = w.create_task("due", runtime_priority="P2")
    jnull = w.open_job(runtime_task_id=tnull, idempotency_key="null-a",
                       args_fingerprint="fp-null-a")
    jdue = w.open_job(runtime_task_id=tdue, watch_due_at=100,
                      idempotency_key="due-a", args_fingerprint="fp-due-a")
    order = [j.job_id for j in w.scheduling_order()]
    _assert(order == [jdue, jnull], "null due not last in same priority: %r" % order)
    # due_at comes before priority in the canonical order: an early due is not preempted.
    w2 = _fresh(stall_threshold=9999)
    tl = w2.create_task("later", runtime_priority="P0")
    te = w2.create_task("early", runtime_priority="P1")
    je = w2.open_job(runtime_task_id=te, watch_due_at=100,
                     idempotency_key="early", args_fingerprint="fp-early")
    jl = w2.open_job(runtime_task_id=tl, watch_due_at=200,
                     idempotency_key="later", args_fingerprint="fp-later")
    pre = [j.job_id for j in w2.scheduling_order()]
    _assert(pre == [je, jl], "scheduling_order let later P0 preempt earlier P1: %r" % pre)
    w2.advance_to(200)
    dut = [e["runtime_job_id"] for e in w2.stage_events if e["kind"] == "timer_due"]
    _assert(dut == [je, jl], "priority preempted earlier due: %r" % dut)
    return {"order": due, "nulls_last": order, "no_preempt": dut,
            "scheduling_order_no_preempt": pre}


def case_event_dictionary_and_exit_order() -> Dict[str, Any]:
    _assert("switch_changed" in runtime.PROCESS_EVENT_KINDS, "switch_changed missing from process dictionary")
    _assert("escalate_held" in runtime.PROCESS_EVENT_KINDS, "escalate_held missing from process dictionary")
    _assert("job_exit" in runtime.FACT_EVENT_KINDS, "job_exit missing from fact dictionary")
    _assert(not (runtime.PROCESS_EVENT_KINDS & runtime.FACT_EVENT_KINDS),
            "process/fact dictionaries overlap: %r" % sorted(runtime.PROCESS_EVENT_KINDS & runtime.FACT_EVENT_KINDS))
    _assert("hitl_decision" in runtime.FACT_EVENT_KINDS and "approval_decision" not in runtime.FACT_EVENT_KINDS,
            "hitl_decision fact name not aligned")
    w = _fresh(stall_threshold=9999)
    jid = w.open_job()
    w.finish_job(jid, 0, "ev:out-1")
    exit_ev = next(e for e in w.ledger if e["kind"] == "job_exit")
    done_ev = next(e for e in w.stage_events if e["kind"] == "job_completed")
    _assert(exit_ev["layer"] == "fact" and done_ev["layer"] == "process",
            "exit/complete layers reversed")
    _assert(exit_ev["seq"] < done_ev["seq"], "job_completed observed before matching job_exit")
    w2 = _fresh(stall_threshold=9999)
    jf = w2.open_job()
    w2.fail_job(jf, "test failure")
    f_exit = next(e for e in w2.ledger if e["kind"] == "job_exit" and e.get("outcome") == "failed")
    f_proc = next(e for e in w2.stage_events if e["kind"] == "job_failed")
    _assert(f_exit["layer"] == "fact" and f_proc["layer"] == "process" and f_exit["seq"] < f_proc["seq"],
            "failed job exit order/layer wrong")

    w3 = _fresh(stall_threshold=9999)
    j3 = w3.open_job()
    aid3 = w3.request_approval(SUP, "hitl-dict-cmd", "fp-hitl", j3, w3.now + 50)
    w3.decide_approval(aid3, "AllowedOnce", HUMAN)
    _assert(any(e["kind"] == "hitl_decision" and e["runtime_job_id"] == j3 for e in w3.ledger),
            "hitl_decision fact missing")
    _assert(not any(e["kind"] == "approval_decision" for e in w3.stage_events + w3.ledger),
            "old approval_decision fact name remains")

    w4 = _fresh(stall_threshold=9999)
    j4 = w4.open_job()
    stop4, _aid4 = _stop_with_approval(w4, j4, "stop-confirm-completed", "fp-confirm-completed")
    _assert(stop4.ok, "stop for confirm_stopped test failed")
    w4.confirm_stopped(j4, "completed")
    c_exit = next(e for e in w4.ledger if e["kind"] == "job_exit" and e["runtime_job_id"] == j4)
    c_proc = next(e for e in w4.stage_events if e["kind"] == "job_completed"
                  and e["runtime_job_id"] == j4)
    _assert(c_exit["layer"] == "fact" and c_proc["layer"] == "process"
            and c_exit["seq"] < c_proc["seq"],
            "confirm_stopped(completed) missing/follows job_completed process")

    tid = w.create_task("dictionary task", runtime_priority="P2")
    w.record_switch_change("gate.mode", "off", "shadow", runtime_task_id=tid)
    w.record_escalate_held(jid, "RB-STALL-001", "meter:no_output_elapsed", "fp-hold")
    _assert(_last(w, "switch_changed")["layer"] == "process", "switch_changed not process")
    _assert(_last(w, "escalate_held")["runtime_job_id"] == jid, "escalate_held not namespaced")
    _assert(all(e["kind"] in runtime.PROCESS_EVENT_KINDS for e in w.stage_events),
            "stage event outside process dictionary")
    _assert(all(e["kind"] in runtime.FACT_EVENT_KINDS for e in w.ledger),
            "ledger event outside fact dictionary")
    _assert(all("job_id" not in e and "task_ref" not in e and "schema" in e
                for e in w.stage_events + w.ledger),
            "event wire still contains bare job_id/task_ref or lacks schema")
    for ww in (w, w2, w3, w4):
        evs = ww.stage_events + ww.ledger
        _assert(all(all(k in e for k in ("actor_id", "policy_rev", "rev_scope", "refs"))
                    for e in evs),
                "event envelope missing common fields")
        _assert(all(e["policy_rev"] == ww.policy_rev for e in evs),
                "event policy_rev does not match current world")
    _assert(done_ev["rev_scope"].get("job_revision") == w.jobs[jid].job_revision,
            "job_completed rev_scope not the current job revision")
    return {"dictionary": "process/fact", "exit_before_complete": True}


def _all_off_observables() -> Dict[str, Any]:
    from collections import Counter
    w = _fresh(stall_threshold=9999)
    jid = w.open_job(watch_due_at=200)
    w.advance_to(20)
    w.record_progress(jid, "output")
    w.advance_to(220)
    w.finish_job(jid, 0, "ev:out-1")
    packet = w.build_wake_packet(jid)
    keys = ["gate_escalations", "gate_decisions", "supervisor_wakes",
            "supervisor_llm_calls", "gate_llm_calls", "stage2_calls",
            "hints_sent", "human_steers", "timer_due_count", "wake_packets"]
    return {
        "schema": "rightbrain.substrate-p2-all-off/0.1",
        "scenario": ("fixed benign: open_job(watch_due_at=200); progress output at 20; "
                     "advance 220; finish_job exit0; wake packet; no switches exist in pre-P2 twin"),
        "job_state": w.jobs[jid].state, "exit_code": w.jobs[jid].exit_code,
        "worker_state": w.worker_state,
        "target_owner_id": packet["target_owner_id"],
        "unread_notice_count": len(packet["unread_notices"]),
        "counters": {k: int(w.stats[k]) for k in keys},
        "stage_event_count": len(w.stage_events), "fact_count": len(w.ledger),
        "stage_kind_counts": dict(sorted(Counter(e["kind"] for e in w.stage_events).items())),
        "fact_kind_counts": dict(sorted(Counter(e["kind"] for e in w.ledger).items())),
    }


def case_p2_all_off_baseline_diff() -> Dict[str, Any]:
    import json
    from pathlib import Path
    here = Path(__file__).resolve()
    p = here.parents[2] / "docs/reviews/assets/rightbrain-task-p2-2026-12-27/all-off-observables-before.json"
    before = json.loads(p.read_text())
    after = _all_off_observables()
    _assert(after == before, "all-off observable baseline changed")
    return {"baseline": "byte-equal", "stage_events": after["stage_event_count"],
            "facts": after["fact_count"], "timer_due": after["counters"]["timer_due_count"]}


# ---------------------------------------------------------------------------
# mutant / teeth-of-the-test sanity
# ---------------------------------------------------------------------------

def case_mutants() -> Dict[str, Any]:
    """Real source mutants: copy the code to /tmp, break one branch, rerun a case.

    This is not a data-level mock. The target case must reach its own assertion
    and print FAIL (a syntax/import error does not count as a killed mutant).
    """
    import subprocess
    import sys
    import tempfile
    from pathlib import Path
    import shutil

    here = Path(__file__).resolve().parent
    mutants = [
        ("allowed_once_branch_removed",
         'if ap.outcome != "AllowedOnce":', "if False:",
         ["hitl_closed_set_and_single_use"]),
        ("boot_epoch_guard_removed",
         "if ap.boot_epoch != self.boot_epoch:", "if False:",
         ["approval_replay_after_restart"]),
        ("undeclared_guard_removed",
         'if j.tool_decl == "undeclared":', "if False:",
         ["undeclared_blocked_even_with_hitl"]),
        ("irreversible_guard_removed",
         'if j.tool_decl == "irreversible":', "if False:",
         ["irreversible_no_auto_stop"]),
        ("issued_by_consistency_removed",
         'if cmd["issued_by"] != authenticated_principal:', "if False:",
         ["principal_spoofing"]),
        ("single_use_guard_removed",
         "if ap.consumed:", "if False:",
         ["hitl_closed_set_and_single_use"]),
        ("approval_target_guard_removed",
         "or ap.target != target):", "):",
         ["approval_target_binding"]),
        ("human_allowlist_removed",
         "return principal in self.trusted_humans",
         'return principal.startswith("human:")',
         ["principal_spoofing"]),
        ("idempotency_scope_removed",
         'scope = authenticated_principal + "|" + key', "scope = key",
         ["envelope_replay_and_expiry"]),
        ("idempotency_cache_rejections_restored",
         "if result.ok and result.applied:", "if True:",
         ["envelope_replay_and_expiry"]),
        ("idempotency_payload_guard_removed",
         'or prior.get("payload_fp") != payload_fp):', "):",
         ["envelope_replay_and_expiry"]),
        ("phase_active_cap_removed",
         "j.phase_active_until = min(self.now + self.phase_grace, cap_end)",
         "j.phase_active_until = self.now + self.phase_grace",
         ["silent_compile_no_false_alarm"]),
        ("task_done_evidence_guard_removed",
         "if not refs:", "if False:",
         ["task_status_evidence_and_permissions"]),
        ("task_status_permission_guard_removed",
         "if not allowed:", "if False:",
         ["task_status_evidence_and_permissions"]),
        ("per_object_job_revision_guard_removed",
         'if job_revision is not None and reading.get("job_revision") != job_revision:',
         "if False:",
         ["task_two_jobs_per_object_revision"]),
        ("priority_tie_break_key_removed",
         "for j in sorted((j for j in due_jobs if j.watch_due_at == self.now),\n"
         "                            key=self.job_order_key):",
         "for j in sorted((j for j in due_jobs if j.watch_due_at == self.now),\n"
         "                            key=lambda j: j.submission_seq):",
         ["task_priority_tie_break"]),
        ("task_failed_evidence_guard_removed",
         'if new_status == "done" or new_status == "failed":',
         'if new_status == "done":',
         ["task_status_evidence_and_permissions"]),
        ("human_task_done_permission_removed",
         "allowed = cp or owner",
         "allowed = cp or human or owner",
         ["task_status_evidence_and_permissions"]),
        ("event_rev_scope_removed",
         'if "rev_scope" not in fields:',
         "if False:",
         ["event_dictionary_and_exit_order"]),
        ("confirm_completed_process_removed",
         'self._stage("job_completed", job_id=job_id, stop_lost_race=True)',
         "pass",
         ["event_dictionary_and_exit_order"]),
        ("process_fact_overlap_reintroduced",
         "boot_epoch_changed checkpoint_written command_rejected command_settled",
         "approval_consumed boot_epoch_changed checkpoint_written command_rejected command_settled",
         ["event_dictionary_and_exit_order"]),
    ]

    killed = []
    for name, old, new, targets in mutants:
        with tempfile.TemporaryDirectory(prefix="rb-mut-") as td:
            tmp = Path(td)
            for fname in ("runtime.py", "cases.py", "probe.py"):
                shutil.copyfile(str(here / fname), str(tmp / fname))
            path = tmp / "runtime.py"
            src = path.read_text()
            if src.count(old) != 1:
                raise AssertionError("mutant anchor count != 1: %s" % name)
            path.write_text(src.replace(old, new, 1))
            for target in targets:
                cp = subprocess.run(
                    [sys.executable, str(tmp / "probe.py"), "--case", target],
                    cwd=td, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                    text=True, timeout=30,
                )
                out = cp.stdout + cp.stderr
                if cp.returncode == 0:
                    raise AssertionError("mutant survived: %s -> %s" % (name, target))
                if ("FAIL " + target) not in out:
                    raise AssertionError(
                        "mutant did not reach target assertion (possible syntax/import red): %s / %s"
                        % (name, target))
                killed.append({"mutant": name, "target": target})

    return {"mutants": len(mutants), "killed": len(killed),
            "all_targeted_cases_red": len(killed) == len(mutants), "detail": killed}


# ---------------------------------------------------------------------------
# registry
# ---------------------------------------------------------------------------

CASES: Dict[str, Callable[[], Dict[str, Any]]] = {
    "baseline": case_baseline,
    "all_off": case_all_off,
    "job_yield_resume": case_job_yield_resume,
    "watch_due_no_events": case_watch_due_no_events,
    "stop_completed_race": case_stop_completed_race,
    "stall_stop_and_reconcile": case_stall_stop_and_reconcile,
    "silent_compile_no_false_alarm": case_silent_compile_no_false_alarm,
    "undeclared_blocked_even_with_hitl": case_undeclared_blocked_even_with_hitl,
    "irreversible_no_auto_stop": case_irreversible_no_auto_stop,
    "hitl_closed_set_and_single_use": case_hitl_closed_set_and_single_use,
    "approval_target_binding": case_approval_target_binding,
    "principal_spoofing": case_principal_spoofing,
    "supervisor_log_read_audit": case_supervisor_log_read_audit,
    "post_hint_lifecycle": case_post_hint_lifecycle,
    "hint_no_authority": case_hint_no_authority,
    "quiet_checkpoint": case_quiet_checkpoint,
    "gate_purity": case_gate_purity,
    "stale_revision": case_stale_revision,
    "window_overlap": case_window_overlap,
    "projection_drop": case_projection_drop,
    "explicit_clock_replay": case_explicit_clock_replay,
    "approval_replay_after_restart": case_approval_replay_after_restart,
    "envelope_replay_and_expiry": case_envelope_replay_and_expiry,
    "dual_report_extended": case_dual_report_extended,
    "task_status_evidence_and_permissions": case_task_status_evidence_and_permissions,
    "task_two_jobs_per_object_revision": case_task_two_jobs_per_object_revision,
    "task_priority_tie_break": case_task_priority_tie_break,
    "event_dictionary_and_exit_order": case_event_dictionary_and_exit_order,
    "p2_all_off_baseline_diff": case_p2_all_off_baseline_diff,
    "mutants": case_mutants,
}
