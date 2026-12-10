#!/usr/bin/env python3
"""能力索引自检：`docs/helixECO/capabilities.md` 里每条"入口"路径必须存在。

为什么：原则 G（VISION.md 文末）说"通用能力必须可见、可消费、在需要的时刻出现"；
索引是"刚好出现"的实现机制。**索引自己腐烂 = 机制失效且无人察觉**——
所以它需要一条和 `doc-pointers.py` 同族的检查，而不是靠人读。

判据（两向）：
  · 路径不存在 ⇒ 红（索引在指空气）；
  · 索引文件缺失/无表格行 ⇒ 红（"没检查"不得读成"通过"）。

用法：python3 tools/capability-index-check.py [--root <仓根>]
退出码：0 全绿 · 1 有红
"""
import re
import sys
from pathlib import Path

INDEX = "docs/helixECO/capabilities.md"
# 反引号里的"看起来像路径"的片段：a/b/c.rs · a/b.py · 目录/文件
PATHISH = re.compile(r"`([A-Za-z0-9_.\-]+(?:/[A-Za-z0-9_.\-]+)+(?:\.(?:rs|py|js|sh|md|toml))?)`")


def main() -> int:
    root = Path(sys.argv[sys.argv.index("--root") + 1]) if "--root" in sys.argv else Path.cwd()
    target = root / INDEX
    if not target.exists():
        print(f"RED  索引文件不存在: {INDEX}")
        return 1
    text = target.read_text(encoding="utf-8")
    rows = [ln for ln in text.splitlines() if ln.startswith("|") and "`" in ln]
    if not rows:
        print(f"RED  {INDEX} 里没有登记行（没检查不得读成通过）")
        return 1
    def exists(p: str) -> bool:
        """三处解析：本仓 · 生态根（兄弟仓） · 带本仓名前缀时剥掉再试。"""
        cands = [root / p, root.parent / p, root / p.split("/", 1)[1] if "/" in p else root / p]
        if p.startswith(root.name + "/"):
            cands.append(root / p.split("/", 1)[1])
        return any(c.exists() for c in cands)

    missing = []
    for ln in rows:
        for m in PATHISH.finditer(ln):
            p = m.group(1)
            if not exists(p):
                missing.append(p)
    if missing:
        for p in sorted(set(missing)):
            print(f"RED  {INDEX} → 目标不存在: {p}")
        print(f"合计登记行={len(rows)} 缺失={len(set(missing))}")
        return 1
    print(f"索引检查: 登记行={len(rows)} 缺失=0 · rc=0")
    return 0


if __name__ == "__main__":
    sys.exit(main())
