#!/usr/bin/env python3
"""R3 evidence harness (outside both writable repos).

Runs the canonical R3 commands on this machine, captures command/exit/output
logs under `harness/`, regenerates the real-process E2E evidence under
`green/` / `red/` / `red-tuck-startup/`, collects repo status/diff and runs a
redaction scan. No external network, no real keys: only loopback test doubles
and synthetic credentials that are redacted from every saved file.
"""
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

EV = Path(__file__).resolve().parent
HARNESS = EV / "harness"
ANA = Path("/Users/jason/Developer/Jasonmilk/anaphase-helix")
TUCK = Path("/Users/jason/Developer/Jasonmilk/Tuck")
OTHER_REPOS = [
    Path("/Users/jason/Developer/Jasonmilk/helix-mind"),
    Path("/Users/jason/Developer/Jasonmilk/FlowModus"),
    Path("/Users/jason/Developer/Jasonmilk/helix-tentacle"),
    Path("/Users/jason/Developer/Jasonmilk/Cellrix"),
]
RUST_BIN = "/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin"
TUCK_BIN = TUCK / "target/debug/tuck"

SECRETS = [
    "synthetic-r3-e2e-tuck-caller-key",
    "synthetic-r3-e2e-upstream-key-a",
    "synthetic-r3-e2e-upstream-key-b",
    "synthetic-r3-e2e-gate-secret-123456",
    "anaphase-r3-e2e.synthetic-r3-e2e-gate-secret-123456",
]


def base_env(extra=None):
    env = os.environ.copy()
    env["PATH"] = f"{RUST_BIN}:{env.get('PATH', '')}"
    env.pop("R3_EVIDENCE_DIR", None)
    if extra:
        env.update(extra)
    return env


def run(name, args, cwd, env=None, timeout=300, expect_zero=True):
    log_path = HARNESS / f"{name}.log"
    proc = subprocess.run(
        args,
        cwd=str(cwd),
        env=env or base_env(),
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        timeout=timeout,
    )
    log_path.write_text(
        f"$ (cd {cwd} && {' '.join(args)})\nexit_code={proc.returncode}\n\n{proc.stdout}"
    )
    if expect_zero and proc.returncode != 0:
        raise SystemExit(f"command failed ({proc.returncode}): {' '.join(args)}; see {log_path}")
    return proc


def git(repo, *args):
    return subprocess.run(
        ["git", *args], cwd=str(repo), capture_output=True, text=True, check=True
    ).stdout


def main():
    if HARNESS.exists():
        shutil.rmtree(HARNESS)
    HARNESS.mkdir(parents=True)
    for sub in ["green", "red", "red-tuck-startup"]:
        p = EV / sub
        if p.exists():
            shutil.rmtree(p)

    # 1. Six-repo status + HEAD + writable-repo diffs.
    repos = [ANA, TUCK] + OTHER_REPOS
    status = {}
    for repo in repos:
        status[str(repo)] = {
            "head": git(repo, "rev-parse", "--short", "HEAD").strip(),
            "status": git(repo, "status", "--porcelain").splitlines(),
        }
    (HARNESS / "repo-status.json").write_text(json.dumps(status, indent=2) + "\n")
    for repo in OTHER_REPOS:
        assert status[str(repo)]["status"] == [], f"read-only repo dirty: {repo}"
    worktrees = {
        "anaphase-helix": ANA,
        "Tuck": TUCK,
    }
    for label, repo in worktrees.items():
        diff = git(repo, "diff")
        (HARNESS / f"{label}.tracked.diff").write_text(diff)
        stat = git(repo, "diff", "--stat")
        (HARNESS / f"{label}.diffstat.txt").write_text(stat)
        files = status[str(repo)]["status"]
        (HARNESS / f"{label}.status.txt").write_text("\n".join(files) + "\n")

    # 2. Tuck build with gateway/access/audit_chain + tests.
    run(
        "tuck-build",
        ["cargo", "build", "-p", "tuck", "--features", "gateway,access,audit_chain"],
        TUCK,
    )
    run("tuck-core-tests", ["cargo", "test", "-p", "tuck-core"], TUCK)
    run("tuck-gateway-tests", ["cargo", "test", "-p", "tuck-gateway", "--all-features"], TUCK)
    run(
        "tuck-strict-route-tier-tests",
        ["cargo", "test", "-p", "tuck-gateway", "--all-features", "--test", "strict_route_tier"],
        TUCK,
    )

    # 3. Anaphase R3 targeted matrix + real-process E2E (evidence written into EV).
    run(
        "anaphase-r3-route-binding",
        ["cargo", "test", "--test", "r3_route_binding"],
        ANA,
    )
    e2e_env = base_env({"R3_EVIDENCE_DIR": str(EV)})
    run(
        "anaphase-r3-e2e",
        ["cargo", "test", "--test", "r3_flowmodus_tuck_e2e", "--", "--test-threads=1", "--nocapture"],
        ANA,
        env=e2e_env,
    )

    # 4. Offline verify-chain on the freshly produced green audit chain.
    audit = EV / "green" / "tuck-audit.jsonl"
    verify = run(
        "verify-chain",
        [str(TUCK_BIN), "--verify-chain", str(audit)],
        ANA,
    )
    verify_json = json.loads(verify.stdout)
    assert verify_json.get("ok") is True and verify_json.get("records") == 9, verify_json
    (HARNESS / "verify-chain.json").write_text(json.dumps(verify_json, indent=2) + "\n")

    # 5. Static gates.
    run("line-budget", ["python3", "ci/check_line_budget.py"], ANA)
    run("adr-refs", ["python3", "ci/check_adr_refs.py"], ANA)
    run("anaphase-diff-check", ["git", "diff", "--check"], ANA)
    run("tuck-diff-check", ["git", "diff", "--check"], TUCK)
    new_files = [
        (ANA, "src/route_binding.rs"),
        (ANA, "tests/r3_support/mod.rs"),
        (ANA, "tests/r3_route_binding.rs"),
        (ANA, "tests/r3_flowmodus_tuck_e2e.rs"),
        (TUCK, "crates/tuck-gateway/tests/strict_route_tier.rs"),
    ]
    for repo, rel in new_files:
        run(f"rustfmt-{Path(rel).stem}", ["rustfmt", "--edition", "2021", "--config", "skip_children=true", "--check", rel], repo)
    # Existing modified files: record that they are not whole-file rustfmt clean
    # at HEAD either (whole-file rustfmt is deliberately not applied).
    for repo, rel in [
        (ANA, "src/model_routing.rs"),
        (ANA, "src/config.rs"),
        (TUCK, "crates/tuck-core/src/config.rs"),
    ]:
        base = subprocess.run(
            ["git", "show", f"HEAD:{rel}"],
            cwd=str(repo),
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        tmp = HARNESS / f"head-baseline-{Path(rel).stem}.rs"
        tmp.write_text(base)
        head_proc = subprocess.run(
            ["rustfmt", "--edition", "2021", "--config", "skip_children=true", "--check", str(tmp)],
            cwd=str(repo),
            env=base_env(),
            capture_output=True,
            text=True,
        )
        (HARNESS / f"rustfmt-head-baseline-{Path(rel).stem}.log").write_text(
            f"file={rel}\nHEAD rustfmt --check exit_code={head_proc.returncode} "
            "(non-zero = pre-existing repo formatting drift at baseline)\n"
            f"{head_proc.stdout[:2000]}{head_proc.stderr[:2000]}"
        )
        tmp.unlink()

    # 6. Residual process check.
    pg = subprocess.run(
        ["pgrep", "-fl", "target/debug/tuck|target/debug/anaphase"],
        capture_output=True,
        text=True,
    )
    residual_lines = [
        line
        for line in pg.stdout.splitlines()
        if "/target/debug/tuck" in line or "/target/debug/anaphase" in line
    ]
    (HARNESS / "residual-processes.txt").write_text(
        "\n".join(residual_lines) + ("\n" if residual_lines else "")
    )
    assert not residual_lines, f"residual processes: {residual_lines}"

    # 7. Redaction / sensitive scan over every saved evidence file.
    patterns = [re.compile(re.escape(s)) for s in SECRETS] + [
        re.compile(r"Bearer\s+[A-Za-z0-9._-]+"),
        re.compile(r"sk-[A-Za-z0-9]{8,}"),
        re.compile(r"ghp_[A-Za-z0-9]{8,}"),
        re.compile(r"AKIA[0-9A-Z]{12,}"),
        re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
    ]
    hits = []
    scanned = 0
    for path in sorted(EV.rglob("*")):
        if not path.is_file():
            continue
        if path.name == "sensitive-scan.txt" or path == Path(__file__).resolve():
            continue
        try:
            text = path.read_text()
        except (UnicodeDecodeError, IsADirectoryError):
            continue
        scanned += 1
        for pat in patterns:
            for m in pat.finditer(text):
                hits.append(f"{path.relative_to(EV)}: {pat.pattern!r}")
    scan_text = (
        f"scanned_files={scanned}\nmatches={len(hits)}\n" + "\n".join(hits) + ("\n" if hits else "")
    )
    (HARNESS / "sensitive-scan.txt").write_text(scan_text)
    assert not hits, f"sensitive scan hits: {hits}"

    summary = {
        "commands": sorted(p.name for p in HARNESS.glob("*.log")),
        "all_commands_exit_zero": True,
        "green_verify_chain": verify_json,
        "residual_processes": residual_lines,
        "sensitive_scan_matches": len(hits),
        "sensitive_scan_files": scanned,
        "read_only_repos_clean": True,
        "artifacts": {
            "green": str(EV / "green"),
            "red": str(EV / "red"),
            "red_tuck_startup": str(EV / "red-tuck-startup"),
            "harness": str(HARNESS),
        },
    }
    (HARNESS / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    sys.exit(main())
