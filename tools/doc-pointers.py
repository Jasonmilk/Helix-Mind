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


def siblings_present() -> bool:
    """工作区里到底有没有兄弟仓（CI 只 checkout 本仓 ⇒ False）。

    为什么要问这句（2026-12-11 实测）：CI 里 `Cellrix/...` / `phyt-DNA/...` 这类指针**永远**解析不到
    ⇒ 本门在 CI 上**恒红**（run 776 / 777 都红在同一步）。恒红与"没测"同族：它守的不是对象，是环境。
    """
    ws = os.path.normpath(os.path.join(ROOT, ".."))
    return any(os.path.isdir(os.path.join(ws, r)) for r in SIBLINGS if r != "helix-mind")


def is_cross_repo(rel: str) -> bool:
    first = rel.split("/", 1)[0]
    return first in SIBLINGS and first != "helix-mind"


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
        # **返回值个数必须与正常路径一致**（2026-12-11 实测：这里少返一个 ⇒ 缺输入时不是 rc=4 而是
        # ValueError 崩栈，rc 变成 1 —— "输入缺失"被读成"文档腐烂"）。
        return None, [], [], "缺输入: %s" % doc, []
    text = open(path, encoding="utf-8").read()
    missing, bad_line, weak = [], [], []
    doc_repo = repo_root_of(path)
    have_siblings = siblings_present()
    for m in REF.finditer(text):
        rel, lo, hi = m.group(1), m.group(2), m.group(3)
        target = resolve(rel, doc_repo)
        if target is None:
            # **跨仓指针 + 兄弟仓不在场** ⇒ 不可量（具名），不是"文档腐烂"。
            # 兄弟仓在场时仍是 RED：判据一个方向也不松。
            if "/" in rel and is_cross_repo(rel) and not have_siblings:
                weak.append("(unmeasurable) " + rel)
                continue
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
    if "--selftest" in argv:
        return selftest()
    docs = [a for a in argv[1:] if not a.startswith("--")] or ["docs/VISION.md", "docs/VISION-COLLOID.md", "docs/VISION-DETAILS.md"]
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
        unmeasurable = [w for w in weak if w.startswith("(unmeasurable) ")]
        if unmeasurable:
            for w in unmeasurable:
                print("UNMEASURABLE %s → 兄弟仓不在场，无法解析: %s" % (doc, w[len("(unmeasurable) "):]))
            if rc == 0:
                rc = 4
        for m in missing:
            print("RED  %s → 目标不存在: %s" % (doc, m))
            rc = 1
        for b in bad_line:
            print("RED  %s → 行号越界: %s" % (doc, b))
            rc = 1
        print("  %-32s 指针=%d 缺失=%d 越界=%d WEAK(裸文件名)=%d" % (doc, len(REF.findall(text)), len(missing), len(bad_line), len(weak)))
    print("合计指针引用=%d · rc=%d" % (total_refs, rc))
    return rc


def selftest() -> int:
    """**变异自证**（2026-12-11）：同一个坏指针，在两种工作区形态下必须得到两种结论。

    - 兄弟仓不在场（CI 形态）⇒ 跨仓指针 rc=4（不可量，不假红）；
    - 兄弟仓在场（本地形态）⇒ 同一个指针 rc=1（真红，判据不松）。

    做法：临时建两套工作区，复制本脚本与一份带坏指针的 VISION.md，跑一遍看 rc。
    """
    import shutil
    import subprocess
    import tempfile

    bad = "`Cellrix/no_such_file_xyz.rs`"
    ok = 0
    with tempfile.TemporaryDirectory() as td:
        for with_siblings in (False, True):
            ws = os.path.join(td, "ws_with" if with_siblings else "ws_without")
            hm = os.path.join(ws, "helix-mind")
            os.makedirs(os.path.join(hm, "docs"))
            os.makedirs(os.path.join(hm, "tools"))
            shutil.copy(os.path.abspath(__file__), os.path.join(hm, "tools", "doc-pointers.py"))
            with open(os.path.join(hm, "docs", "VISION.md"), "w", encoding="utf-8") as f:
                f.write("# 自证\n\n指针 %s\n" % bad)
            if with_siblings:
                os.makedirs(os.path.join(ws, "Cellrix"))
            r = subprocess.run([sys.executable, os.path.join(hm, "tools", "doc-pointers.py")],
                               capture_output=True, text=True)
            want = 1 if with_siblings else 4
            tag = "有兄弟仓" if with_siblings else "无兄弟仓"
            print("  %s ⇒ rc=%d（期望 %d）" % (tag, r.returncode, want))
            if r.returncode != want:
                print(r.stdout)
                print(r.stderr)
                return 1
            ok += 1
    print("selftest: %d/2 形态符合预期" % ok)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
