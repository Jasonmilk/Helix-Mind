#!/usr/bin/env python3
"""canon/ports.json  ↔  anaphase ecosystem/chain.json：两份机读事实源的**逐条比对**。

判什么、不判什么（写清楚，别让它变成装饰品）：
  · 判：**两份 JSON 里同名组件的 port 是否相等**（纯数据，可比、可红）。
  · 判：canon 自带规则的形式面 —— port 是整数、scheme 是已知值、组件名不重复。
  · **抽取并打印（不进 rc）**：各仓代码里的**默认端口常量**。方向是「代码 → canon」：
    运行时真发生的是代码默认值，canon 应当是它的投影，而不是与它平级的另一份事实。
    抽取是启发式的（按已知形态匹配），所以**先只读数**；等形态稳定、误报可控再谈接进 rc。

退出码（沿用本仓既有口径）：
  0 = 两份机读源一致
  1 = 有漂移（逐行具名）
  4 = 兄弟仓不在本环境 ⇒ **不可量**（UNMEASURABLE，不是绿）
"""
import argparse
import json
import os
import subprocess
import sys

KNOWN_SCHEMES = {"http", "grpc"}


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def selftest():
    """用临时夹具证明**判据会红**（CI 用这条；真比对在 CI 恒为 rc=4）。"""
    import tempfile

    def w(d, name, obj):
        p = os.path.join(d, name)
        with open(p, "w", encoding="utf-8") as f:
            json.dump(obj, f)
        return p

    # 夹具标 `planned`：自测只验**两份机读源的比对**与形式面；
    # 组件落地判据需要真实仓的同级目录，它的两个变异在 ECOSYSTEM §9 具名记录。
    canon = {"components": {
        "a": {"port": 1, "protocol": "http", "status": "planned"},
        "b": {"port": 2, "protocol": "grpc", "status": "planned"},
    }}
    ok = {"components": [{"name": "a", "port": 1}, {"name": "b", "port": 2}]}
    drift = {"components": [{"name": "a", "port": 1}, {"name": "b", "port": 999}]}
    missing_one = {"components": [{"name": "a", "port": 1}]}
    bad_scheme = {"components": {
        "a": {"port": 1, "protocol": "tcp", "status": "planned"},
        "b": {"port": 2, "protocol": "grpc", "status": "planned"},
    }}

    d = tempfile.mkdtemp(prefix="canon-selftest-")
    c = w(d, "canon.json", canon)
    bad = w(d, "canon-bad.json", bad_scheme)
    cases = [
        ("一致", c, w(d, "ok.json", ok), 0),
        ("端口漂移", c, w(d, "drift.json", drift), 1),
        ("组件少一个", c, w(d, "missing.json", missing_one), 1),
        ("scheme 非法", bad, w(d, "ok.json", ok), 1),
        ("兄弟仓缺失", c, os.path.join(d, "nope.json"), 4),
    ]
    red = []
    for label, cp, kp, want in cases:
        got = subprocess.run(
            [sys.executable, os.path.abspath(__file__), "--canon", cp, "--chain", kp],
            capture_output=True,
        ).returncode
        if got != want:
            red.append(f"{label}: 期望 rc={want} 实得 rc={got}")
            print(f"  FAIL {label}: 期望 rc={want} 实得 rc={got}")
    if red:
        return 1
    print("  PASS 自测：一致 0 / 漂移 1 / 少组件 1 / scheme 非法 1 / 缺兄弟 4")
    return 0



# ── 代码默认值抽取（**投影方向的读数**，不进 rc）──────────────────────────────
# 只认各仓**已知形态**，宁可漏也不要乱抓：
#   Rust 常量  `const DEFAULT_PORT: u16 = 60053;`
#   Rust 函数  `fn default_port() -> u16 { 8443 }`
#   clap 属性  `#[arg(long, default_value_t = 50051)]`
# Python     `"port": 60052`
CODE_PATTERNS = {
    "tuck": [("Tuck/crates/tuck-core/src/config.rs", r"fn default_port\(\) -> u16 \{\s*(\d+)")],
    "flowmodus-serve": [("FlowModus/flowmodus-rs/src/serve_cmd.rs", r"const DEFAULT_PORT: u16 = (\d+);")],
    "flowmodus-reason": [("FlowModus/flowmodus-rs/src/grpc_cmd.rs", r"const DEFAULT_GRPC_PORT: u16 = (\d+);")],
    # clap 属性在字段**上一行**：跨行匹配，别用单行模式（第一版就漏了）
    "tentacle": [("helix-tentacle/crates/tentacle/src/main.rs", r"default_value_t = (\d+)\)\]\s*\n\s*grpc_port")],
    # mind 的默认是 `host:port`：抽出 port 段（第一版拿整串比，误报「不同」）
    "mind": [("helix-mind/crates/helix-mind-core/src/config.rs", r'"(?:\d+\.\d+\.\d+\.\d+):(\d+)"')],
    "anaphase": [("anaphase-helix/src/config.rs", r"cap_http_port: (\d+),")],
}


def extract_code_defaults(root=".."):
    """返回 {component: [(相对路径, 抽到的值)]}；抽不到就给空列表（不猜）。"""
    import re
    out = {}
    for comp, pats in CODE_PATTERNS.items():
        found = []
        for rel, pat in pats:
            path = os.path.join(root, rel)
            if not os.path.exists(path):
                continue
            text = open(path, encoding="utf-8", errors="replace").read()
            m = re.search(pat, text)
            if m:
                found.append((rel, m.group(1)))
        out[comp] = found
    return out



# ── 组件级落地：**只对可证伪的部分判红，其余只报读数** ────────────────────────
# 为什么分两档（owner 2026-12-05：设限好，但容易故步自封；要平衡灵活/稳定）：
#   · 可证伪：`listener` 给了但**文件不存在**、或文件里**没有起监听的调用** ⇒ 这是事实错误，判红。
#   · 不可证伪：`listener` 没给 —— 可能只是"还没填坐标"，也可能是"真没实现"。
#     前者是分类问题，后者是缺功能；一律判红会让每个新组件都先撞一次墙（这就是故步自封）。
#     ⇒ 只在"端口在所有代码文件里都不出现"时才判红（那时"没实现"是可证伪的），否则只提示。
BIND_TOKENS = ("TcpListener::bind", "UnixListener::bind", "axum::serve", "Server::builder", "serve((", "UdpSocket::bind")
CODE_EXTS = (".rs", ".proto", ".py", ".ts", ".js")  # 不含 json/toml：配置里的端口不算实现
SKIP_DIRS = {"target", "node_modules", ".git", "docs", "fixtures", "data", "dist", "archive"}


def port_in_code(root, port, repos):
    needle = str(port)
    for repo in repos:
        base = os.path.join(root, repo)
        if not os.path.isdir(base):
            continue
        for dirpath, dirnames, filenames in os.walk(base):
            dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
            for fn in filenames:
                if not fn.endswith(CODE_EXTS):
                    continue
                try:
                    if needle in open(os.path.join(dirpath, fn), encoding="utf-8", errors="replace").read():
                        return True
                except OSError:
                    continue
    return False


def component_landing(root, canon_components, repos):
    """返回 (red, hints, live_ok, planned)。"""
    red, hints, live_ok, planned = [], [], [], []
    for name, spec in canon_components.items():
        if spec.get("status") == "planned":
            planned.append(name)
            continue
        rel = spec.get("listener")
        if not rel:
            if port_in_code(root, spec.get("port"), repos):
                hints.append(f"{name}：未填 listener 坐标（端口在代码里出现过 ⇒ 大概率已实现，请补坐标）")
            else:
                red.append(f"组件未落地：{name}（port {spec.get('port')}）—— 无 listener 坐标，且该端口在所有代码文件里都不出现")
            continue
        path = os.path.join(root, rel)
        if not os.path.exists(path):
            red.append(f"组件 listener 文件不存在：{name} → {rel}")
            continue
        text = open(path, encoding="utf-8", errors="replace").read()
        if not any(tok in text for tok in BIND_TOKENS):
            red.append(f"组件 listener 文件里找不到起监听的调用：{name} → {rel}")
            continue
        live_ok.append(name)
    return red, hints, live_ok, planned


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--canon", default="docs/helixECO/canon/ports.json")
    ap.add_argument("--chain", default="../anaphase-helix/ecosystem/chain.json")
    ap.add_argument("--verbose", action="store_true")
    ap.add_argument("--selftest", action="store_true", help="用临时夹具证明判据会红（CI 用）")
    a = ap.parse_args()

    if a.selftest:
        return selftest()

    if not os.path.exists(a.canon):
        print(f"★ 输入失效：canon 不存在（{a.canon}）—— 静默失败=伪证")
        return 3
    if not os.path.exists(a.chain):
        print(f"⚠ 兄弟仓不在本环境（{a.chain}）⇒ 两份机读源不可比：UNMEASURABLE，非绿非红")
        return 4

    print("  口径：① 两份机读源的**端口**逐条相等；② canon 形式面（port 整数 / protocol ∈ {http,grpc} / 不重名）")
    print("  不判：各仓代码里的默认常量（要读源码 ⇒ 启发式）；已知 tuck default_port=8443 与两份 SSOT 的 60052 不同")
    canon = load(a.canon)["components"]
    chain = {c["name"]: c for c in load(a.chain)["components"]}

    bad = []
    # ① canon 自身的形式面
    seen = set()
    for name, spec in canon.items():
        if name in seen:
            bad.append(f"canon 组件重名：{name}")
        seen.add(name)
        if not isinstance(spec.get("port"), int):
            bad.append(f"canon.{name}.port 不是整数：{spec.get('port')!r}")
        scheme = spec.get("protocol")
        if scheme not in KNOWN_SCHEMES:
            bad.append(f"canon.{name}.protocol 不在已知集合 {sorted(KNOWN_SCHEMES)}：{scheme!r}")

    # ② 两份机读源逐条比 port
    only_canon = sorted(set(canon) - set(chain))
    only_chain = sorted(set(chain) - set(canon))
    for name in only_canon:
        bad.append(f"只有 canon 有、chain.json 没有：{name}")
    for name in only_chain:
        bad.append(f"只有 chain.json 有、canon 没有：{name}")
    rows = []
    for name in sorted(set(canon) & set(chain)):
        cp = canon[name]["port"]
        kp = chain[name].get("port")
        ok = cp == kp
        rows.append((name, cp, kp, "一致" if ok else "**漂移**"))
        if not ok:
            bad.append(f"端口不一致：{name} canon={cp} chain={kp}")

    print("  组件            canon   chain   判读")
    for name, cp, kp, verdict in rows:
        print(f"  {name:15s} {cp:6} {kp:6}  {verdict}")

    if a.verbose:
        print("\n  提示（不进 rc）：代码默认常量与本表可能不同，例如 tuck 的 default_port=8443；")
        print("  那一类偏差要靠人读源码，本脚本不作判据。")

    # 投影方向读数：代码默认值 vs canon（只打印，不进 rc）
    defaults = extract_code_defaults("..")
    if defaults:
        print("\n  代码默认值（投影方向读数，不进 rc；抽不到 = 未量，不是「没有」）")
        for comp, hits in defaults.items():
            cport = canon.get(comp, {}).get("port")
            if not hits:
                print(f"    {comp:18s} canon={cport!s:6s} code=（未量）")
                continue
            for rel, val in hits:
                try:
                    agree = int(val) == cport
                except ValueError:
                    agree = str(val) == str(cport)
                mark = "一致" if agree else "**不同**"
                print(f"    {comp:18s} canon={cport!s:6s} code={val:6s} {mark}   ← {rel}")

    # 组件级落地（需要兄弟仓；单仓环境自动跳过 ⇒ 不伪装成绿）
    present = [r for r in ["anaphase-helix", "Tuck", "helix-mind", "FlowModus", "helix-tentacle"]
               if os.path.isdir(os.path.join("..", r))]
    if len(present) >= 3:
        landing_red, landing_hints, live_ok, planned = component_landing("..", canon, present)
        print(f"\n  组件落地：live {len(live_ok)} · planned {len(planned)}{'（' + '、'.join(planned) + '）' if planned else ''}")
        for h in landing_hints:
            print(f"  · 提示（不判红）：{h}")
        bad.extend(landing_red)
    else:
        print("\n  组件落地：兄弟仓不足 ⇒ 本项不可量（非绿）")

    if bad:
        print(f"\n★ 漂移 {len(bad)} 条：")
        for b in bad:
            print("   -", b)
        return 1
    print(f"\nOK: {len(rows)} 个组件的端口在两份机读源里一致；形式面（port/scheme/重名）无问题")
    return 0


if __name__ == "__main__":
    sys.exit(main())
