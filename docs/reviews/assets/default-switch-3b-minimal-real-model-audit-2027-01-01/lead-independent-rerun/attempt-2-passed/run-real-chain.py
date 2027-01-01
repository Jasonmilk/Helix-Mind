#!/usr/bin/env python3
"""Run the default-switch-3b minimal real text chain.

Real FlowModus `serve` (auto route, free agnes pool) → operator-temp Tuck
gateway config (0600, outside every repo; upstream key injected in memory from
FlowModus `.secrets/free-agnes-ai.json`, never printed) → real Tuck gateway →
real free model → real Tuck gateway audit chain → real Anaphase Foundation
`/v1/chat`. The Rust fixture spawns Tuck/Mind/Tentacle/Anaphase and asserts the
chain; this script owns the secret-bearing Tuck config lifecycle and the final
hygiene scan.

This file contains no credential values. It reads the FlowModus registry secret
only into memory and writes it to the 0600 temp Tuck config; stdout never
includes it. The temp config is deleted before this script exits.
"""

import hashlib
import json
import os
import re
import secrets
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path("/Users/jason/Developer/Jasonmilk")
EVID = Path(__file__).resolve().parent
FM_DIR = ROOT / "FlowModus/flowmodus-rs"
FM_BIN = FM_DIR / "target/debug/flowmodus"
SECRET_FILE = FM_DIR / "registry/.secrets/free-agnes-ai.json"
TUCK_BIN = ROOT / "Tuck/target/debug/tuck"
MIND_BIN = ROOT / "helix-mind/target/debug/helix-mind-cli"
TENTACLE_BIN = ROOT / "helix-tentacle/target/debug/tentacle"
ANAPHASE_DIR = ROOT / "anaphase-helix"
TEST_FILE = ANAPHASE_DIR / "tests/foundation_real_flowmodus_tuck_e2e.rs"
FLOWMODUS_PORT = 60053
AUDIT_PATH = EVID / "tuck-gateway-audit.chain"
TUCK_CONFIG_NAME = "tuck-gateway-3b.toml"

OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def now() -> str:
    return datetime.now(timezone.utc).astimezone().isoformat()


def port_open(port: int) -> bool:
    with socket.socket() as s:
        s.settimeout(0.3)
        return s.connect_ex(("127.0.0.1", port)) == 0


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def http_json(method: str, url: str, payload=None, timeout: float = 15.0):
    data = json.dumps(payload).encode() if payload is not None else None
    req = urllib.request.Request(
        url,
        data=data,
        method=method,
        headers={"Content-Type": "application/json"} if data is not None else {},
    )
    with OPENER.open(req, timeout=timeout) as resp:
        return resp.status, resp.read().decode()


def toml_str(value: str) -> str:
    return json.dumps(value)


def read_jsonl(path: Path):
    if not path.exists():
        return []
    rows = []
    for line in path.read_text(errors="replace").splitlines():
        if line.strip():
            try:
                rows.append(json.loads(line))
            except json.JSONDecodeError:
                pass
    return rows


def scan_for_secrets(paths, secret_values):
    """Return (value_hits, shape_hits). Only file paths and counts are reported."""
    shapes = {
        "auth_header": re.compile(r"(?i)bearer\s+[A-Za-z0-9._~+/=-]{8,}"),
        "auth_assignment": re.compile(
            r"(?i)authorization\s*[:=]\s*[\"']?[A-Za-z0-9._~+/=-]{8,}"
        ),
        "credential_field_assignment": re.compile(
            r"(?i)(?<![A-Za-z0-9_])(upstream_key|api_key)\s*=\s*[\"'][^\"'\n]{8,}[\"']"
        ),
    }
    value_hits = []
    shape_hits = []
    for path in paths:
        if not path.is_file():
            continue
        try:
            text = path.read_text(errors="replace")
        except OSError:
            continue
        for label, value in secret_values:
            if value and value in text:
                value_hits.append((label, str(path)))
        for label, rx in shapes.items():
            if rx.search(text):
                shape_hits.append((label, str(path)))
    return value_hits, shape_hits


def run_verify(tag: str):
    out = subprocess.run(
        [str(TUCK_BIN), "--verify-chain", str(AUDIT_PATH)],
        capture_output=True,
        text=True,
        timeout=30,
    )
    text = (
        f"$ {TUCK_BIN} --verify-chain {AUDIT_PATH}\n"
        f"exit={out.returncode}\nstdout:\n{out.stdout}\nstderr:\n{out.stderr}\n"
    )
    (EVID / f"tuck-verify-chain-{tag}-harness.txt").write_text(text)
    return out.returncode, text


def main() -> int:
    started = now()
    if EVID.name != "db-evidence":
        print("refusing: script must live in the db-evidence directory", file=sys.stderr)
        return 2
    if AUDIT_PATH.exists():
        print(f"refusing: {AUDIT_PATH} already exists; start a fresh evidence run", file=sys.stderr)
        return 2
    if port_open(FLOWMODUS_PORT):
        print(f"refusing: 127.0.0.1:{FLOWMODUS_PORT} is already in use", file=sys.stderr)
        return 2
    for label, path in [
        ("flowmodus", FM_BIN),
        ("tuck", TUCK_BIN),
        ("helix-mind-cli", MIND_BIN),
        ("tentacle", TENTACLE_BIN),
        ("flowmodus secret file", SECRET_FILE),
    ]:
        if not path.exists():
            print(f"missing {label}: {path}", file=sys.stderr)
            return 2

    (EVID / "01-command.txt").write_text(
        "\n".join(
            [
                f"started={started}",
                f"cwd={ANAPHASE_DIR}",
                "REAL_* env keys: REAL_EVIDENCE_DIR, REAL_FLOWMODUS_URL, REAL_TUCK_CONFIG, "
                "REAL_TUCK_PORT, REAL_TUCK_API_KEY, REAL_GATE_TOKEN, REAL_TUCK_AUDIT_PATH "
                "(values deliberately not recorded; the Tuck caller token and gate token are "
                "synthetic and the upstream credential is never in the test process)",
                "cargo test --test foundation_real_flowmodus_tuck_e2e -- --ignored --nocapture --test-threads=1",
                f"flowmodus: {FM_BIN} serve --port {FLOWMODUS_PORT} (cwd {FM_DIR})",
            ]
        )
        + "\n"
    )

    fm_log = open(EVID / "flowmodus.serve.log", "wb")
    fm_proc = None
    secret_dir = None
    tuck_config = None
    scan_hits = (0, 0)
    rc = 1
    tuck_api_key = None
    gate_token = None
    gate_secret = None
    agnes_key = None

    try:
        # 1) Real FlowModus serve + preflight auto route (used only to write the
        #    Tuck upstream; the fixture makes its own real route call and uses
        #    that response's model).
        fm_proc = subprocess.Popen(
            [str(FM_BIN), "serve", "--port", str(FLOWMODUS_PORT)],
            cwd=str(FM_DIR),
            stdin=subprocess.DEVNULL,
            stdout=fm_log,
            stderr=subprocess.STDOUT,
        )
        fm_url = f"http://127.0.0.1:{FLOWMODUS_PORT}"
        healthy = False
        for _ in range(200):
            try:
                status, body = http_json("GET", f"{fm_url}/healthz", timeout=2)
                if status == 200 and json.loads(body).get("ok") is True:
                    healthy = True
                    break
            except Exception:
                pass
            if fm_proc.poll() is not None:
                break
            time.sleep(0.05)
        if not healthy:
            raise RuntimeError("real FlowModus did not become healthy")

        status, route_text = http_json(
            "POST",
            f"{fm_url}/api/route",
            {
                "mode": "auto",
                "query": "hi",
                "requirements": {"allowed_supplier_ids": ["agnes-ai"]},
            },
        )
        (EVID / "flowmodus-route-preflight.json").write_text(route_text + "\n")
        if status != 200:
            raise RuntimeError(f"preflight /api/route returned HTTP {status}")
        preflight = json.loads(route_text)
        if preflight.get("supplier_id") != "agnes-ai":
            raise RuntimeError("preflight route left the agnes-ai supplier constraint")
        if not preflight.get("model_id") or not str(preflight.get("model_id")).strip():
            raise RuntimeError("preflight route returned no model")
        upstream = preflight.get("endpoint_url", "")
        if not upstream.startswith("https://apihub.agnes-ai.com/"):
            raise RuntimeError("preflight route did not return the free agnes endpoint")

        # 2) Temp Tuck gateway config (0600, outside every repo). The upstream
        #    key is read into memory here and written directly to the file; it
        #    is never printed, logged, or passed in argv/env to any process.
        secret_doc = json.loads(SECRET_FILE.read_text())
        agnes_key = secret_doc.get("api_key")
        if not isinstance(agnes_key, str) or not agnes_key:
            raise RuntimeError("FlowModus free-agnes-ai secret has an empty api_key")
        tuck_api_key = "tk-ds3b-" + secrets.token_urlsafe(24)
        gate_secret = secrets.token_urlsafe(32)
        gate_token = "anaphase-e2e." + gate_secret
        gate_hash = hashlib.sha256(gate_secret.encode()).hexdigest()

        secret_dir = Path(tempfile.mkdtemp(prefix="ds3b-secret-", dir="/tmp"))
        os.chmod(secret_dir, 0o700)
        tuck_config = secret_dir / TUCK_CONFIG_NAME
        tuck_port = free_port()
        tuck_config_body = (
            "[server]\n"
            'host = "127.0.0.1"\n'
            f"port = {tuck_port}\n\n"
            "[log]\n"
            'level = "info"\n'
            'format = "text"\n\n'
            "[audit]\n"
            "enabled = false\n"
            f"log_path = {toml_str(str(secret_dir / 'tuck-core-audit.log'))}\n\n"
            "[gateway]\n"
            "enabled = true\n"
            f"upstream = {toml_str(upstream)}\n"
            f"upstream_key = {toml_str(agnes_key)}\n"
            f"api_key = {toml_str(tuck_api_key)}\n"
            f"audit_path = {toml_str(str(AUDIT_PATH))}\n"
            'access_rules_path = ""\n'
            "access_observe_only = true\n\n"
            "[[gateway.gate_auth_keys]]\n"
            'key_id = "anaphase-e2e"\n'
            'principal = "anaphase"\n'
            f'key_sha256 = "{gate_hash}"\n'
            'allowed_scopes = ["anaphase"]\n'
            'not_after = "2035-01-01T00:00:00Z"\n'
            "revoked = false\n"
        )
        fd = os.open(tuck_config, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(fd, "w") as handle:
            handle.write(tuck_config_body)
        os.chmod(tuck_config, 0o600)
        mode = os.stat(tuck_config).st_mode & 0o777
        if mode != 0o600:
            raise RuntimeError(f"temp Tuck config mode is {mode:o}, expected 0600")

        # Sanitized evidence: endpoint + presence booleans + mode only. No
        # credential, hash, or config body.
        (EVID / "tuck-config-sanitized.txt").write_text(
            "\n".join(
                [
                    f"upstream = {toml_str(upstream)}",
                    "upstream_key_present = true",
                    "api_key_present = true",
                    "gateway_enabled = true",
                    f"gate_auth_keys = 1",
                    f"audit_path = {toml_str(str(AUDIT_PATH))}",
                    f'config_mode = "{mode:04o}"',
                    f"config_location = repository-external /tmp/0600 (path not recorded in evidence)",
                    "upstream_key_source = FlowModus/flowmodus-rs/registry/.secrets/free-agnes-ai.json (read-only, in memory)",
                ]
            )
            + "\n"
        )
        print(
            f"[harness] preflight route: {preflight.get('supplier_id')} / "
            f"{preflight.get('model_id')} @ {upstream} (tier=free); "
            f"Tuck config mode={mode:o} (credential values not printed)"
        )

        # 3) Run the Rust fixture with the secret-bearing env only for the Tuck
        #    caller credential and the synthetic gate token. The upstream key is
        #    not passed to the fixture or to Anaphase.
        env = os.environ.copy()
        for key in list(env):
            if key.startswith("ANAPHASE_"):
                env.pop(key, None)
        env.update(
            {
                "REAL_EVIDENCE_DIR": str(EVID),
                "REAL_FLOWMODUS_URL": fm_url,
                "REAL_TUCK_CONFIG": str(tuck_config),
                "REAL_TUCK_PORT": str(tuck_port),
                "REAL_TUCK_API_KEY": tuck_api_key,
                "REAL_GATE_TOKEN": gate_token,
                "REAL_TUCK_AUDIT_PATH": str(AUDIT_PATH),
                "REAL_TUCK_BIN": str(TUCK_BIN),
                "REAL_MIND_BIN": str(MIND_BIN),
                "REAL_TENTACLE_BIN": str(TENTACLE_BIN),
            }
        )
        env["PATH"] = (
            str(Path.home() / ".cargo/bin")
            + ":"
            + str(Path.home() / ".rustup/toolchains/stable-aarch64-apple-darwin/bin")
            + ":"
            + env.get("PATH", "")
        )
        cmd = [
            "cargo",
            "test",
            "--test",
            "foundation_real_flowmodus_tuck_e2e",
            "--",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ]
        with open(EVID / "cargo-test.log", "wb") as log:
            log.write(("$ " + " ".join(cmd) + "\n").encode())
            proc = subprocess.Popen(
                cmd,
                cwd=str(ANAPHASE_DIR),
                env=env,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
            )
            for line in proc.stdout:
                log.write(line)
                log.flush()
                sys.stdout.buffer.write(line)
                sys.stdout.buffer.flush()
            rc = proc.wait()
        print(f"[harness] cargo test exit={rc}")

    except Exception as exc:  # noqa: BLE001 - report type/message only, never credential data
        print(f"[harness] ERROR: {type(exc).__name__}: {exc}", file=sys.stderr)
        rc = rc or 1
    finally:
        # Cleanup independent of test outcome.
        if fm_proc is not None:
            fm_proc.terminate()
            try:
                fm_proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                fm_proc.kill()
                fm_proc.wait(timeout=5)
        fm_log.close()

        try:
            cleanup = []
            if tuck_config is not None and tuck_config.exists():
                cleanup.append(f"temp Tuck config mode before delete={os.stat(tuck_config).st_mode & 0o777:o}")
                shutil.rmtree(secret_dir)
                cleanup.append(f"temp Tuck config dir removed={not secret_dir.exists()}")
                cleanup.append(f"temp Tuck config removed={not tuck_config.exists()}")
            elif secret_dir is not None and secret_dir.exists():
                shutil.rmtree(secret_dir)
                cleanup.append("temp Tuck secret dir removed")
            time.sleep(0.3)
            cleanup.append(f"flowmodus port released={not port_open(FLOWMODUS_PORT)}")
            (EVID / "cleanup.txt").write_text("\n".join(cleanup) + "\n")
            print("[harness] " + "; ".join(cleanup))
        except Exception as exc:  # noqa: BLE001
            (EVID / "cleanup.txt").write_text(f"cleanup error: {type(exc).__name__}: {exc}\n")
            print(f"[harness] cleanup error: {type(exc).__name__}: {exc}", file=sys.stderr)
            rc = rc or 1

        # Audit chain verification + counts (chain lives in evidence, no secrets).
        try:
            if AUDIT_PATH.exists():
                verify_rc, _ = run_verify("final")
                rows = read_jsonl(AUDIT_PATH)
                traces = {}
                for row in rows:
                    payload = row.get("payload", {})
                    trace = payload.get("trace_id")
                    kind = payload.get("kind")
                    if trace:
                        traces.setdefault(trace, []).append(kind)
                counts = [
                    f"audit_path={AUDIT_PATH}",
                    f"rows={len(rows)}",
                    f"verify_chain_exit={verify_rc}",
                    f"traces={json.dumps(traces, ensure_ascii=False, indent=2)}",
                ]
                (EVID / "tuck-audit-counts.txt").write_text("\n".join(counts) + "\n")
                if verify_rc != 0:
                    rc = rc or 1
            else:
                (EVID / "tuck-audit-counts.txt").write_text("audit chain missing\n")
                rc = rc or 1
        except Exception as exc:  # noqa: BLE001
            print(f"[harness] audit count error: {type(exc).__name__}: {exc}", file=sys.stderr)
            rc = rc or 1

        # Repository status for all six repos (proves only anaphase-helix has
        # the new fixture and the read-only repos stayed clean).
        status_lines = []
        for repo in ["anaphase-helix", "Tuck", "FlowModus", "helix-tentacle", "Cellrix", "helix-mind"]:
            out = subprocess.run(
                ["git", "-C", str(ROOT / repo), "status", "--porcelain"],
                capture_output=True,
                text=True,
            )
            head = subprocess.run(
                ["git", "-C", str(ROOT / repo), "rev-parse", "HEAD"],
                capture_output=True,
                text=True,
            )
            status_lines.append(
                f"{repo}: HEAD={head.stdout.strip()} porcelain={out.stdout.strip() or '<clean>'}"
            )
        (EVID / "repo-status.txt").write_text("\n".join(status_lines) + "\n")

        # Final hygiene scan over evidence + the new fixture. Generic shapes plus
        # the exact values available in this process (the Agnes key is re-read
        # from the still-unchanged FlowModus secret file if cleanup already
        # dropped the local variable).
        try:
            if not agnes_key:
                agnes_key = json.loads(SECRET_FILE.read_text()).get("api_key")
            secret_values = [
                ("free_agnes_key", agnes_key or ""),
                ("tuck_caller_token", tuck_api_key or ""),
                ("gate_token", gate_token or ""),
                ("gate_secret", gate_secret or ""),
            ]
            scan_paths = [p for p in sorted(EVID.rglob("*")) if p.is_file()]
            scan_paths.append(TEST_FILE)
            value_hits, shape_hits = scan_for_secrets(scan_paths, secret_values)
            scan_hits = (len(value_hits), len(shape_hits))
            report = [
                f"scanned_at={now()}",
                f"files_scanned={len(scan_paths)}",
                f"exact_credential_value_hits={len(value_hits)}",
                f"auth_header_or_credential_assignment_shape_hits={len(shape_hits)}",
                f"agent_upstream_key_source={SECRET_FILE} (value never printed)",
                "note=the repo fixture contains only the leak-detector literal, never a credential value",
            ]
            if value_hits or shape_hits:
                report.append("hit_paths=" + json.dumps(value_hits + shape_hits))
                rc = rc or 1
            (EVID / "secret-scan.txt").write_text("\n".join(report) + "\n")
            print(
                f"[harness] hygiene scan: files={len(scan_paths)} "
                f"exact_value_hits={len(value_hits)} shape_hits={len(shape_hits)}"
            )
        except Exception as exc:  # noqa: BLE001
            print(f"[harness] hygiene scan error: {type(exc).__name__}: {exc}", file=sys.stderr)
            rc = rc or 1

    (EVID / "run-finished.txt").write_text(
        f"finished={now()}\nstarted={started}\nrc={rc}\n"
        f"value_hits={scan_hits[0]}\nshape_hits={scan_hits[1]}\n"
    )
    return rc


if __name__ == "__main__":
    sys.exit(main())
