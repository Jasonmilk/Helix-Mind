#!/usr/bin/env python3
"""Real Cellrix live-agent stdio driver for the Foundation E2E run.

Speaks the documented CIB/1.0 MSGPACK length-prefixed frame protocol using a
small stdlib-only MessagePack codec (no third-party deps). Sends two
send_message actions and records events, streamed text and action responses.
"""
import json
import os
import select
import struct
import subprocess
import sys
import time

BIN = "/Users/jason/Developer/Jasonmilk/Cellrix/target/debug/live-agent"
ENDPOINT = "http://127.0.0.1:60161"


# ---------- minimal MessagePack ----------
class Reader:
    def __init__(self, data):
        self.data = data
        self.i = 0

    def byte(self):
        b = self.data[self.i]
        self.i += 1
        return b

    def take(self, n):
        chunk = self.data[self.i:self.i + n]
        self.i += n
        return chunk

    def unpack_int(self, fmt):
        size = struct.calcsize(fmt)
        v = struct.unpack(fmt, self.take(size))[0]
        return v

    def parse(self):
        b = self.byte()
        if b <= 0x7f:
            return b
        if b >= 0xe0:
            return b - 256
        if 0x80 <= b <= 0x8f:
            return self.map(b & 0x0f)
        if 0x90 <= b <= 0x9f:
            return self.array(b & 0x0f)
        if 0xa0 <= b <= 0xbf:
            return self.str(b & 0x1f)
        if b == 0xc0:
            return None
        if b == 0xc2:
            return False
        if b == 0xc3:
            return True
        if b == 0xc4:
            n = self.byte()
            return self.bin(n)
        if b == 0xc5:
            n = self.unpack_int(">H")
            return self.bin(n)
        if b == 0xc6:
            n = self.unpack_int(">I")
            return self.bin(n)
        if b == 0xc7:
            n = self.byte()
            return self.ext(self.byte(), n)
        if b == 0xc8:
            n = self.unpack_int(">H")
            return self.ext(self.byte(), n)
        if b == 0xc9:
            n = self.unpack_int(">I")
            return self.ext(self.byte(), n)
        if b == 0xca:
            return struct.unpack(">f", self.take(4))[0]
        if b == 0xcb:
            return struct.unpack(">d", self.take(8))[0]
        if b == 0xcc:
            return self.byte()
        if b == 0xcd:
            return self.unpack_int(">H")
        if b == 0xce:
            return self.unpack_int(">I")
        if b == 0xcf:
            return self.unpack_int(">Q")
        if b == 0xd0:
            return self.unpack_int(">b")
        if b == 0xd1:
            return self.unpack_int(">h")
        if b == 0xd2:
            return self.unpack_int(">i")
        if b == 0xd3:
            return self.unpack_int(">q")
        if b == 0xd4:
            return self.ext(self.byte(), 1)
        if b == 0xd5:
            return self.ext(self.byte(), 2)
        if b == 0xd6:
            return self.ext(self.byte(), 4)
        if b == 0xd7:
            return self.ext(self.byte(), 8)
        if b == 0xd8:
            return self.ext(self.byte(), 16)
        if b == 0xd9:
            n = self.byte()
            return self.str(n)
        if b == 0xda:
            n = self.unpack_int(">H")
            return self.str(n)
        if b == 0xdb:
            n = self.unpack_int(">I")
            return self.str(n)
        if b == 0xdc:
            return self.array(self.unpack_int(">H"))
        if b == 0xdd:
            return self.array(self.unpack_int(">I"))
        if b == 0xde:
            return self.map(self.unpack_int(">H"))
        if b == 0xdf:
            return self.map(self.unpack_int(">I"))
        raise ValueError(f"unsupported msgpack prefix 0x{b:02x} at {self.i - 1}")

    def str(self, n):
        return self.take(n).decode("utf-8", "replace")

    def bin(self, n):
        raw = self.take(n)
        return {"__bin_len__": len(raw)}

    def ext(self, ext_type, n):
        raw = self.take(n)
        return {"__ext_type__": ext_type, "__ext_len__": len(raw)}

    def array(self, n):
        return [self.parse() for _ in range(n)]

    def map(self, n):
        out = {}
        for _ in range(n):
            k = self.parse()
            v = self.parse()
            out[k if isinstance(k, str) else str(k)] = v
        return out


def pack(obj):
    if obj is None:
        return b"\xc0"
    if obj is True:
        return b"\xc3"
    if obj is False:
        return b"\xc2"
    if isinstance(obj, int):
        if 0 <= obj <= 0x7f:
            return bytes([obj])
        if -32 <= obj < 0:
            return bytes([obj & 0xff])
        if 0 <= obj <= 0xff:
            return b"\xcc" + bytes([obj])
        if 0 <= obj <= 0xffff:
            return b"\xcd" + struct.pack(">H", obj)
        if 0 <= obj <= 0xffffffff:
            return b"\xce" + struct.pack(">I", obj)
        if 0 <= obj <= 0xffffffffffffffff:
            return b"\xcf" + struct.pack(">Q", obj)
        return b"\xd3" + struct.pack(">q", obj)
    if isinstance(obj, str):
        raw = obj.encode("utf-8")
        n = len(raw)
        if n <= 31:
            return bytes([0xa0 | n]) + raw
        if n <= 0xff:
            return b"\xd9" + bytes([n]) + raw
        if n <= 0xffff:
            return b"\xda" + struct.pack(">H", n) + raw
        return b"\xdb" + struct.pack(">I", n) + raw
    if isinstance(obj, list):
        n = len(obj)
        if n <= 15:
            head = bytes([0x90 | n])
        elif n <= 0xffff:
            head = b"\xdc" + struct.pack(">H", n)
        else:
            head = b"\xdd" + struct.pack(">I", n)
        return head + b"".join(pack(x) for x in obj)
    if isinstance(obj, dict):
        n = len(obj)
        if n <= 15:
            head = bytes([0x80 | n])
        elif n <= 0xffff:
            head = b"\xde" + struct.pack(">H", n)
        else:
            head = b"\xdf" + struct.pack(">I", n)
        return head + b"".join(pack(k) + pack(v) for k, v in obj.items())
    raise TypeError(f"cannot pack {type(obj)}")


# ---------- stdio driver ----------
def read_exact(fd, n, timeout):
    buf = b""
    deadline = time.time() + timeout
    while len(buf) < n:
        remaining = deadline - time.time()
        if remaining <= 0:
            raise TimeoutError(f"timeout reading {n} bytes (got {len(buf)})")
        r, _, _ = select.select([fd], [], [], remaining)
        if not r:
            raise TimeoutError(f"timeout reading {n} bytes (got {len(buf)})")
        chunk = os.read(fd, n - len(buf))
        if not chunk:
            raise EOFError("live-agent stdout closed")
        buf += chunk
    return buf


def read_line(fd, timeout=10):
    out = b""
    deadline = time.time() + timeout
    while not out.endswith(b"\n"):
        remaining = deadline - time.time()
        if remaining <= 0:
            raise TimeoutError("timeout reading handshake line")
        r, _, _ = select.select([fd], [], [], remaining)
        if not r:
            raise TimeoutError("timeout reading handshake line")
        b = os.read(fd, 1)
        if not b:
            raise EOFError("live-agent stdout closed during handshake")
        out += b
    return out.decode("utf-8", "replace")


def read_frame(fd, timeout=90):
    length = struct.unpack("<I", read_exact(fd, 4, timeout))[0]
    if length <= 0 or length > 64 * 1024 * 1024:
        raise ValueError(f"bad frame length {length}")
    data = read_exact(fd, length, timeout)
    return Reader(data).parse()


def send_frame(fd, obj):
    body = pack(obj)
    os.write(fd, struct.pack("<I", len(body)) + body)


def summarize_event(frame):
    if not isinstance(frame, dict):
        return {"kind": "nonmap", "raw_type": type(frame).__name__}
    if "event" in frame:
        ev = frame.get("event")
        data = frame.get("data")
        if ev in ("manifest", "snapshot"):
            if isinstance(data, dict):
                keys = sorted(data.keys())
                return {"kind": "event", "event": ev, "data_keys": keys}
            return {"kind": "event", "event": ev}
        if ev == "text_message_content" and isinstance(data, dict):
            return {"kind": "event", "event": ev, "message_id": data.get("message_id"), "delta": data.get("delta")}
        return {"kind": "event", "event": ev, "data": data if isinstance(data, (str, int, float, bool)) else None}
    for key in ("success", "failure", "pending"):
        if key in frame:
            return {"kind": "response", "response": key, "payload": frame[key]}
    return {"kind": "other", "keys": sorted(frame.keys())}


def main():
    transcript_path = sys.argv[1] if len(sys.argv) > 1 else "live_agent_transcript.jsonl"
    stderr_path = sys.argv[2] if len(sys.argv) > 2 else "live_agent_stderr.log"
    env = os.environ.copy()
    env["ANAPHASE_ENDPOINT"] = ENDPOINT
    with open(stderr_path, "wb") as errf:
        proc = subprocess.Popen(
            [BIN, "--mode", "stdio", ENDPOINT],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=errf,
            env=env,
            bufsize=0,
        )
        out_fd = proc.stdout.fileno()
        in_fd = proc.stdin.fileno()
        transcript = []
        handshake = read_line(out_fd, 10)
        transcript.append({"kind": "handshake", "line": handshake})
        # The client writes its own handshake line first; live-agent consumes one line
        # from stdin before reading length-prefixed request frames.
        os.write(in_fd, b"CIB/1.0 MSGPACK\n")
        # Drain the manifest + initial snapshot so we can assert manifest actions.
        pre_events = []
        manifest = None
        while manifest is None:
            frame = read_frame(out_fd, 20)
            s = summarize_event(frame)
            pre_events.append(s)
            if s.get("event") == "manifest":
                manifest = frame.get("data")
        transcript.extend(pre_events)

        def run_turn(turn, message):
            send_frame(in_fd, {
                "action_id": "send_message",
                "parameters": {"message": message},
                "view_hash": None,
            })
            events = []
            text_parts = []
            response = None
            deadline = time.time() + 90
            while response is None:
                if time.time() > deadline:
                    raise TimeoutError(f"turn {turn} response timeout")
                frame = read_frame(out_fd, 30)
                s = summarize_event(frame)
                events.append(s)
                if s.get("event") == "text_message_content" and s.get("message_id") == "stream":
                    text_parts.append(s.get("delta") or "")
                if s.get("kind") == "response":
                    response = s
            transcript.append({
                "kind": "turn",
                "turn": turn,
                "message": message,
                "response": response,
                "stream_text": "".join(text_parts),
                "event_counts": count_events(events),
                "non_heartbeat_events": [e for e in events if e.get("event") not in ("heartbeat", "snapshot")],
            })
            return response

        r1 = run_turn(1, "请计算 17*23+9，并告诉我是多少。")
        r2 = run_turn(2, "在上一轮结果的基础上，请计算 2**10+24，并告诉我是多少。")

        # Close stdin so live-agent sees EOF; then stop the bridge process.
        try:
            proc.stdin.close()
        except Exception:
            pass
        time.sleep(0.2)
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=3)

    actions = []
    if isinstance(manifest, dict):
        actions = [a.get("id") for a in manifest.get("actions", []) if isinstance(a, dict)]
    summary = {
        "handshake": handshake.strip(),
        "manifest_actions": actions,
        "turns": [
            {
                "turn": t["turn"],
                "response": t["response"],
                "stream_text": t["stream_text"],
                "event_counts": t["event_counts"],
            }
            for t in transcript if t.get("kind") == "turn"
        ],
    }
    with open(transcript_path, "w", encoding="utf-8") as f:
        for row in transcript:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(json.dumps(summary, ensure_ascii=False, indent=2))


def count_events(events):
    counts = {}
    for e in events:
        k = e.get("event") or e.get("kind") or "unknown"
        counts[k] = counts.get(k, 0) + 1
    return counts


if __name__ == "__main__":
    main()
