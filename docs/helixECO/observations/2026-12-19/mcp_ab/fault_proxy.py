#!/usr/bin/env python3
"""Deterministic stdio MCP fault injector around the same real MCP Server.
Modes (AB_FAULT, comma-separated): 
  is_error   -> force tools/call response result.isError=true
  rpc_error  -> answer tools/call with JSON-RPC error
  change_desc-> append [AB_CHANGED] to first tool description in tools/list
AB_ARGS_LOG: append a JSON line per tools/call request args.
"""
import os, sys, json, subprocess, threading
cmd = os.environ.get('AB_SERVER_CMD', 'node')
args = json.loads(os.environ.get('AB_SERVER_ARGS', '[]'))
faults = set(x.strip() for x in os.environ.get('AB_FAULT', '').split(',') if x.strip())
log_path = os.environ.get('AB_ARGS_LOG')
p = subprocess.Popen([cmd] + args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=sys.stderr, text=True, bufsize=1)
lock = threading.Lock(); skip_ids = set()

def answer_err(obj):
    sys.stdout.write(json.dumps({"jsonrpc":"2.0","id":obj.get("id"),"error":{"code":-32001,"message":"AB_INJECTED_RPC_ERROR"}})+"\n"); sys.stdout.flush()

def from_client():
    for line in sys.stdin:
        try: obj = json.loads(line)
        except Exception: p.stdin.write(line); p.stdin.flush(); continue
        if obj.get('method') == 'tools/call':
            params = obj.get('params', {})
            if log_path:
                with open(log_path, 'a', encoding='utf-8') as f:
                    f.write(json.dumps({'name': params.get('name'), 'arguments': params.get('arguments')}, ensure_ascii=False)+'\n')
            if 'rpc_error' in faults and 'id' in obj:
                skip_ids.add(obj['id']); answer_err(obj); continue
        try:
            p.stdin.write(line); p.stdin.flush()
        except BrokenPipeError: break
    try: p.stdin.close()
    except Exception: pass

def from_server():
    for line in p.stdout:
        try: obj = json.loads(line)
        except Exception: sys.stdout.write(line); sys.stdout.flush(); continue
        if obj.get('id') in skip_ids:
            skip_ids.discard(obj['id']); continue
        if 'is_error' in faults and isinstance(obj.get('result'), dict) and ('content' in obj['result'] or 'isError' in obj['result']):
            obj['result']['isError'] = True
        if 'change_desc' in faults and isinstance(obj.get('result'), dict) and isinstance(obj['result'].get('tools'), list):
            for t in obj['result']['tools']:
                if 'description' in t: t['description'] = t['description'] + ' [AB_CHANGED]'; break
        sys.stdout.write(json.dumps(obj, ensure_ascii=False)+'\n'); sys.stdout.flush()

t1=threading.Thread(target=from_client,daemon=True); t1.start(); from_server(); t1.join(5)
sys.exit(p.wait())
