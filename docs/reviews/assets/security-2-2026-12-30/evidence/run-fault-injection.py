#!/usr/bin/env python3
"""Security-2 F1-F7 故障注入：备份+sha256 -> 注入 -> 对应测试红 -> 恢复 -> sha 一致 -> 复跑绿。
输出日志写入本目录；任何失败仍恢复原文件。"""
import hashlib, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

REPO = Path("/Users/jason/Developer/Jasonmilk/helix-tentacle")
EVID = Path(__file__).resolve().parent
ENV = dict(os.environ)
ENV["PATH"] = "/opt/homebrew/Cellar/rustup/1.29.4/bin:" + ENV.get("PATH", "")
ENV["CARGO_NET_OFFLINE"] = "true"

def sha(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()

CASES = [
    ("F1", "关闭初始 host allowlist 校验（validate_url 跳过 check_url_parts）",
     "crates/tentacle-http/src/lib.rs",
     "cargo test -p tentacle-http controlled_validate_url_denies_non_allowlisted_and_credentials_before_connect",
     [("if let Some(policy) = &self.policy {\n            let host = parsed.host_str().unwrap_or(\"\");",
       "if false {\n            let policy = self.policy.as_ref().unwrap();\n            let host = parsed.host_str().unwrap_or(\"\");")]),
    ("F2", "关闭 redirect 同源校验（prev_origin != next_origin 短路）",
     "crates/tentacle-http/src/lib.rs",
     "cargo test -p tentacle-http controlled_client_rejects_cross_origin_redirect_per_hop",
     [("if prev_origin != next_origin {", "if false && prev_origin != next_origin {")]),
    ("F3", "关闭 DNS 解析结果过滤（filter_resolved_ips 允许所有地址）",
     "crates/tentacle-core/src/network.rs",
     "cargo test -p tentacle-core dns_filter_allows_public_for_allowed_host_and_blocks_private_rebinding",
     [("let permitted = is_public_ip(canonical) || (local_host && is_loopback_ip(canonical));",
       "let permitted = true; let _ = (canonical, local_host);")]),
    ("F4", "去掉 .no_proxy()（允许环境代理绕过）",
     "crates/tentacle-http/src/lib.rs",
     "cargo test -p tentacle-http controlled_client_reaches_explicit_ip_literal_and_ignores_env_proxy",
     [("        .no_proxy()\n", "")]),
    ("F5a", "关闭 WASM StoreLimits limiter（内存上限不生效）",
     "crates/tentacle-wasm/src/lib.rs",
     "cargo test -p tentacle-wasm --features runtime test_wasm_manifest_memory_limit_enforced_for_grow_and_initial_and_sandbox_reusable",
     [("            store.limiter(|state| &mut state.limiter);\n", "            // fault-injected: limiter disabled\n")]),
    ("F5b", "关闭 WASM preopen 根 symlink 拒绝（preopen 校验收窄）",
     "crates/tentacle-wasm/src/lib.rs",
     "cargo test -p tentacle-wasm --features runtime test_wasm_preopen_rejects_relative_parent_symlink_root_and_non_dir",
     [("if link_meta.file_type().is_symlink() {", "if false && link_meta.file_type().is_symlink() {")]),
    ("F6", "关闭 WASM CPU 资源命名映射（CpuTime 退回 Timeout）",
     "crates/tentacle-wasm/src/lib.rs",
     "cargo test -p tentacle-wasm --features runtime test_wasm_cpu_time_manifest_dominates_timeout_and_is_named",
     [("""DeadlineKind::CpuTime => {
                                match manifest.permissions.max_cpu_time_ms {
                                    Some(limit_ms) => cpu_limit_error(limit_ms),
                                    None => WasmError::Timeout,
                                }
                            }""", "DeadlineKind::CpuTime => WasmError::Timeout,")]),
    ("F7a", "关闭 JS 每任务内存限制（任务开始前回到无限制）",
     "crates/tentacle-js/src/lib.rs",
     "cargo test -p tentacle-js --features runtime test_js_manifest_memory_limit_enforced_named_and_reusable",
     [("""match task.memory_limit_bytes {
                            Some(bytes) if bytes > 0 => runtime.set_memory_limit(bytes),
                            _ => runtime.set_memory_limit(usize::MAX),
                        }""", """match task.memory_limit_bytes {
                            Some(_) => runtime.set_memory_limit(usize::MAX),
                            _ => runtime.set_memory_limit(usize::MAX),
                        }""")]),
    ("F7b", "关闭 JS CPU 资源命名映射（CPU 原因退回 Timeout）",
     "crates/tentacle-js/src/lib.rs",
     "cargo test -p tentacle-js --features runtime test_js_cpu_time_manifest_dominates_timeout_named_and_reusable",
     [("""CANCEL_REASON_CPU => match max_cpu_time_ms {
                                                Some(limit_ms) => {
                                                    let _ = result_tx.send(Err(JsError::ResourceLimit(
                                                        format!("resource_limit_exceeded[resource=cpu_time limit_ms={limit_ms}]"),
                                                    )));
                                                }
                                                None => {
                                                    let _ = result_tx.send(Err(JsError::Timeout));
                                                }
                                            },""", """CANCEL_REASON_CPU => { let _ = max_cpu_time_ms; let _ = result_tx.send(Err(JsError::Timeout)); },""")]),
]

def run(cmd: str, log: Path) -> int:
    with log.open("wb") as f:
        f.write(("$ " + cmd + "\n").encode())
        f.flush()
        p = subprocess.run(cmd, shell=True, cwd=REPO, env=ENV, stdout=f, stderr=subprocess.STDOUT)
    return p.returncode

def tail(log: Path, n=40) -> str:
    lines = log.read_text(errors="replace").splitlines()
    return "\n".join(lines[-n:])

only = set(sys.argv[1:])
summary = []
for cid, desc, rel, test_cmd, patches in CASES:
    if only and cid not in only:
        continue
    target = REPO / rel
    orig_sha = sha(target)
    backup_dir = Path(tempfile.mkdtemp(prefix=f"sec2-fault-{cid}-"))
    backup = backup_dir / target.name
    shutil.copy2(target, backup)
    summary.append(f"=== {cid}: {desc} ===")
    summary.append(f"file={rel} sha256_before={orig_sha}")
    try:
        text = target.read_text()
        for old, new in patches:
            if old not in text:
                raise RuntimeError(f"{cid}: anchor not found in {rel}: {old[:80]!r}")
            text = text.replace(old, new, 1)
        target.write_text(text)
        injected_sha = sha(target)
        summary.append(f"injected_sha256={injected_sha} changed={injected_sha != orig_sha}")
        red_log = EVID / f"fault-injection-{cid}-red.log"
        red_rc = run(test_cmd, red_log)
        summary.append(f"red_command={test_cmd}")
        summary.append(f"red_exit={red_rc} (expect non-zero)")
        red_text = red_log.read_text(errors="replace")
        m = re.search(r"test result: FAILED\..*", red_text)
        summary.append("red_result=" + (m.group(0) if m else "(no summary line)"))
        # 提取 panic 首行作为红灯证据
        panic_lines = [l for l in red_text.splitlines() if "panicked at" in l or "assertion" in l or l.startswith("---- ")]
        summary.append("red_evidence=" + " | ".join(panic_lines[:6]))
    finally:
        shutil.copy2(backup, target)
        os.utime(target, None)  # 确保 cargo 重新编译恢复后的源文件
        restore_sha = sha(target)
        summary.append(f"sha256_after_restore={restore_sha} match={restore_sha == orig_sha}")
        shutil.rmtree(backup_dir, ignore_errors=True)
    green_log = EVID / f"fault-injection-{cid}-green.log"
    green_rc = run(test_cmd, green_log)
    summary.append(f"green_exit={green_rc} (expect 0)")
    green_text = green_log.read_text(errors="replace")
    m2 = re.search(r"test result: ok\..*", green_text)
    summary.append("green_result=" + (m2.group(0) if m2 else "(no summary line)"))
    if red_rc == 0 or restore_sha != orig_sha or green_rc != 0:
        print("\n".join(summary))
        sys.exit(1)
    summary.append("outcome=PASS (red then restored then green)")

out = EVID / ("fault-injection-summary.txt" if not only else f"fault-injection-summary-{'-'.join(sorted(only))}.txt")
out.write_text("\n".join(summary) + "\n")
print("\n".join(summary))
