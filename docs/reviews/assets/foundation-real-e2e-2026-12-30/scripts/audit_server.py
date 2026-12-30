#!/usr/bin/env python3
"""Controlled local safety-audit endpoint for Foundation real E2E.

NOT a product service: test double for the deployment-layer audit endpoint.
POST /audit -> 2xx JSON {"allow": true|false}; mode read from AUDIT_MODE_FILE
each request: allow | deny | error (HTTP 500).
"""
import json
import os
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORT = int(os.environ.get("AUDIT_PORT", "60198"))
LOG_PATH = os.environ.get("AUDIT_LOG", "")
MODE_FILE = os.environ.get("AUDIT_MODE_FILE", "")


def log(entry):
    if not LOG_PATH:
        return
    with open(LOG_PATH, "a", encoding="utf-8") as f:
        f.write(json.dumps(entry, ensure_ascii=False) + "\n")


def current_mode():
    if MODE_FILE:
        try:
            m = open(MODE_FILE, encoding="utf-8").read().strip()
            if m in ("allow", "deny", "error"):
                return m
        except FileNotFoundError:
            pass
    return "allow"


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, fmt, *args):
        return

    def _send(self, status, payload):
        data = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Connection", "close")
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.path in ("/health", "/"):
            self._send(200, {"ok": True, "mode": current_mode()})
        else:
            self._send(404, {"error": "not found"})

    def do_POST(self):
        n = int(self.headers.get("Content-Length", "0") or "0")
        raw = self.rfile.read(n) if n else b"{}"
        try:
            body = json.loads(raw.decode("utf-8"))
        except Exception:
            body = {}
        mode = current_mode()
        log({"ts": time.time(), "path": self.path, "body": body, "mode": mode})
        if self.path != "/audit":
            self._send(404, {"error": "not found"})
            return
        if mode == "error":
            self._send(500, {"error": "controlled audit unavailable"})
        elif mode == "deny":
            self._send(200, {"allow": False})
        else:
            self._send(200, {"allow": True})


if __name__ == "__main__":
    if MODE_FILE and not os.path.exists(MODE_FILE):
        open(MODE_FILE, "w", encoding="utf-8").write("allow\n")
    log({"event": "start", "port": PORT, "pid": os.getpid()})
    server = ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
    server.serve_forever()
