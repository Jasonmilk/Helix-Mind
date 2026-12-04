#!/usr/bin/env python3
"""canon/ports.json  ↔  anaphase ecosystem/chain.json：两份机读事实源的**逐条比对**。

判什么、不判什么（写清楚，别让它变成装饰品）：
  · 判：**两份 JSON 里同名组件的 port 是否相等**（纯数据，可比、可红）。
  · 判：canon 自带规则的形式面 —— port 是整数、scheme 是已知值、组件名不重复。
  · **不判**：代码里的默认常量（那需要按语言解析源码，属启发式）。今天已知 `tuck` 的
    代码默认 8443 与两份 SSOT 的 60052 不同 —— 这一条**只作提示打印**，不进 rc。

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

    canon = {"components": {"a": {"port": 1, "protocol": "http"}, "b": {"port": 2, "protocol": "grpc"}}}
    ok = {"components": [{"name": "a", "port": 1}, {"name": "b", "port": 2}]}
    drift = {"components": [{"name": "a", "port": 1}, {"name": "b", "port": 999}]}
    missing_one = {"components": [{"name": "a", "port": 1}]}
    bad_scheme = {"components": {"a": {"port": 1, "protocol": "tcp"}, "b": {"port": 2, "protocol": "grpc"}}}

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

    if bad:
        print(f"\n★ 漂移 {len(bad)} 条：")
        for b in bad:
            print("   -", b)
        return 1
    print(f"\nOK: {len(rows)} 个组件的端口在两份机读源里一致；形式面（port/scheme/重名）无问题")
    return 0


if __name__ == "__main__":
    sys.exit(main())
