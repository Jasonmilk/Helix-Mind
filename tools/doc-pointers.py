#!/usr/bin/env python3
"""doc-pointers —— 防止**文档指针腐烂**（2026-12-06）。

为什么需要它：一份补充文档最容易被读成"不存在"的方式不是被删，而是**指针指向已移动/已改名/已缩短的东西**。
人不会每次都回去点一遍，所以让机器点：

  ① 被 VISION.md 指向的文档必须**存在**（指针 → 目标）；
  ② 文中 `path:行` / `path:起-止` 形式的坐标必须**能解析**：文件在、行号在文件范围内。

**不做**：不判断内容对不对（那是评审的事）、不扫整仓（只扫指定文档及其引用的文档）。

**WEAK 分级**：`xxx.rs` 这种**裸文件名**（不含目录）无法唯一定位，只报数不判红——
"门只判可证伪的部分"；但一个裸名会掩盖"它到底指哪个仓的那份"，所以要看得见这个数。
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


def resolve(rel: str, doc_repo: str = ROOT):
    """解析顺序：**文档自己所在的仓**根 → 它的 `docs/` → 工具所在仓（同仓引用）→ 工作区根。

    为什么"文档自己所在仓"必须排第一（2026-12-06 实测）：检查 `Cellrix/docs/PLAN.md` 时，
    `docs/PLAN.md` 曾先被解析到**helix-mind** 的同名文件（105 行），于是 `docs/PLAN.md:138`
    被判"行号越界"——**跨仓同名文件造成的假红**，不是文档错。
    """
    ws = os.path.normpath(os.path.join(ROOT, ".."))
    cands = [os.path.join(doc_repo, rel), os.path.join(doc_repo, "docs", rel),
             os.path.join(ROOT, rel), os.path.join(ROOT, "docs", rel), os.path.join(ws, rel)]
    cands += [os.path.join(ws, repo, rel) for repo in SIBLINGS]
    for p in cands:
        if os.path.exists(os.path.normpath(p)):
            return os.path.normpath(p)
    return None


def repo_root_of(path: str) -> str:
    """文档所属仓根：向上找**含 `docs/` 目录**的那一级（没有就退回工具仓）。"""
    d = os.path.dirname(os.path.abspath(path))
    for _ in range(6):
        if os.path.isdir(os.path.join(d, "docs")) or os.path.isdir(os.path.join(d, ".git")):
            return d
        nd = os.path.dirname(d)
        if nd == d:
            break
        d = nd
    return ROOT


def locate(doc: str):
    """文档路径：本仓相对 → 工作区相对（`Cellrix/docs/x.md` 也可）。"""
    for cand in (os.path.join(ROOT, doc), os.path.join(ROOT, "..", doc)):
        if os.path.exists(os.path.normpath(cand)):
            return os.path.normpath(cand)
    return None


def check(doc: str):
    path = locate(doc)
    if path is None:
        return None, [], [], "缺输入: %s" % doc
    text = open(path, encoding="utf-8").read()
    missing, bad_line, weak = [], [], []
    doc_repo = repo_root_of(path)
    for m in REF.finditer(text):
        rel, lo, hi = m.group(1), m.group(2), m.group(3)
        target = resolve(rel, doc_repo)
        if target is None:
            # 裸文件名（无目录）无法唯一定位 ⇒ 记为 WEAK：**报数不判红**（本季"门只判可证伪的部分"）
            (missing if "/" in rel else weak).append(rel)
            continue
        if lo:
            n = sum(1 for _ in open(target, encoding="utf-8", errors="replace"))
            top = int(hi or lo)
            if int(lo) < 1 or top > n:
                bad_line.append("%s:%s-%s（文件仅 %d 行）" % (rel, lo, hi or lo, n))
    return path, missing, bad_line, None, weak


def main(argv):
    docs = argv[1:] or ["docs/VISION.md", "docs/VISION-COLLOID.md", "docs/VISION-DETAILS.md"]
    rc = 0
    total_refs = 0
    for doc in docs:
        path, missing, bad_line, skip, weak = check(doc)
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
        print("  %-32s 指针=%d 缺失=%d 越界=%d WEAK(裸文件名)=%d" % (doc, len(REF.findall(text)), len(missing), len(bad_line), len(weak)))
    print("合计指针引用=%d · rc=%d" % (total_refs, rc))
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv))
