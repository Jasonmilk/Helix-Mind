#!/usr/bin/env python3
"""doc-pointers —— 防止**文档指针腐烂**（2026-12-06）。

为什么需要它：一份补充文档最容易被读成"不存在"的方式不是被删，而是**指针指向已移动/已改名/已缩短的东西**。
人不会每次都回去点一遍，所以让机器点：

  ① 被 VISION.md 指向的文档必须**存在**（指针 → 目标）；
  ② 文中 `path:行` / `path:起-止` 形式的坐标必须**能解析**：文件在、行号在文件范围内。

**不做**：不判断内容对不对（那是评审的事）、不扫整仓（只扫指定文档及其引用的文档）。
rc：0 = 全部可解析；1 = 有不可解析的指针（逐条打印）；4 = 输入缺失（具名跳过，不当绿）。

用法：
  python3 tools/doc-pointers.py                 # 默认检查 VISION.md 与它指向的补充
  python3 tools/doc-pointers.py docs/A.md ...   # 指定文档
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SIBLINGS = ["helix-mind", "anaphase-helix", "phyt-DNA", "Cellrix", "Tuck"]

# `docs/xxx.md` / `crates/a/src/b.rs` 可能带 `:12` 或 `:12-34`
REF = re.compile(r"`([A-Za-z0-9_][A-Za-z0-9_./-]*\.(?:md|rs|py|sh|toml|json))(?:[：（(]?(?::)?(\d+)(?:-(\d+))?)?`")


def resolve(rel: str):
    """按四个根解析：本仓根 · 本仓 docs/ · 兄弟仓根 · 工作区根（`phyt-DNA/docs/x` 这种全路径）。"""
    ws = os.path.normpath(os.path.join(ROOT, ".."))
    cands = [os.path.join(ROOT, rel), os.path.join(ROOT, "docs", rel), os.path.join(ws, rel)]
    cands += [os.path.join(ws, repo, rel) for repo in SIBLINGS]
    for p in cands:
        if os.path.exists(os.path.normpath(p)):
            return os.path.normpath(p)
    return None


def check(doc: str):
    path = os.path.join(ROOT, doc)
    if not os.path.exists(path):
        return None, [], [], "缺输入: %s" % doc
    text = open(path, encoding="utf-8").read()
    missing, bad_line = [], []
    for m in REF.finditer(text):
        rel, lo, hi = m.group(1), m.group(2), m.group(3)
        target = resolve(rel)
        if target is None:
            missing.append(rel)
            continue
        if lo:
            n = sum(1 for _ in open(target, encoding="utf-8", errors="replace"))
            top = int(hi or lo)
            if int(lo) < 1 or top > n:
                bad_line.append("%s:%s-%s（文件仅 %d 行）" % (rel, lo, hi or lo, n))
    return path, missing, bad_line, None


def main(argv):
    docs = argv[1:] or ["docs/VISION.md", "docs/VISION-COLLOID.md", "docs/VISION-DETAILS.md"]
    rc = 0
    total_refs = 0
    for doc in docs:
        path, missing, bad_line, skip = check(doc)
        if skip:
            print("SKIP %s" % skip)
            rc = max(rc, 4) if rc == 0 else rc
            continue
        text = open(path, encoding="utf-8").read()
        total_refs += len(REF.findall(text))
        for m in missing:
            print("RED  %s → 目标不存在: %s" % (doc, m))
            rc = 1
        for b in bad_line:
            print("RED  %s → 行号越界: %s" % (doc, b))
            rc = 1
        print("  %-32s 指针=%d 缺失=%d 越界=%d" % (doc, len(REF.findall(text)), len(missing), len(bad_line)))
    print("合计指针引用=%d · rc=%d" % (total_refs, rc))
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv))
