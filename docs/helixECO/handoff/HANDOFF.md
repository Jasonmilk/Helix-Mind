# HANDOFF · 入口（**指针，不是容器**；行数现量、不写死 —— 对齐 RNA.md §三 的 INDEX 段）

> **一句话入口**：*"按 `RNA.md` 的四段漏斗走一遍"* —— 它加载什么，由**当前任务**决定，不由本文件决定。
> **为什么不在这里堆内容**（人类 2026-10-09 的裁定：*"应该按需获取、按需加载，而不是一上来就那么上头；
> 这不优雅，也不够极致复用"*）：本文件曾有五节，其中**四节与既有源重复**（见下表）。
> **⇒ 重复的清单会漂，而且会把注意力一次打满。** 本文件只留**不可导出**的那一点。

## 状态是**导出的**，不是**存的**（物理事实优先：能量出来的不存）

```bash
# ① 现在在哪 —— 量出来，不抄在本文件里（抄了就会腐）
for r in anaphase-helix helix-mind Cellrix FlowModus Tuck; do printf '%-16s %s\n' "$r" "$(git -C $r rev-parse --short HEAD)"; done
git -C phyt-DNA rev-parse --short HEAD

# ② 等你 —— 唯一真源：../register/KNOWN_ISSUES.md 的「为什么还没修」列里标【待裁决】的行
grep -n '待裁决' helix-mind/docs/helixECO/register/KNOWN_ISSUES.md

# ③ 已有什么（别重复发明）—— ①引擎生成的闸门清单 ②【判据与决定的正文】在各仓 docs/decisions/ ③【诊断法】docs/helixECO/canon/DIAGNOSIS-METHODS.md
#    （anaphase 最新两条：ADR-0050 快照 golden 与判据诚实 · ADR-0051 被 drop 的 shutdown 发送端；索引见各仓 docs/decisions/README.md）
cd phyt-DNA && bash tools/validate.sh --index

# ④ 怎么验 —— 三条命令见 phyt-DNA/RNA.md 的招牌块（probe-all · --index · ci-local）
```

## **唯一**留在这里的（不可导出）：下一件 = 分批计划

> 人类 2026-10-09：*"一次性发现这么多问题，别急！修不怕，就怕修完这边、那边坏了！
> 需要做好计划！一步一步向确定性迈进！"*
> **⇒ 排序原则：先做【只加判据/测试】（零行为风险），再做【注释/清理】，最后才【改行为】。**
> **⇒ 铁律：每一批做完 → 跑全部自证 → 才进下一批。**（自证入口：phyt-DNA `ci-local.sh` · Cellrix `run_all.js` · Tuck `verify.sh`）

| 批 | 内容 | 类型 | 风险 | 判据（能红） |
|---|---|---|---|---|
| **1** | **K22 的"危险动作形状"判据**（`rm -rf` / force push / **权威卷路径** ⇒ pre 时刻拦，因为实测它对危险是 fail-open） | 只加判据 | **零行为风险** | 喂 `rm -rf` ⇒ 必须 exit 2 |
| **1** | **G6-②**：`examples/fixtures/inject.sh` 加一次行使 · **G6-③**：`appeals` 账加守卫 | 只加判据/测试 | 零 | 回归判据各一条 |
| | ✅ **G6-② 已完成（2026-10-27）**：`tools/ci-local.sh` 新增 **step 5b**（真跑示范 + 判行数**越过** ADR 自己写的阈值，不写死 150）｜收据：正样本 `OK (真跑一次：151 行注入 ⇒ 1 → 152 行 > 阈值 150)` · 注入①`seq 1 151→100` ⇒ `★ RED …未越过阈值 150` · 注入②示范改回写死路径 ⇒ `★ RED 示范没用「${F}」` · 注入③文件不存在 ⇒ `★ RED 示范文件不存在` ｜步数 11 → **12** |
| | ✅ **G6-③ 本就存在（2026-10-27 核实）**：`phyt-DNA/decisions/ADR-20261009-appeals-must-be-parseable.md`（`hard: true` · `probe: yes` · `--index` = `yes \| yes`）｜单门 probe 三形实测全绿（基线綠 / 注入后 `RED — 检出: 申诉账不可解析…第 1 行不是合法 JSON` / 反例守住）⇒ 无需新建 |
| **1** | **K18**：ci144 `vendored` 一致性判据（不作重构） | 只加判据 | 零 | 改一处字段 ⇒ 必红 |
| | ✅ **K18 已完成（2026-10-27）**：新判据 `anaphase-helix/tests/ci144_vendored_consistency.rs`（逐行状态机抽 `pub struct`/`pub enum` 形状，逐个与 `Cellrix/protocol/src` 对齐；**顺序敏感**——MessagePack 里 struct 按声明序编数组）｜四格收据：一致 ⇒ `CONSISTENT: 14 个类型逐字段一致` rc=0 · 上游多一字段 ⇒ rc=101 `CapabilityManifest：成员不同 … 只在上游: ["color_tag"]` · 上游互挨两个字段次序 ⇒ rc=101 `成员相同但【顺序】不同 … 顺序也是契约` · 上游不可得 ⇒ `NEEDS-INPUT` + pass，`CELLRIX_REQUIRED=1` ⇒ 具名红 |
| **2** | **K20 低成本半**：`pipeline::run()` 加一行指向活路径的注释 · **K21**：Tuck 存量 clippy 清理 | 注释/清理 | 低 | 注释不等于判据 ⇒ **K21 要真删才红** |
| | ✅ **K20 低成本半 本就存在（2026-10-27 核实）**：`anaphase-helix/src/pipeline/mod.rs:376-388` 的注释块（2026-10-09 写）已指向活路径，且**只写符号名不写行号**（防自己先腐）｜锚点实测仍有效：`fn execute_structured` 1 · `fn arm_reflection` 1 · `HelixState::Reflection` 13 · `self.arm_reflection()` 2（`grep -rn … src/ tests/` 计数）⇒ 无需新写，只补收据。
| | ✅ **K21 已完成（2026-10-27，`Tuck:71feaec`）**：`cargo clippy --all-targets --all-features` 诊断站点 **27 → 0**（rc=0），16 个文件全是等价变换；**真删**而不是 allow 掉 | 收据：改前 27 站点 / 改后 0 ｜ 回归 `cargo test --all-features --no-fail-fast` ⇒ passed=431 failed=0 ignored=8（13 suite），**与 git stash 取的基线逐数相同** ｜ `bash tools/verify.sh` ⇒ rc=0「全绿（clippy 存量警告 0 条）」｜唯一非纯风格的一条：`file_store::save()` 的 MutexGuard 原本跨 `.await`（已收进块作用域）
| **3** | **K16 给「做」装门**（M1 Tuck 端点 → M2 装配观察态 → M3 翻转 → M4 判据） | **改行为** | **高** | 见 `../observations/2026-10-09/D8-PLAN.md`（M2/M3 必须分开；反证=停 Tuck 必须具名拒绝） |
| **3** | **K17 并发**：`build_agent` 可复用部分按需缓存 · 无界→有界+背压 · 并发上限具名 | **改行为** | 中 | 并发 N ⇒ 见"上限生效"的**具名**证据 |
| **4** | **K19**：`verdict` / `GateVerdict` 改名 | 重构 | 中 | 纯改名 ⇒ 全量自证必须仍绿 |

**❌ 别做的事**：不要为了"顺手"把批 1 与批 3 合并 —— **那正是"修完这边、那边坏了"的来源**。
**❌ 不新建状态文件**：②③④ 都现量（见上）；**加闸门/判据前先跑 `bash tools/validate.sh --index`**。
**下一件（2026-12-01）**：**M7 条件 4 按 `CONVERGENCE:123` 已破**（两个新入口：`Cellrix:0ada460` 的 `audit` 子命令、`Tuck:ae89b10` 的 `/v1/security/gate` 补挂）；**处置已定：按 A 继续**（不回退 `0ada460`/`ae89b10`、不平反、不放宽禁令 2、`center/` 原文不动），A/B/C 不作待裁项。**条件 3 结构事实**：**自指成立**（展示层在 M7 未开前不得动；`protocol/src` 对 `slice_of`/`lineage_path` 均 0 命中，另解不成立）。界面仍按 M7 挂起（1 未验收 + 3 自指/无载体 + 4 已破）；条件 2 已重写（悬空父 = 0，现量 668/184/0）；M3 两轴：闸门有效性绿、数据健康具名（取号撞号）；I4 缺生产入口、I5 无调用方 ⇒ `UNMEASURABLE`；SA-core 三层已对齐，真库扩散可见性 `UNMEASURABLE`。

**更新规则**：只有本节的"下一件/批次"需要人写；其余三节每次现量（量出来的不会腐）。

### 现量（2026-11-18，不改上面的批次表，只补读数）

> 上面那张批次表写于 2026-10-27。**本节只报"现在量到的状态"**，不重写"下一件"（那是人写的）。

| 项 | 现在量到 | 证据（可复跑） |
|---|---|---|
| **K22** 危险动作形状判据 | **判据已实现且真跑绿；部署面未安装**（两者要分开说） | 判据：`phyt-DNA/examples/claude-code/hooks/pretooluse-gate.sh` + `hook_test.sh` ⇒ 本轮实跑 **9 passed / 0 failed**（含「`rm -rf` 形状 ⇒ exit=2」「写 `DNA.md` 权威卷 ⇒ exit=2」「`--force-with-lease` ⇒ 放行」）；但 `grep pretooluse tools/hooks/pre-commit` = **0**，生态各仓也**没有** `.claude/` ⇒ `d-dangerous-gate-never-installed` 仍成立，缺的是**安装**不是判据 |
| **K16** 给「做」装门 | **已装（观察态可翻）** | `anaphase-helix/src/main.rs:1080-1090`：`gate_url(...)` → `pipeline.with_security_gate(Some(HttpSecurityGate…))`；K-133 的"门只在 crate 里"已不再成立 |
| **K17** 并发上限/背压 | **未做** | `grep -rn 'Semaphore\|max_concurrent' anaphase-helix/src` ⇒ 0；流式路径用的是 `UnboundedSender`（`adapters/http_reasoning.rs:154`） |
| **K19** `GateVerdict` 改名 | **已无该符号；现存类型叫 `Verdict`** | `grep -rn 'GateVerdict' Tuck/crates` ⇒ **0**；`tuck-gateway/src/matrix.rs:138 pub struct Verdict` ⇒ 改名事实上已完成（或该符号从未以该名落地）⇒ 本条可视为结项，不单开一轮 |

**2026-11-20 增量（现量，不改上面的批次表）**

| 项 | 现在量到 | 证据（可复跑） |
|---|---|---|
| **AG-UI 章 B 第一步** | **已落地**（投影只产官方声明过的键） | `anaphase-helix 5d71a05`（fix_window cap=24 · k_id=C-083；坑先记于 `17066c0`）· 官方副本校验 tool 轮 8/8 / rail 轮 5/5（量具 `Cellrix/tools/agui_conformance.js` · schema sha256_16=4b5c93226838a0e7） |
| **D2 数据源 / K-134** | **已裁并落地**：D2 读官方副本；agui-1.0-min 改性质不再当基准 | `Cellrix 6d91208`（schema f338f74f→94ac7396 · d1_d2 f28408b5→eb9e2508）· `DEBTS` 行 106 历史 + 行 123 改判记录 |
| **UNCOVERED 清单** | **未从 `$defs` 生成**：缺 SUBAGENT_* 3 类 · 相对 schema 多 META_EVENT 1 类 | 账上三态 8 / 23 / 1（`execution-queue` 行 3982 复盘节）· `d-uncovered-list-drift-vs-official` 待裁 |
| **B1 累计** | **28 笔**（a..z + aa + ab），全部带改前/改后与反样本 | `execution-queue` 各节行号 |
| **goal** | **paused**（N=2 自停，未标 complete） | 最近两轮见 `execution-queue` 尾部 C 轮次节 |

**顺带两个读数（与上表相关，供判断顺序）**：
```
· 本文件已 50 行，超过它自己写的「≤40 行」——超标是事实，不是待办（压缩会删掉不可导出的那节）
· 当前真链路已跑通到 verdict=Met（真工具 calc）：见 observations/2026-11-18/first-green-cycle.md
```
