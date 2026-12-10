# 量具失真三连（2026-12-10）

三次都在**同一族**：把测量工具的问题读成被检物的缺陷。记下来，因为它比任何单个修复都更会复发。

| # | 现象 | 真因 | 现在的结构约束 |
|---|---|---|---|
| 1 | 屏幕"残影"当渲染缺陷 | pyte 未 resize | 用仓内 `transport::pty`（尺寸在 exec 前写入 slave） |
| 2 | "账本不可写" | `PHYT_LEDGER` 指成**文件**（且 `/tmp` 会被清） | `helix-mind/tools/gates.sh`：先 `mkdir -p`，注释写明必须是目录 |
| 3 | "账本面板没上屏"（追了两轮布局与渲染） | 用 `out.contains("账本")` 查**真终端字节流**；ratatui 逐格发光标移动 ⇒ 两字之间隔着转义序列 | `Cellrix/cli/tests/no_cjk_grep_in_terminal_assertions.rs`：pty 用例**禁** CJK 字面搜索，改读 ASCII 标记（`[src:live]` / `[nodes:hidden N]`） |

## 判据的形状（可复用）

- **端到端断言只读"机器可辨的标记"**，不读人类可读的文案：文案会被折行、被裁切、被光标移动切开；标记不会。
- **门必须不误伤**：CJK 搜索只在**驱动真终端**的文件里禁；`Command` 的 stdout 是行文本，不在此列。
  门一误伤就没人守（比没有门更坏）。

## 反哺 phyt 的开口（已落账于临时账本，待园丁答复）

这条属**通用仪器纪律**还是**单仓约定**？若是前者，phyt 应有一个跨仓检测器（扫 pty 用例里的 CJK 搜索），
否则每个宿主都要各自长一遍。

```
PHYT_LEDGER=<目录> bash tools/validate.sh --ask topic=GROWTH.md#instrument-lies \
  reason="…三次量具失真…" sunset=2026-12-24 signer=@human \
  compensation="按名目默认继续（各宿主自行加判据）" recovery="bash tools/validate.sh --ask-list"
```

**当前状态**：命令在**临时账本**上验证可用（`问句已落账 … 日落 2026-12-24`）；
**未写入仓内账本**——phyt 的 pre-commit 因 3b/3c 存量红而拒绝提交（"红不许溜出本机"）。这是设计，不是障碍。
