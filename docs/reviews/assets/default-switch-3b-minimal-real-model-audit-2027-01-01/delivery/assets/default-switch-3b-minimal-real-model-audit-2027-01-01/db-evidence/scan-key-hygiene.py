#!/usr/bin/env python3
"""Post-report hygiene scan for the default-switch-3b evidence package.

Run after the report exists. Re-reads the FlowModus free-agnes key into memory
(never printed) and scans evidence + report + the new fixture for exact value
leaks and for auth-header / credential-assignment shapes. Writes counts only.
"""

import json
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path("/Users/jason/Developer/Jasonmilk")
EVID = Path(__file__).resolve().parent
REPORT = Path(
    "/Users/jason/Doubao/chats/2026-12-30/new-chat/"
    "REPORT-default-switch-3b-minimal-real-model-audit-2027-01-01.md"
)
SECRET_FILE = ROOT / "FlowModus/flowmodus-rs/registry/.secrets/free-agnes-ai.json"
TEST_FILE = ROOT / "anaphase-helix/tests/foundation_real_flowmodus_tuck_e2e.rs"

SHAPES = {
    "auth_header": re.compile(r"(?i)bearer\s+[A-Za-z0-9._~+/=-]{8,}"),
    "auth_assignment": re.compile(
        r"(?i)authorization\s*[:=]\s*[\"']?[A-Za-z0-9._~+/=-]{8,}"
    ),
    "credential_field_assignment": re.compile(
        r"(?i)(?<![A-Za-z0-9_])(upstream_key|api_key)\s*=\s*[\"'][^\"'\n]{8,}[\"']"
    ),
}


def main() -> int:
    key = json.loads(SECRET_FILE.read_text()).get("api_key") or ""

    paths = sorted(p for p in EVID.rglob("*") if p.is_file())
    for extra in [REPORT, TEST_FILE]:
        if extra.exists():
            paths.append(extra)

    # Every file the working tree added under anaphase-helix (untracked files).
    out = subprocess.run(
        ["git", "-C", str(ROOT / "anaphase-helix"), "status", "--porcelain"],
        capture_output=True,
        text=True,
    )
    untracked = []
    for line in out.stdout.splitlines():
        if line.startswith("?? "):
            rel = line[3:].strip()
            target = ROOT / "anaphase-helix" / rel
            if target.is_dir():
                untracked.extend(p for p in target.rglob("*") if p.is_file())
            elif target.is_file():
                untracked.append(target)
    for path in untracked:
        if path not in paths:
            paths.append(path)

    value_hits = []
    shape_hits = []
    for path in paths:
        try:
            text = path.read_text(errors="replace")
        except OSError:
            continue
        if key and key in text:
            value_hits.append(("free_agnes_key", str(path)))
        for label, rx in SHAPES.items():
            if rx.search(text):
                shape_hits.append((label, str(path)))

    lines = [
        f"scanned_at={datetime.now(timezone.utc).astimezone().isoformat()}",
        f"files_scanned={len(paths)}",
        f"exact_credential_value_hits={len(value_hits)}",
        f"auth_header_or_credential_assignment_shape_hits={len(shape_hits)}",
        "exact_value_scanned=FlowModus free-agnes-ai api_key (never printed)",
        "other_synthetic_tuck_tokens=already deleted with the temp config; covered by shape scan",
        f"untracked_anaphase_files={len(untracked)}",
    ]
    if value_hits or shape_hits:
        lines.append("hit_paths=" + json.dumps(value_hits + shape_hits))
    lines.append("result=" + ("FAIL" if value_hits or shape_hits else "PASS"))
    text = "\n".join(lines) + "\n"
    (EVID / "post-report-key-scan.txt").write_text(text)
    print(text, end="")
    return 0 if not value_hits and not shape_hits else 1


if __name__ == "__main__":
    sys.exit(main())
