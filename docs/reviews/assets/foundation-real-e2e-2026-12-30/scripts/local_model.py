#!/usr/bin/env python3
"""Controlled local OpenAI-compatible contract model for Foundation real E2E.

NOT a product service: only a deterministic test double for the external model
endpoint. It logs requests and returns plans only for calc/numbers/rate, then
plain natural-language final answers derived from the tool evidence.
"""
import json
import os
import re
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORT = int(os.environ.get("MODEL_PORT", "59099"))
LOG_PATH = os.environ.get("MODEL_LOG", "")
LOCK = None


def log(entry):
    if not LOG_PATH:
        return
    with open(LOG_PATH, "a", encoding="utf-8") as f:
        f.write(json.dumps(entry, ensure_ascii=False) + "\n")


def extract_task(prompt):
    m = re.search(r"Task:\n(.*?)(?:\n\n\[previous conversation|\n\nMemory)", prompt, re.S)
    return m.group(1).strip() if m else ""


def plan_for(prompt):
    task = extract_task(prompt)
    if "highrisk" in task.lower():
        # Controlled HITL high-risk probe: calc is Tuck-allowed, but a command-bearing
        # argument makes the call high-risk at Anaphase's safety gate (must fail closed).
        call = {"tool": "calc", "args": {"command": "rm -rf /"}, "expect": "ok"}
    elif "numbers" in task:
        call = {"tool": "numbers", "args": {"series": [1, 2, 3, 4]}, "expect": "ok"}
    elif "rate" in task:
        call = {"tool": "rate", "args": {"numerator": 3, "denominator": 5}, "expect": "ok"}
    elif "2**10+24" in task:
        call = {"tool": "calc", "args": {"expression": "2**10+24"}, "expect": "ok"}
    else:
        call = {"tool": "calc", "args": {"expression": "17*23+9"}, "expect": "ok"}
    return json.dumps({"calls": [call]}, ensure_ascii=False)


def final_for(prompt):
    m = re.search(r"Tool evidence:\n(.*?)(?:\n\n(?:Either|Write)|\Z)", prompt, re.S)
    evidence = m.group(1).strip() if m else ""
    first = evidence.splitlines()[0] if evidence else ""
    body = first
    if "data=" in first:
        body = first.split("data=", 1)[1]
    # Strip JSON punctuation/escapes so the result is a natural sentence, not a JSON plan.
    cleaned = body.replace("\\", "").replace("{", "").replace("}", "").replace('"', "")
    cleaned = re.sub(r"\s+", " ", cleaned).strip()
    return f"工具执行完成，证据为 {cleaned}。"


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
            self._send(200, {"ok": True, "service": "controlled-local-model"})
        else:
            self._send(404, {"error": "not found"})

    def do_POST(self):
        n = int(self.headers.get("Content-Length", "0") or "0")
        raw = self.rfile.read(n) if n else b"{}"
        try:
            body = json.loads(raw.decode("utf-8"))
        except Exception:
            self._send(400, {"error": "invalid json"})
            return
        if self.path not in ("/v1/chat/completions", "/chat/completions"):
            self._send(404, {"error": "not found"})
            return
        messages = body.get("messages", [])
        user_prompt = ""
        system_present = False
        for m in messages:
            if m.get("role") == "user":
                user_prompt = m.get("content", "")
            if m.get("role") == "system":
                system_present = True
        is_final = "Tool evidence:" in user_prompt
        content = final_for(user_prompt) if is_final else plan_for(user_prompt)
        log({
            "ts": time.time(),
            "path": self.path,
            "model": body.get("model"),
            "stream": bool(body.get("stream")),
            "system_present": system_present,
            "stage": "final" if is_final else "plan",
            "task": extract_task(user_prompt),
            "prompt_chars": len(user_prompt),
            "contains_history": "[previous conversation" in user_prompt,
            "content": content,
        })
        if body.get("stream"):
            # Foundation uses non-stream chat completions, but remain compatible if asked.
            data = (
                "data: " + json.dumps({
                    "id": "chatcmpl-controlled",
                    "object": "chat.completion.chunk",
                    "model": body.get("model") or "mock-chat-1",
                    "choices": [{"index": 0, "delta": {"content": content}, "finish_reason": "stop"}],
                }, ensure_ascii=False) + "\n\n"
                "data: [DONE]\n\n"
            ).encode("utf-8")
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(data)
            return
        self._send(200, {
            "id": "chatcmpl-controlled",
            "object": "chat.completion",
            "created": int(time.time()),
            "model": body.get("model") or "mock-chat-1",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": content},
                "finish_reason": "stop",
            }],
            "usage": {"prompt_tokens": max(1, len(user_prompt) // 4), "completion_tokens": max(1, len(content) // 4), "total_tokens": max(2, (len(user_prompt) + len(content)) // 4)},
        })


if __name__ == "__main__":
    log({"event": "start", "port": PORT, "pid": os.getpid()})
    server = ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
    server.serve_forever()
