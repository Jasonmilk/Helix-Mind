#!/usr/bin/env python3
"""R1 sensitive-content scan over audit chains, runtime logs, summaries and the report.

The test fixtures deliberately carry synthetic sentinel constants in their source
to prove that bodies/headers/keys/URLs do not leak. This scanner checks the
runtime outputs (Tuck audit chains, test/run logs, summaries, report) for those
sentinels and for credential/auth-header/URL shapes. It never reads a real
credential source. It does not scan itself or the source-formatting diff logs.
"""

import glob
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

EVID = Path(__file__).resolve().parent
REPORT = EVID.parents[2] / "REPORT-r1-upstream-error-audit-2027-01-01.md"

SENTINELS = [
    "R1_REQUEST_BODY_SENTINEL",
    "R1_RESPONSE_BODY_SENTINEL",
    "R1_URL_QUERY_SENTINEL",
    "R1_ANAPHASE_BODY_SENTINEL",
    "R1_ANAPHASE_HEADER_SENTINEL",
    "R1_ANAPHASE_KEY_SENTINEL",
    "synthetic-r1-caller-key",
    "synthetic-r1-upstream-key",
]
SHAPES = {
    "auth_header": re.compile(r"(?i)bearer\s+[A-Za-z0-9._~+/=-]{8,}"),
    "auth_assignment": re.compile(
        r"(?i)authorization\s*[:=]\s*[\"']?[A-Za-z0-9._~+/=-]{8,}"
    ),
    "url": re.compile(r"https?://[^\s\"']+"),
    "loopback_host": re.compile(r"127\.0\.0\.1"),
    "key_like": re.compile(r"\bsk-[A-Za-z0-9_-]{16,}"),
}


def main() -> int:
    targets = []
    targets.extend(sorted(EVID.glob("tuck-chains/*.jsonl")))
    for pattern in [
        "tuck-r1-test.log",
        "tuck-gateway-regression.log",
        "tuck-gateway-lib-tests.log",
        "tuck-build.log",
        "anaphase-reasoning-error-tests.log",
        "anaphase-reasoning-unit-tests.log",
        "anaphase-foundation-main-path.log",
        "anaphase-real-fixture-nonignored.log",
        "anaphase-line-budget.log",
        "tuck-r1-audit-summary.json",
        "tuck-verify-chain-summary.txt",
        "00-baseline.txt",
        "01-commands-results.txt",
        "diff-summary.txt",
        "static-gates.txt",
    ]:
        p = EVID / pattern
        if p.exists():
            targets.append(p)
    if REPORT.exists():
        targets.append(REPORT)

    value_hits = []
    shape_hits = []
    for path in targets:
        text = path.read_text(errors="replace")
        for marker in SENTINELS:
            if marker in text:
                value_hits.append((path.name, "synthetic_marker " + marker))
        for label, rx in SHAPES.items():
            if rx.search(text):
                shape_hits.append((path.name, label))

    lines = [
        f"scanned_at={datetime.now(timezone.utc).astimezone().isoformat()}",
        f"files_scanned={len(targets)}",
        f"synthetic_sensitive_marker_hits={len(value_hits)}",
        f"auth_header_or_url_or_key_shape_hits={len(shape_hits)}",
        "scope=tuck-chains/*.jsonl + runtime/test logs + summaries + report",
        "excluded=scan-sensitive.py itself (contains synthetic marker constants) and rustfmt source-diff logs",
        "real_credentials_used=none (local loopback fixtures only)",
        "result=" + ("FAIL" if value_hits or shape_hits else "PASS"),
    ]
    if value_hits or shape_hits:
        lines.append("hits=" + repr(value_hits + shape_hits))
    out = "\n".join(lines) + "\n"
    (EVID / "sensitive-scan.txt").write_text(out)
    print(out, end="")
    return 0 if not value_hits and not shape_hits else 1


if __name__ == "__main__":
    sys.exit(main())
