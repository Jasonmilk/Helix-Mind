#!/usr/bin/env python3
"""Run the O3-A Job Runtime / PostHint / HITL prototype acceptance cases.

This is a scripted in-memory twin, not production evidence. No wall clock, no
network, no LLM calls, no production WAL/storage/core writes.

Usage:
    python3 prototypes/rightbrain_gate/probe.py --list
    python3 prototypes/rightbrain_gate/probe.py --case job_yield_resume
    python3 prototypes/rightbrain_gate/probe.py --all
    python3 prototypes/rightbrain_gate/probe.py --all --json > /tmp/probe.json
"""

from __future__ import annotations

import argparse
import json
import sys
import traceback
from typing import Any, Dict

import cases


def _run(name: str) -> Dict[str, Any]:
    fn = cases.CASES.get(name)
    if fn is None:
        raise KeyError("unknown case: %s" % name)
    try:
        detail = fn()
        return {"name": name, "status": "pass", "detail": detail or {}}
    except Exception as exc:  # report the failure honestly; do not swallow it
        detail = {"error_type": type(exc).__name__, "error": str(exc)}
        if isinstance(exc, AssertionError):
            detail["traceback"] = traceback.format_exc(limit=4)
        return {"name": name, "status": "fail", "detail": detail}


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--case", metavar="NAME", help="run one case")
    group.add_argument("--all", action="store_true", help="run every case")
    group.add_argument("--list", action="store_true", help="list case names")
    parser.add_argument("--json", action="store_true", help="emit machine-readable JSON")
    args = parser.parse_args(argv)

    if args.list:
        for name in cases.CASES:
            print(name)
        return 0

    names = list(cases.CASES) if args.all else [args.case]
    if args.case and args.case not in cases.CASES:
        print("unknown case: %s\nuse --list" % args.case, file=sys.stderr)
        return 2

    results = []
    for name in names:
        result = _run(name)
        results.append(result)
        if not args.json:
            if result["status"] == "pass":
                print("PASS %-38s %s" % (name, json.dumps(result["detail"], ensure_ascii=False,
                                                            sort_keys=True)))
            else:
                print("FAIL %-38s %s" % (name, result["detail"].get("error_type", "Error")))
                if result["detail"].get("error"):
                    print("     %s" % result["detail"]["error"])
                if result["detail"].get("traceback"):
                    print(result["detail"]["traceback"].rstrip())

    failed = [r for r in results if r["status"] != "pass"]
    if args.json:
        print(json.dumps({"results": results, "passed": len(results) - len(failed),
                          "failed": len(failed), "total": len(results)},
                         ensure_ascii=False, sort_keys=True))
    else:
        print("SUMMARY passed=%d failed=%d total=%d" %
              (len(results) - len(failed), len(failed), len(results)))

    # A single failed/unknown case makes the run red.
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
