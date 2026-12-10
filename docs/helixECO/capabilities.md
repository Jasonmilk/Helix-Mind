# 能力索引 · 撞墙信号 → 该想起什么（2026-12-10 起）

**为什么有这张表**：通用能力最常见的失败不是"不够通用"，而是**落盘后无人问津**——
不可见（不知道有）· 不可消费（知道但不会用）· 不在时刻出现（会用的但想不起来）。
所以每个能力在这里登记的是**"什么情况下你应该想起它"**，不是"它能干什么"。

**用法**：撞墙时先查左列（信号），再看右列（能力 + 入口）。
判据：**查不到 ⇒ 说明这个缺口还没能力，应登记而不是硬凑**。

| 撞墙信号（撞到什么） | 该想起的能力 | 入口 | 地位 |
|---|---|---|---|
| 端到端断言里出现**中文/文案**搜索 | 只读机器可辨标记（ASCII 标记或终端模拟器还原） | `Cellrix/cli/tests/no_cjk_grep_in_terminal_assertions.rs` | **暂存**（源归仪器仓权威卷；phyt 可提交后整节迁出，见 `phyt-principle-g.pending.md`） |
| 怀疑"到底在跑夹具还是真链" | 让**生产者自报身份**，状态栏读标记 | `Cellrix` 状态栏 `[src:live]` / `[src:fixture]` | 通用（模式可复用到任何双源） |
| 声明了却没人接（按钮/键/字段） | 声明面 ⊆ 消费面 的机器检查 | `anaphase tests/declared_actions_have_handlers.rs` · `metrics_are_read_or_named.rs` | 通用（模式可复用） |
| 两侧枚举/类型表不一致 | 核心类型集一致性 + 未知类型降级 | `Cellrix` ↔ `anaphase` `NodeType`；`#[serde(other)]` 兜底 | 通用 |
| 跳过/隐藏/消失没被计数 | 每个"没做"都要有计数器，且上屏 | `[nodes:hidden N]` · `[nodes:+a -b]` · `[layout:N unbound]` | 通用 |
| 一次改多仓、忘了各仓怎么调 | 编排脚本（不复制判据） | `helix-mind/tools/gates.sh` | 通用 |
| 文档引用的路径/行号腐烂 | 指针检查器 | `helix-mind/tools/doc-pointers.py` | 通用 |
| 量具可疑（残影/空屏/怪异渲染） | 先换用**被测系统认可的**仪器，再判产品 | `Cellrix/transport::pty`（不要手搓 pty） | 通用 |
| 记录读起来比实际更好 | 更正写在 commit message 里，不改旧记录 | 见 `helix-mind/docs/helixECO/observations/2026-12-10/instrument-lies.md` | 纪律 |

## 项目内副本的规则（防第二事实源）

项目内允许存在**投影**，但必须带指针，且**删掉指针还能独立工作 ⇒ 它已经变成第二事实源**（红）。

形如：

```
// 通用规则见 helix-mind/docs/helixECO/capabilities.md（第 N 行信号）；
// 本项目只维护"哪些文件适用"的配置，逻辑不在本仓复制。
```
