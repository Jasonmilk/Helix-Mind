# 能力索引 · 撞墙信号 → 该想起什么（2026-12-10 起）

**为什么有这张表**：通用能力最常见的失败不是"不够通用"，而是**落盘后无人问津**——
不可见（不知道有）· 不可消费（知道但不会用）· 不在时刻出现（会用的但想不起来）。
所以每个能力在这里登记的是**"什么情况下你应该想起它"**，不是"它能干什么"。

**用法**：撞墙时先查左列（信号），再看右列（能力 + 入口）。
判据：**查不到 ⇒ 说明这个缺口还没能力，应登记而不是硬凑**。

| 撞墙信号（撞到什么） | 该想起的能力 | 入口 | 地位 |
|---|---|---|---|
| 要管理整个生态推进 / 不知道当前「下一件」/ 谁改了要重看 | 生态办公室入口（三行现量 + 按 triggers 取卷；不存状态） | `helix-mind/docs/helixECO/handoff/HANDOFF.md` · `helix-mind/docs/helixECO/ECOSYSTEM.md` · `helix-mind/governance/triggers.toml` | 试点（host-local；指针 + 投影） |
| 端到端断言里出现**中文/文案**搜索 | 只读机器可辨标记（ASCII 标记或终端模拟器还原） | `Cellrix/cli/tests/no_cjk_grep_in_terminal_assertions.rs` | **暂存**（源归仪器仓权威卷；phyt 可提交后整节迁出，见 `phyt-principle-g.pending.md`） |
| 怀疑"到底在跑夹具还是真链" | 让**生产者自报身份**，状态栏读标记 | `Cellrix` 状态栏 `[src:live]` / `[src:fixture]` | 通用（模式可复用到任何双源） |
| 声明了却没人接（按钮/键/字段） | 声明面 ⊆ 消费面 的机器检查 | `anaphase tests/declared_actions_have_handlers.rs` · `metrics_are_read_or_named.rs` | 通用（模式可复用） |
| 两侧枚举/类型表不一致 | 核心类型集一致性 + 未知类型降级 | `Cellrix` ↔ `anaphase` `NodeType`；`#[serde(other)]` 兜底 | 通用 |
| 跳过/隐藏/消失没被计数 | 每个"没做"都要有计数器，且上屏 | `[nodes:hidden N]` · `[nodes:+a -b]` · `[layout:N unbound]` | 通用 |
| 一次改多仓、忘了各仓怎么调 | 编排脚本（不复制判据） | `helix-mind/tools/gates.sh` | 通用 |
| 文档引用的路径/行号腐烂 | 指针检查器 | `helix-mind/tools/doc-pointers.py` | 通用 |
| 量具可疑（残影/空屏/怪异渲染） | 先换用**被测系统认可的**仪器，再判产品 | `Cellrix/transport::pty`（不要手搓 pty） | 通用 |
| 改了兄弟包的二进制，跑测试却发现**变异不红** | 子进程二进制**过期**要先重编（`cargo test -p A` 不重建 B） | `Cellrix/cli/tests/common/mod.rs`（`fresh_binary`） | 通用（本季四次踩同一坑） |
| 本机绿、**CI 红**（且输出来自依赖/环境） | 判据的**口径**先按平台/依赖过滤，再判代码 | `Cellrix/tools/warnings_gate.py`（只判本仓 `compiler-message`） | 通用（"环境差异"不得读成"代码退化"） |
| 要验桥的**退化路径**，但没有真链 | 起一个**假上游**（标准库 TCP + 脚本化响应），读事件流而不是屏幕 | `Cellrix/live-agent/tests/degraded_upstream_escalates.rs` · `upstream_shape_is_not_unreachability.rs` | 通用（模式可复用到任何"上游不可达"分支） |
| 要决定"要不要做增量重画/虚拟化"，却没有**每帧成本** | 先量成本曲线（按消息数/形态两维），再决定做不做 | `Cellrix/ui/tests/assembly_cost_reading.rs`（`--ignored`） | 通用（"没有负载证据"→"有读数"） |
| 一条断言**时好时坏**（慢机器必红） | 固定等待窗口换成**条件驱动 + 上限**，失败时打印"等了多久" | `Cellrix/transport/tests/p3_real_tui.rs`（`read_until`） | 通用（假红 = 仪器故障） |
| 记录读起来比实际更好 | 更正写在 commit message 里，不改旧记录 | 见 `helix-mind/docs/helixECO/observations/2026-12-10/instrument-lies.md` | 纪律 |

## 项目内副本的规则（防第二事实源）

项目内允许存在**投影**，但必须带指针，且**删掉指针还能独立工作 ⇒ 它已经变成第二事实源**（红）。

形如：

```
// 通用规则见 helix-mind/docs/helixECO/capabilities.md（第 N 行信号）；
// 本项目只维护"哪些文件适用"的配置，逻辑不在本仓复制。
```
