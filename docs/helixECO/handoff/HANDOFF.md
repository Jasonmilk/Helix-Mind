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
#    ★ 交互面（TUI/WebUI）的**预案**不在本文件：`Cellrix/docs/PLAN-interactive-surface.md`
#      （owner 五条定位 · 六个槽位 S1–S6 · P0–P3 优先级 · CI-144 持帧附录；**是预案不是决定**，未验项逐条标注）
#    ★ YB 的《归属切割提案》**审查结论**在 `Cellrix/docs/REVIEW-ownership-cut-2026-12-05.md`
#      （§9 为 v2 更正：**被审对象版本未记 —— 缺口已具名**；撤回"跳号"与"intent seq 连续"两条；
#       真机制改为"违反 max+1 ⇒ period#seq 身份歧义"；接受第四档「视图层不发起 append」）；提案原件未入仓。
#    ★ **判据索引**（指针级：格 → 判据名 → 文件；不含期望值、不进 rc）在
#      `Cellrix/docs/PLAN-interactive-surface.md` 附录 C —— 加新门之前先查"是不是已有"。
#    ★ Mind 的**技术细节补充**（三层分轴 · 原拓扑与可停用验证 · 经历会话卡片 · 时间戳与 DAG）在
#      `docs/VISION-DETAILS.md`，`docs/VISION.md` 顶部有指针；本文件只指路，不复述。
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

**下一件（2027-01-02）**：R4 默认切换收口——当前路线与阶段见 `临时资料存放/helix-kernel-runtime-next-route-2026-12-30.md` 的 R4 段；本行只指路，不抄状态。
**新对话启动**：三行现量见 `../ECOSYSTEM.md` §6。

**旧内核暂留指针（2027-01-02，lead 按 Accountable 授权追加）**：旧内核仅暂留、不删除；退役与复核口径见 `anaphase-helix/docs/DEPRECATE.md` DEP-004 与 `anaphase-helix/docs/decisions/ADR-0062-default-runtime-and-deployment-binding.md`；约 2027-03-02 复核（可顺延，实际清理需 Accountable 另行批准）。

> 以下旧「下一件（2026-12-03）」原文保留为历史；现行下一件以上方 2027-01-02 行为准。

**下一件（2026-12-03）**：M7 四条件——①**可判定 + 两处具名缺口**（M2 写路径格 `queue:186` 通过 / M2 整体待 M3 接线（`:194`）· M3 I4 生产入口 0 · M4 判据可判定但全量集无清单）· ②绿（悬空父 0）· ③轴①坐标齐 / 轴②消费仍 0（**已授权可消费**）· ④破已入口已登记、A 继续。**启动权已解除（2026-12-03 重裁）；仍非全绿、非生态合拢**。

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

---

## 工程哲学（JW-Zen）· v1 历史存档（已被 v4 取代）

> **当前最新源（owner 2026-12-29 确认）**：JW-Zen 工程哲学 v4（本机私有文档，不入仓）
> （2026-12-20，189 行；含 JM-Zen 设计模块与链-1..6）。**本段 v1 只作历史存档，不再是当前“唯一源”。**
> 旧正文与《已裁定项表》保留不动，供追溯；以后按 v4 对齐/迁移另办，不在本次改动里删除。

> **本节由人写，不随现量自动更新**；重开须按下方《已裁定项表》的**触发条件**追加覆盖三字段（理由, 范围, 验证），
> **不覆盖 `:49` 及任何既有行**（append-only）。本节与 `:53` 起的「现量」节**并列**，不是现量读数。
>
> **owner 具名**：JW-Zen 工程哲学的唯一源与《已裁定项表》由 owner 批准落在本文件；日期 **2026-12-03**。
> **审批记录**：本次转发块（首行即授权载体）。未转发则本节不成立。
> **版本**：v1（2026-12-03）。
> **审批坐标（append-only 追加，2026-12-03）**：落源提交 `5f345d319d87`（本文件 blob `fd9921a23c4d`）· 授权语句摘要：「owner 具名折叠进转发块；转发即视为批准追加到 handoff/HANDOFF.md」· **主 = owner 角色（仓内可复核的标识是本行坐标；人名/身份不在仓内）**；仓外审批载体 = 转发块。

### 结构原则

```
事实单源 , 职责单一 , 依赖解耦 - 复用
```

| 原则 | 定义 | 硬约束 | 验收 |
|---|---|---|---|
| **事实单源** | 定义事实唯一源（配置、数据、策略、环境常量外置，禁魔法值） | 所有者 + 变更审批；无治理 = 未实现 | 可定位唯一源且有主 |
| **职责单一** | 隐藏一个可命名的变化决策 | 不以功能步骤分组替代变化轴分组 | 能说出隐藏了什么变化决策 |
| **依赖解耦** | 依赖显式、接口最小、指向稳定侧 | 禁隐式全局、反向依赖；模块边界 ≠ 部署边界 | 替换不改调用方；方向指向稳定侧 |
| **复用**（从属解耦） | 契约复用 > 实现复用 > 状态共享 | 跨边界默认契约；实现需三同；状态仅单源 | 跨边界只契约；三同标注为启发式 |

**三同** = 同变化轴 , 同所有权 , 同生命周期（操作启发式，非充分判据）。
**能靠结构消灭的不追判据**

### 执行原则

```
按需 , 极致节能
```

| 原则 | 定义 | 硬约束 | 验收 |
|---|---|---|---|
| **按需** | 加载、计算、渲染仅由显式触发驱动；无触发不执行；不可逆决策延迟到信息足够时 | 触发条件显式可验证；禁默认全量刷新/轮询；须有容量/触发阈值 | 每个执行有触发源；空闲无无效工作；拆分有阈值依据 |
| **极致节能** | 在满足可靠性、确定性与体验完整性的前提下，单位产出的资源消耗最小化；须预算化 + 前置门禁 | 有预算：每个交付/变更节点设碳/资源预算，超预算则阻断或调度；双报告：强度指标 + 总量趋势，总量未降不得声称节能成功；高杠杆优先：由减排杠杆大小驱动；不得牺牲可靠性/确定性/体验完整性；空闲/低载消耗成比例下降；降级策略显式、可配置、可回退 | 有预算且可在变更节点阻断；强度+总量双报告齐；高杠杆点已识别；未破可靠性/确定性/体验完整性边界；空闲/低载消耗成比例下降；降级策略显式可回退 |

### 工程冲突消解 · 哲学决策链-2

```
运行事实 > 确定性 > 事实单源 > 解耦 > 复用 > 按需 > 极致节能
```

**性质**：默认消解器，非质量排序器。覆盖须记录（理由, 范围, 验证）。

### 复用层级 · 哲学决策链-3

```
契约复用 > 实现复用 > 状态共享
```

跨边界默认契约；升实现需三同齐；状态共享仅单源且经契约，跨边界禁。

### 关键关系

- 事实单源 ≠ 共享实现。
- 解耦优先于复用。
- 模块边界 ≠ 部署边界。
- 按需 > 节能：不做比少做更彻底；该做时仍须节能。
- 节能的"极致" = 约束内可度量最优，不是无条件优先。
- 符号：`>` 冲突时先听；`-` 从属；`,` 并列。

### 已裁定项表（13 条 · 五列）

> 每条的「裁定」是本文件成文时的口径；重开须满足该条**触发条件**，并按覆盖三字段追加，不改本行。

| # | 条目 | 裁定 | 依据坐标（逐字） | 覆盖须记录（理由 / 范围 / 验证） | 重开触发条件 |
|---|---|---|---|---|---|
| 1 | 条件 1 记「验收通过」 | **保持**（不记通过） | `center/SESSION-DAG-IS-THE-CENTER.md:137`«判读结果 = 可判定 + 两处具名缺口，**不记「验收通过」、不涂绿**» | 理由：两处具名缺口未消；范围：条件 1 判读；验证：M4 与 K-132 两读数仍缺 | **M4 全量变异清单产出 与 K-132 12 条判据有 CI 调用点，两者同时成立** |
| 2 | M4 全量变异 census | **保持**（无清单） | `center/CONVERGENCE-M0-M7.md:37`（三轴判据）；`scan_mutants` 设计上不做 census | 理由：census 非该工具职责；范围：M4；验证：设计自述 | **给出 census 模式且输出可复算清单** |
| 3 | K-132 12 条判据无 CI 调用点 | **保持**（只具名） | `register/KNOWN_ISSUES.md:301-334`（K-132「登记 + 待裁」） | 理由：自写待裁；范围：变异判据接线；验证：CI 调用点 0 | **K-132 从「登记+待裁」改为「已裁」且给出 12 条判据的 CI 载体** |
| 4 | `docgen` 驱动层 `rc=1` | **保持**（不反向写） | 驱动层仓无 remote；docgen 运行时 `rc=1` | 理由：驱动层不反向写是纪律；范围：文档生成；验证：`rc=1` | **驱动层给出可写入口且 owner 授权反向写** |
| 5 | 证轨 D1–D3 `UNMEASURABLE` | **保持** | 生态屏读数（D1/D2/D3 三项） | 理由：缺夹具/入口；范围：证轨三项；验证：屏读数 | **D1/D2/D3 各自给出可跑夹具与正反样本** |
| 6 | phyt 第 5010 行假 `gate_id` | **保持**（append-only） | 该行 `"gate_id":"ADR-29991231-no-such-gate"` · `"source":"probe"` 自述 | 理由：不改历史行；范围：phyt 账本；验证：行仍在 | **phyt 给出 tombstone/purge 规格且 owner 授权** |
| 7 | `m7-gate-readings.md` 整份 stale | **保持**（一字不动） | `observations/2026-11-16/m7-gate-readings.md` | 理由：带日期快照；范围：该文件；验证：diff 空 | **重新采一份带日期快照**（不改旧文） |
| 8 | 可见 Web 常驻界面 | **授权项**（未做） | `center/SESSION-DAG-IS-THE-CENTER.md:147`«`web/` 不存在、`web-ui/` 2 文件无构建入口» | 理由：需新监听端口；范围：Cellrix HTTP 监听面 0→1；验证：面计数登记 | **owner 逐条登记新端口/route** |
| 9 | CPPC 几何投影层（撞 F1） | **授权项**（未做） | `center/CONVERGENCE-M0-M7.md:50`（F1「冻结的是「重建」，不是所有 UI 工作」） | 理由：属展示层重建；范围：F1 域；验证：正本 before/after | **owner 放宽 F1 最小边界** |
| 10 | 真人确认 UI | **授权项**（未做） | 现状「CLI 调用即人已确认；真人确认 UI 未做」 | 理由：需交互承载；范围：确认门；验证：产品路径读数 | **出现必须由常驻/交互进程承载的确认事实** |
| 11 | 类型域标签 `Intent.Outbound/Inbound` | **授权项**（未做） | `Cellrix/docs/vision/cppc-v2.2.0.md:273`«两者同名反向，必须带域前缀区分» | 理由：载荷契约变更；范围：上行/下行载荷；验证：旧行解析兼容读数 | **owner 批准载荷契约变更并给兼容范围** |
| 12 | T8② 仅「本地文件」义项 | **保持**（降级已具名） | `Cellrix/protocol/src/physical_intent.rs` 模块注（存储层降级为本地文件）· `cppc-v2.2.0.md:300`② | 理由：无凭据面；范围：图像解析；验证：远端引用具名拒 | **建立凭据面 + 访问控制（面计数会变 ⇒ 需授权）** |
| 13 | `gate=installed` 观察/收紧可配 | **保持**（≠ 门绿） | Tuck 运行时 `decision` / `effect` / `observe_only` 三字段 | 理由：观察态是设计（ADR-0005 H-6）；范围：安全门；验证：四态读数 | **owner 决定切换 enforcing 并给在线 pipeline 影响评估** |

### 高杠杆点（逐字）

1. `41f01d0` — 启动权重裁（四条件由「全满足」改「全可判定」）。
2. `446b948` — scope 打通（准入表从「恒默认拒」到「按规则」）。
3. `0adbd29` — 双向闭环（人 → 确认门 → `apply()` → 事实层 → 展示层读回可指认）。
4. **本次立源（已落盘，本文件本节）** —— 决策层逻辑闭环：JW-Zen 唯一源 + 13 条裁定 + 重开触发条件。

### 极致节能现状（逐项读数；缺口具名）

| 项 | 本轮读数 | 状态 |
|---|---|---|
| 碳/资源预算 + 超预算阻断门禁 | `grep carbon_budget\|energy_budget\|预算门禁\|budget_gate` 于 `anaphase/ci · Cellrix/cli · Cellrix/tools` ⇒ **0 命中** | **具名缺口** |
| 双报告（强度指标 + 总量趋势） | `phyt-DNA/tools` 无 `intensity / 总量趋势 / total_trend` | **具名缺口 ⇒ 不得声称节能成功** |
| `ci-local.sh` 预算锚 | `grep -cE '预算\|双报告'` = **0** | 同上 |
| 降级策略显式可回退 | **有载体**：`ui/src/energy.rs:6` `EnergyMode{Discrete, Reactive, Continuous}`（三档可切） | 缺「回退验证读数」 |
| 空闲/低载成比例下降 | **未测**（无 idle 读数入口） | 缺口 |

**最小门禁三案（只留读数，不选定、不落盘）**：(a) `ci-local.sh` 加预算键 + 超预算 `exit 1`（引擎级，面计数不变）· (b) 在既有 `meter` 上挂强度/总量双报告（`ci-local.sh:174` 附近既有统计扩一列）· (c) 独立小工具（新文件）。

---

## owner 十格裁定（2026-12-03）

> 本节 append-only；`:84-85` 节属性、`:87-90` owner/审批坐标、`:148-162` 的 13 条裁定表、`:164-181` 尾节**全部未改**。
> **依据坐标一律只写仓内正本**（`CONVERGENCE:132` 禁令 6 / VISION §四「只借鉴结构」）。
> 层级：Cellrix VISION（方向）＞ Helix-Mind VISION 原子原则 10 条 ＞ JW-Zen（spec 层）＞ 运行时读数。

| # | 裁定 | 依据坐标（仓内正本） | 覆盖三字段（理由 / 范围 / 验证） | 触发条件 | 本件动作 |
|---|---|---|---|---|---|
| Q1 | **改码**：载荷字段 `kind` → `direction`（值域不变 `{inbound, outbound}`）；事件行 `kind`（类型 `intent/applied`）**不动** | `Cellrix VISION §三 A2/A3a/A5` · 判例 #7（mode 两义）/ #8（capability 两义）· `cppc-v2.2.0.md:273` | 理由：一名一义；范围：仅载荷字段名，事件行与库层签名不动；验证：旧载荷/旧行兼容 + 白名单/域拒判据全绿 | 无（已改码） | 落点 B |
| Q2 | **保持**：主 = owner 角色 + `:90` 仓内可复核坐标 + 持续确认 | `Cellrix VISION §七`（真值由持有人持续确认）· Helix-Mind VISION #9/#10 | 理由：责任主体不靠自称；范围：本文件审批口径；验证：`:90` 坐标行在 | **出现对外合规/审计需具名责任主体时**：append-only 追加一行，**不改 `:87-90`** | 落盘（本表） |
| Q3 | **保持不记通过**（`SESSION-DAG:137` 一字不动）；触发条件细化为三条可复现命令 | `center/SESSION-DAG-IS-THE-CENTER.md:133-137` · `center/CONVERGENCE-M0-M7.md:37` · `register/KNOWN_ISSUES.md:301-334` | 理由：两缺口未消；范围：条件 1 判读；验证：三条命令各自可复现 | ① 工具给出**可复算的枚举清单**（非默认值）② `check_guards --changed-since` 增量入口给出命令 + 坐标 + 预算读数（`KNOWN_ISSUES:324-331` 选项 A，+≈30s / 预算 240s）③ 本轮「未分类变异体 = 0」读数。**三条同时成立**才改判 | 落盘（本表）；**不接 CI、不跑 census** |
| Q4 | **保持**静态单文件；阈值钉死 | `Cellrix VISION §五 P1`（唯一大刀）· `§五 P0.5`（优先于 daemon：IPC 会冻结 API）· `SESSION-DAG:147` | 理由：先有 P1 再有常驻界面；范围：可见 Web 承载；验证：`web/` 不存在 · `web-ui/` 2 文件无构建入口 | 先完成 P1 八场景（崩溃恢复 / 多客户端 / 断线重连 / 权限位 / 协议版本 / 背压 / 会话删除 / hash 域一致），且**恰好 1 端口 + 1 route**，超出即拒 | 落盘（本表） |
| Q5 | **保持撞 F1**，F1 原文不动 | `center/CONVERGENCE-M0-M7.md:50` · `Cellrix VISION §三 C3`（无概念无归属）· 资产封顶/等量替换 | 理由：新概念（材质/降级/帧率）先要归属；范围：几何投影层；验证：F1 行 diff 空 | 新概念先裁卡归属；**事件行 `project()` 与布局矩形均不顶替几何投影层** | 落盘（本表） |
| Q6 | **推**：跨仓确认契约（见落点 C） | `Cellrix VISION §二 ②`（确认门：高风险意图挂起待批）· `§二 ③`（视图层只读、派生自事实层）· `§〇·五`（人是教养者，不是操作员）· `SESSION-DAG:146-147` | 理由：确认门归事实层；范围：展示层**不自建**确认机制，只渲染 + 回传三态；验证：见落点 C 读数 | 无（本件推契约形状） | 落点 C |
| Q7 | **保持** `observe_only=true`；第 13 条触发条件细化 | Tuck 运行时 `decision`/`effect`/`observe_only` 三字段读数 · `Cellrix VISION §四`（无推导来源的数字不得写入文档） | 理由：切 enforcing 会改在线放行；范围：安全门；验证：四态读数 | ① 读数据前**冻结预注册判据**（应拒样本 / 误报容忍 / 审计链完整性）② 连续干净窗口 + 系统性误报已在 shadow 内修复 ③ flip 前 grounding 检查（配置键真传到进程、审计文件不被测试污染）。**N（14/26/自定义）不选定、不硬定** | 落盘（本表） |
| Q8 | **不建新仪器** | Helix-Mind VISION #4/#6（认知预算前置路由 `ADR-0010`） | 理由：先有预算口径再谈仪器；范围：节能；验证：`ci-local.sh` 预算锚仍 0 | **未给强度指标 + 总量趋势双报告 ⇒ 不得声称节能成功**；主观感受不得当节能证据 | 落盘（本表）；三案（预算键 / meter 扩列 / 独立工具）**不选定、不落盘** |
| Q9 | **保持** T8② 仅本地文件义项，远端引用具名拒 | Helix-Mind VISION #8（零信任：凭据由身体物理隔离）· `CONVERGENCE:123` | 理由：无凭据面；范围：图像解析；验证：远端引用 `gate:"T8"` 具名拒 | **建立凭据面 + 访问控制** ⇒ 面计数变，需另行授权 | 落盘（本表） |
| Q10 | **保持**「部分 · 上行侧守门已实现 / 下行侧无载体」 | `cppc-v2.2.0.md:273` · `Cellrix VISION §五 P1`（事件广播双编码属进程轴） | 理由：下行无入口；范围：域标签；验证：`outbound` 走上行入口 `gate:"domain"` 拒 | 不单开下行入口；若开，需新面登记 | 落盘（本表） |

**本裁定不改判 13 条任一条、不涂绿、不宣称全绿 / 生态合拢 / 节能成功；闭环成立 ≠ 全绿 ≠ 生态合拢。**

## 2026-12-10 · 现状与路线（append-only）

### 读数（当日实跑）

| 仓 | HEAD | 测试 / 门 |
|---|---|---|
| Cellrix | `f81eccc` | **541 / 0 / 5** · p0a 0 · gate_inventory 0 · surface-count 0 · hardcode 0 · regex 0 |
| anaphase-helix | `a7e7dcf` | **551 / 0 / 11** · 行预算 rc=0 · pits 48 |
| helix-mind | `a82d699` | doc-pointers 0 · canon-drift 0 |
| phyt-DNA | `8b54f13`（dirty 3：`ledger/hits-2026.jsonl` 等） | **probe-all 0 · spec-lint 0 · xray 0 · ci-local rc=1**（3b 存量 2 · 3c 逾期 5） |
| Tuck | `69742b4` | 运行中（`127.0.0.1:60052`，生态 4/4 Available） |
| FlowModus | `6986dc5` | 转发面 M5 已退役，`flowmodus_endpoint` 为死键（已从 live 配置删除） |

**phyt 的"空载荷"读数是具名的**：`validate.sh` 无路径 ⇒ `{"verdict":"skip","scanned":0}`，rc=4；
**不判、不报绿**。要判就带 `--probe-all`（rc=0）。

### 路线（按杠杆，不是按顺序美感）

| P | 事项 | 为什么这个位置 | 状态 |
|---|---|---|---|
| **P0** | 真链端到端已通（projection + manifest 走 HTTP 可选键） | 它是所有后续读数的地基 | ✅ |
| **P1** | 流式增量装配（块级追加，不做完整 A2UI） | DSH 体验里最便宜的一条；`accumulate_text` 已有 | 未做 |
| **P1** | `when` 的后续使用者（把 4 个"没人读"的 metric 逐个接上） | 每接一个就少一条"发了没人看" | 未做（1/5 已接） |
| **P2** | 长会话虚拟化/懒加载 | **等负载证据**：现在没有长会话实测 | 未做（不预支优化） |
| **P2** | `tuck` 接入执行链（当前只是探活点亮，不参与门禁） | 安全层"亮了但没上工"，与死按钮同族 | 未做 |
| **P3** | phyt `3c` 五条逾期债 | 需要本体证据，逐条销 | 存量 |
| **P3** | `check-source-language` 口径（16309 条既有红） | 跨工作区普查工具，CI 0 调用 ⇒ 不接门 | 待裁 |

### 文档对齐（本轮已补）

- `helix-mind/docs/helixECO/ECOSYSTEM.md` §六：真链端到端（含 **manifest 缺失导致静默回落** 的陷阱）；
- `Cellrix/docs/PLAN-interactive-surface.md` 附录 D/E：`when` 契约 + 本轮 10 条"代码→判据"映射 + **尚欠三条**（流式装配 / 虚拟化 / 4 个未读 metric）。

## 2026-12-11 · 交接（本会话末）

### 读数（全绿）
```
Cellrix 338a8cf · 596/0/5 ｜ anaphase 5079ebb · 553/0/11 ｜ helix-mind（本次提交后）｜ phyt 10f643d（ci-local 全绿）
gates.sh（helix-mind）：12 PASS + 1 具名 SKIP（cargo test）
既存红**未销**：--strict rc=1 · 双报告未齐 · 件辛格 2/3/4 · focus_user_set 三案 · K15
```

### 本轮已闭（都有可红判据）
1. **前端 F1**：空面板不画 · 生态格入状态栏 · `[Status]`/`[Send message]` 按钮删（输入框内提示）· 夹具 `trail_1/tags_1` 删
2. **F2/F3**：比例判据（侧栏≤30%·对话≥70%·输入3行）· 过程块折叠/限高/内部滚动（`alt+↑/↓`，不与 `PgUp/PgDn` 抢）
3. **F4**：选中行**整行反色 + ▶**；离屏（两帧比较）+ **端到端**（runs 真 pty，`#[ignore]`，无会话节点时 panic 说明未执行）
4. **A6**：四尺寸 resize 进程不崩、仍在画
5. **词表门**（owner 裁：**子集声明**·签署人=owner）：`--check` = `①a==0` + 解析 `covers/authority/scope` + **authority 路径必须存在**；**两次变异均 RED**（删字段 rc=1 / 假路径）；抽取器**变异自证**两条；已挂 **CI 一步**
6. **两份登记件**：`docs/observations/2026-12-11/{decay-recovery,vocabulary-research}.md`（append-only；VISION 头部两行指针）

### 下一步（按序，无需再裁）
1. **等 CI 流水**确认词表门 rc=0（唯一外部读数）
2. **F5 余项**：失败**不新增 Helix 记录**（现在仍建一条空记录再写 ✗）
3. **B1 余项**：`covers` 取值合理性仍不判（已具名）；`code_only 16 项` 属文档覆盖度，**不入判据**
4. **待 owner**：侧栏默认值（现 `CELLRIX_SIDEBAR_VISIBLE` 默认 true）

### 纪律（沿用）
- 一次只报一件事；不报未跑数；判据双向可证伪；变异必须真跑
- **量具先行**：终端字节流禁 CJK/原串搜索（宽字符占两格）；先自证再下结论
- 不改 ADR 状态；不立项子协议；B1 红门已接但**不销既存红**

## 2026-12-12 · 交接（本会话末，append-only）

### 读数（本轮终）

```
Cellrix 2c7a751 · cargo test --all-features = 80 个测试二进制全 ok / 0 FAILED · CI run 434 绿
  p0a=0 · p0c=0 · p0d=0 · gate_inventory=0 · hardcode=0 · regex=0 · 词表 --check PASS
helix-mind c0c6bd0 · CI run 778 **gate success**（此前 776/777 恒红在 ①·5 文档指针）
  tools/gates.sh（FAST）: 12 PASS + 1 具名 SKIP
anaphase-helix 未改 · `cargo test --test tuck_gate` 3/3 绿（本轮实测）
既存红**未销**：--strict rc=1 · 双报告未齐 · 件辛格 2/3/4 · focus_user_set 三案 · K15
```

### 已闭（都有能红的用例 + 真跑的变异）

1. **F5 余项**：失败不新增记录、也不留空记录；「答了没有」按**正文非空**判。4 条变异红。
2. **侧栏默认值单源**：字面量只剩 `DEFAULT_SIDEBAR_VISIBLE`，夹具引用它（值未改，仍待 owner）。
3. **词表门**：三字段只认**声明节内**、`covers` 必须非空；两道变异红。
4. **每消息几何**：宽度模型修好、对账口接线、**夹具链补上 `conversation` 槽**（CI 从此能读记录区）；
   真链 `AGREE rows=5` ↔ 变异后 `MISMATCH assembled=5 oracle=4`。
5. **状态栏**：整条才画 → 必活类优先级 → 必活互挤时**具名丢的是哪一族**（`[+N lost:cfg]`）。
6. **配置不再撒谎**：`layout_limits_from_env()` 接上（三处消费点各有判据）；非法值**上屏** `[cfg:N bad(键)]`。
7. **回落路径（上游不可达）**：记录面板补回 + 槽位级判据（对账口看不出槽位错，已具名）。
8. **焦点不落在 `when` 挡下的节点**；`cli snapshot` 的 `Focus:` 与 TUI **同一决议**（此前是第二份实现）。
9. **条件两类分开**：正常隐藏 vs 条件已死（`[when:N dead(字段)]`）；两处夹具"判了不提供的字段"被抓出并修。
10. **计划流不进正文**（P3 硬判据）：真链 `[tui-text]` 0 块 ↔ 变异后 3 块。
11. **helix-mind 恒红修好**：跨仓指针在单仓 CI 记 `UNMEASURABLE`(rc=4)，`--selftest` 自证两形态。

### 下一步（按序，无需再裁）

1. **P1-b（只重画最后一条消息）已按读数延后**：触发 = 单帧装配 > 8ms / P4 真长会话 / 真机可感卡顿；日落 `2027-01-31`。
2. **P2（`ecosystem_up` 第五个使用者）② 待 owner**：`when` 只有阈值比较，没有字段对字段 ⇒ 要么 owner 给口径，要么扩 `when`（属预建机制，phyt 禁止先建）。
3. **`conversation_min_pct` ② 待 owner**：全仓零消费点——是"校验口径"还是"可覆盖比例"，定了才接。
4. **tuck 的钉法 ②**：`anaphase` 用 `branch="rs"`，锁文件钉 rev；建议改 `rev`/tag（读数已登记在
   `observations/2026-12-11/tuck-in-the-gate-path.md`）。

### 本会话新增的纪律（都是自己踩出来的）

- **变异不红时先怀疑变异**：三次是变异本身编译不过/没应用（M-1 语法错、私有字段、`\n` 写成两字序列）。
- **夹具不走那条路 ⇒ 判据红不了**（五次）：harness 无 grid、节点 id 不是 `history`、manifest 无 `sidebar` 槽、
  `mock-agent`/`live-agent` 二进制陈旧。**读数前先确认"我测的东西真的被画/被执行了"**。
- **兄弟包二进制不会因 `cargo test -p` 重建** ⇒ 已收成 `cli/tests/common/mod.rs::fresh_binary`；
  **CLI 自己**也要重建（驱动者纪律，判据兜不了）。
- **判据的样本要够狠**：只断言"属于合法集合"时，把标签写死成某一族的变异会漏过；要断言**具体那一族**。
- **配置在、解析在、判据在，就是没接** 与 **恒红** 都是仪器故障，不是"被检物有问题"。

### 2026-12-12 补充（同会话后段 · I.30–I.38 的增量，append-only）

上节写于会话中段；此后 9 格都是**① 自治**（判据 + 变异真跑），Cellrix 侧读数已到
`83 个测试二进制全绿 · 本仓编译警告 0`：

| # | 增量 | 判据 / 读数 |
|---|---|---|
| I.30 | 删掉 `ui/src/tui/`（**从未被 `mod` 声明 ⇒ 从未编译**，且含旧色板 `5B5FC7/71717A/E4E4E7`） | `grep -rn "mod tui" ui/src` = 0；删除前后 80 目标全绿 |
| I.31 | 用**编译器**当量具取代自写正则（正则给 210 条噪清单，编译器给 1 条真清单：`plugin_status_color`） | 删后 `dead_code` 警告 = 0 |
| I.32 | 8 条编译警告清零 + **接成红门**；清的过程抓到**真 bug**：`unreachable_streak` 每轮归零 ⇒ "连续 3 次不可达"升级提示**永远触发不了** | 门 `tools/warnings_gate.py`（按 compiler-message **只判本仓**，依赖警告不计）；变异：塞未用变量 ⇒ 红 |
| I.33 | 跨轮计数修好后**把判据钉上**（`unreachable_notice` 纯函数 + 结构判据） | 变异：阈值改 99 ⇒ 红；同义重写 ⇒ 仍绿（测行为不测写法） |
| I.34 | **假上游**让退化路径第一次有端到端判据 | 事件流读数：连续 1 → 2 → `✗` 连续 3 →（恢复）连续 1 |
| I.35 | 计划闸的**接线**也有端到端判据 | 计划流正文块 `[]` · 答案流 `["第一块","第二块"]`；变异三种各自红 |
| I.36 | 冷启动连不上上游 ⇒ 桥自报 `fixture: true` 且**不**发误导演示 | 两向：夹具不自报 ⇒ 红；真链混进 fixture ⇒ 红 |
| I.37 | 会话面板分清「取不到 / 0 条 / 有内容」 | 三向 + 变异三种各自红 |
| I.38 | 「继续第 N 条会话」失败时也分清「取不到」vs「越界（共 M 条）」 | 两向 + 变异两种各自红 |

**新增纪律（本段）**
- **能问编译器就别写正则**：自造正则给 210 条噪清单，编译器给 1 条真清单。
- **并行测试不许改进程级环境**：两个用例都用 `set_var(ANAPHASE_ENDPOINT)` ⇒ 互相改地址、两个一起红；
  改成把地址当 argv 传（`live-agent` 本来就认 `http…` 位置参数）。
- **变异要打在判据真正经过的路上**：有两次"变异绿"是**位置错**（改的代码本用例根本不执行），不是判据软。
- **判据要累积观测**：按"已有 N 条就等第 N+1 条"会把上一轮的观测**替换**掉，最后只看到一条。
- **自指判据先问"会不会匹配到自己"**：`!src.contains("let mut unreachable_streak")` 匹配到了测试自己。

### 2026-12-12 生态全量读数（本会话末 · append-only）

`tools/gates.sh`（**不带** `PHYT_GATES_FAST`，即含两仓 `cargo test`）本会话末实跑：

```
rc=0 · 14 行全 PASS · 0 RED · 0 SKIP
  cellrix/p0a_domain_check · gate_inventory_check · surface-count · hardcode_census · regex_census
  anaphase line-budget · mind doc-pointers · mind canon-drift · mind capability-index
  cellrix tests · anaphase tests · phyt validate(probe) · phyt spec-lint · phyt xray
```

与 2026-12-10 路线图那行的差别（都在本轮修掉/换掉）：
- `mind doc-pointers` 由**恒红**（CI 单仓解析不到兄弟仓指针）→ PASS（rc=4 具名 + `--selftest` 两形态自证）；
- 以前 FAST 模式会 `SKIP cargo test（两仓）`；本次是**全量**，两仓测试都在里面且都 PASS。

Cellrix 侧同步读数：`85 个测试二进制全绿 · 本仓编译警告 0 · 硬门 10 条齐`。

**仍未销的既存红**（与本轮无关，属 owner/跨仓）：`--strict rc=1` · 双报告未齐 · 件辛格 2/3/4 ·
`focus_user_set` 三案 · K15。

### 2026-12-13 交接补充（后段 I.44–I.61 · append-only）

**读数（本轮终）**

```
Cellrix f5f53da · CI 485 绿 · cargo test --all-features = 90 个测试二进制 / 0 FAILED · 本仓编译警告 0
surface-count 期望=实得 [6,19,4,1] · gate_inventory 硬门 10 齐 · p0a/p0c/p0d = 0
既有红未销：--strict rc=1 · 双报告未齐 · 件辛格 2/3/4 · focus_user_set 三案 · K15
```

**本段闭掉的（每条都有能红判据 + 真跑变异）**

| # | 增量 | 判据 / 读数 |
|---|---|---|
| I.44/45 | `CellrixConfig` 零消费者（**登记，属 ②**）；只读面两个边界输入（`refresh-ms 0` 忙轮、`bind` 缺端口） | 缺端口/忙轮各自有红 |
| I.46/47 | 并行安全读数（74 目标 / 42 纯净）· `uds_test` 进程级 env 竞态修好 · 子进程起不来时报出**是哪个程序** | 锁判据 + 端到端 |
| I.48 | `/state` 报 `took_ms`（**单位无判据**，已具名） | 报/不报两向 |
| I.49/50 | 断点裁剪从绘制路径搬进 `presentation` ⇒ TUI 与只读面**同一份**，`unbound` 随视口变（3 vs 0） | 变异红 |
| I.51 | 投影口径说明（`empty=` / `when_hidden=`）——两面节点数不同是设计 | 函数 + 接线两条 |
| I.52 | 8 条显示策略的落点清单（1–3 已单源；5–8 只对**记录**生效） | 读数 |
| I.53/54 | 档位策略判据（`verbose` 不折叠）· 删掉三条**无消费者**能力 + 修"守空气"的判据 | 三变异各自红 |
| I.55/57 | env 锁判据扩到库内单测 · 扫描范围**从目录推导**（新建 crate 自动纳入） | 变异红 |
| I.56/58 | 三条结构判据范围补齐（`live-agent` 整 crate、`grid.rs`），抓到一处**真会 panic 的字节切片**；`production_part` 只认行首标记（此前注释能隐藏整份文件） | 各自红 |
| I.59/60 | 结构判据自证清点：**5/5 有自证、0 缺口**（`no_cjk_*` 是最后补的） | 三件自证 |
| I.61 | `tools/*` 44 项清点：唯一"无自测的 CI 硬门" `warnings_gate.py` 补 `--selftest`（CI 先自测） | 两条变异红 |

**留给 owner 的（②，均已备代价）**：S1/S3/S4（对话上浏览器）· `CellrixConfig` 去向 · P2（`when` 字段对字段）· `conversation_min_pct` 语义 · tuck rev 钉法 · ④ 退出条件 · CI 扇出/编排 · `tools/` 里 12 个"可红无自测/未挂编排"工具的去留。

**本段新纪律（都踩出来的）**：判据**会匹配到自己写下的词**（注释里照抄禁例 ⇒ 四次）；**文件级 ALLOWED 会整份豁免**（宁可改写法）；**手写范围必漏**（改目录推导）；**判据自证清点**要单独做一次（否则烂了没人知道）。

### 2026-12-13 交接补充（第三段 I.62–I.68 · append-only）

**读数（本轮终）**

```
Cellrix 8c2031e · CI 493 绿 · nohup 全量跑 93 个目标全 ok / 0 FAILED · 本仓编译警告 0
helix-mind ff79246 后本轮再追加一条（见下）
既有红未销：--strict rc=1 · 双报告未齐 · 件辛格 2/3/4 · focus_user_set 三案 · K15
```

**本段闭掉的**

| # | 增量 | 判据 / 读数 |
|---|---|---|
| I.62 | `tools/` 里"没人跑"分两种：**能跑的被闲置** vs **跑起来就炸**。`stub_llm.py` 收到 `--once` 抛 traceback ⇒ 改成具名用法 `rc=2`（与 `--exec /nonexistent` 同族） | 变异：退回旧写法 ⇒ `rc=1` + traceback |
| I.63 | 我怀疑 `accept_all.sh`/`run_one_cycle.sh` 无超时——**实测两者都有上限**（`curl -m` 全带、`seq 1 60` + 超时具名、`trap cleanup EXIT`）。**怀疑撤回**，改为留判据 `cli/tests/scripts_wait_with_a_ceiling.rs` | 变异：去掉一个 `-m` ⇒ 红并点名 |
| I.64 | CJK 判据范围只覆盖 `cli/tests`，而 pty 用例在 `transport/tests` 也有 3 个 ⇒ 改成扫根下**所有** `*/tests`（第 3 次"手写范围必漏"） | 变异：退回旧范围 ⇒ 同一违规**绿**（证明是洞） |
| I.65 | `no_byte_slices` 不扫 `tests/` 是**选定的边界**（34 处多可读性用法），写进注释；但下限是 `!is_empty()` ⇒ 改 `len() >= 20`。`painters` 语义清单量过后维持，补 `len() >= 5` | 变异：范围变窄到 1 个文件 ⇒ 红 |
| I.66 | `[cfg:` 补**真终端**读数（`cellrix/tests/cfg_marker_reaches_the_real_screen.rs`）；顺带纠正：`[nodes:hidden]` **早有**真 TTY 读数 | 变异：`cfg_note_marker()` 返 `None` ⇒ 红 |
| I.67 | c1 flake 取证探针（`docs/observations/2026-12-13/pty-exit-probe.py`，四档计数 + wait/read 时间差）：**空串是超时、不是 EOF** | eof=0（Rust 侧）；YB 那条"内核丢未读数据"**未验证、不入判据** |
| I.68 | **c1 flake 结案**：`forkpty` 不改信号处置 ⇒ 子进程继承父进程 `SIG_IGN`，而非交互 `sh` 对进入时被忽略的信号**不可 trap**。修：`Pane::spawn` 子进程 exec 前复位 5 个信号；判据 `transport/tests/pty_child_resets_ignored_signals.rs` | 变异：移除复位 ⇒ 新判据红 **且** 忽略环境下的 c1 也红 |

**方法论（本段踩出来的，进 "instrument lies" 清单）**
- **量具所在的进程环境也算量具**：同一份代码，前台绿、`nohup`/`&` 红——因为 SIGINT 被忽略并被继承。
  以此类推：`TERM`/`LANG`/`PWD`/`TMPDIR` 都可能进判据而不自知。判据若依赖它们，要**具名**。
- **"复现不出来"要写下当时的启动方式**（前台/后台/并发），否则下一次无法判断是产品坏了还是量具坏了。
- **怀疑先量**：本段两次"我怀疑"（脚本无超时、内核丢数据）都被实测否掉一次、纠正一次。

### 2026-12-13 交接补充（第四段 · Cellrix 收口完毕，Helix-Mind 可开工）

**Cellrix 读数**：`1cd4e77` · CI 502 绿 · `cargo test --all-features` 99 目标全 ok / 0 FAILED · 警告 0
既有红未销：--strict rc=1 · 双报告未齐 · 件辛格 2/3/4 · focus_user_set 三案 · K15

**Cellrix 侧已收口（Helix-Mind 的对话事实落地前置条件）**

| 项 | 状态 | 证据 |
|---|---|---|
| TUI 五条后门全封（chat_history / last_response / thinking_tail / prove_track / error） | ✅ | `ui/src/presentation.rs` 五个 `*_from_projection()` 入口；`docs/observations/2026-12-13/tui-backdoors.md` |
| 同构判据常驻 | ✅ | `cli/tests/isomorphism_no_fact_reads_in_the_paint_layer.rs`（部件层禁直读 + app.rs 棘轮 + 五路入口前提 + 两向自证） |
| 屏上三态具名（不空白、不编造） | ✅ | `[chat:unprojected]` / `[response:unprojected]` / `[thinking:unprojected]` / `[prove:unprojected]` / `[error:unprojected]` |
| CI-144 `conversation` 字段提议（只提议，待 owner 签） | ✅ | `docs/decisions/S1-CI144-conversation-field-proposal.md` |
| S1 临时桥暂停 + 拆除条件写死 | ✅ | `cli/tests/chat_reaches_the_browser_face.rs`（三条判据红在案，`--ignored`） |

> ⚠️ **owner 2026-12-13：Helix-Mind 即将大改 ⇒ 不要对齐它现在的形状。**
> Cellrix 只依赖 **CI-144 协议一层**（`SemanticSnapshot` 有没有 `conversation` 字段）。
> 下文凡提到记忆层内部结构处，均为当时的实测存档，**不构成要求**。

**Helix-Mind 开工时的契约面（Cellrix 侧的期望，只到协议一层）**
1. **对话事实走 `SemanticSnapshot.conversation: Option<Vec<ChatEntry>>`**（`seq/role/text`，`serde(default)`）；
   写方**只能是记忆层**（内部怎么组织随 Helix-Mind 大改，Cellrix 不看）；身体（anaphase）不得传记忆内容。
   **加字段的连带改动（实测）**：`protocol/src/snapshot.rs:99` 的构造函数要补 `conversation: None`，
   否则编译不过（E0063）；anaphase 的 vendored 副本同步 + 升 `@ <rev>` pin。
2. **`seq` 单调**：两面逐条对齐靠它，不靠时间戳（时钟不进投影）。
3. **三态对齐**：0 条 ⇒ `empty=1`；缺字段（老上游）⇒ `[chat:unprojected]`；连接被拒 ⇒ 连接被拒。
   Cellrix 三条判据（C1/C3 + 未投影）已在等，字段一落地即自动点亮。
4. **版本**：不升 `SAP_VERSION`（分帧用）；但 anaphase 的 vendored pin（`ci144/mod.rs:3-20`，`@ 21d13d4`）必须同步升。
5. **红线待处置**：anaphase 今天在写记忆内容（`UserMessage`/`Attempt`/`AssistantReply`，
   `session_events/types_and_stream.rs:16-52`）——删/停写/只留元数据由 owner 定，Cellrix 不依赖其形状。

**Cellrix 侧已知具名缺口（不阻塞）**：App 级几何读数（`chat_geometry_agrees_in_the_fixture` 已 ignore）、
`process_max_rows` 作用到思考块的规则（需带活跃轮次的部件级夹具）。

**落地后的 Cellrix 待办（防腐笔记，已在 Cellrix 仓内）**
`Cellrix/docs/decisions/after-helixmind-lands.md` —— 触发条件、要改的三处协议位置（含 `snapshot.rs:99`
构造函数 `E0063` 那条）、接入的唯一入口、四条判据怎么翻面、拆 S1 的顺序、**同构棘轮基线要跟着降**、
以及"别做的四件事"（不恢复直读镜像 / 不 grep Helix-Mind 内部形状 / 不升 `SAP_VERSION` / 不把
`[chat:unprojected]` 改成空白）。Helix-Mind 侧开工时照它核对即可，不必重新量。

### 2026-12-15 交接 · G1 归因已定 + 截断坐标已找到 + G3 已签

**读数**：`docs/helixECO/observations/2026-12-15/g1-run.md`（12 段，含复现命令与每次读数）。
**runtime_fact**：采集＝已落（三次采集）· 归因＝**已定**（下游截断 · 节点级 `split("\nCycle")`）· G3＝**owner 已签**。

**三件要接着做的（按顺序）**
1. **G3 代码改动（未动）**：卸 O-5 盲折叠（`anaphase-helix/src/run_cycle/reasoning.rs:157-171` 的 `fold_memory_nodes` 调用处）；
   身体退回「传 `budget_tier` + 拿 Mind 结构化结果送 LLM + 持凭证（原则 8）」；**保留二段出口 `NeedArbitration`**；Mind 内 LLM 恒 0。
2. **截断的那一行不是 G3 的动作**：`anaphase-helix/src/run_cycle/mod.rs:264`
   `let experience = n.content.split("\nCycle").next()…`（P10 有意只留 experience 行 ⇒ provenance 被丢）。
   改它要另裁（"要不要让 LLM 看到 provenance"）。
3. **引文模式三个待定**（原文检索工具实现 / 开关凭证规则 / 限流数值）= **按需后置**（手动开关、非默认能力）。

**口径与判据（别丢）**：`top 空`（`choice` 存在且为空）vs `nodes 0`（无 `choice`）**分列**；命中 = **正文命中**（非 id）；
rail 查询（`bypass=rail`）**剔出分母**；**无治理=未实现**；**发布口径**以 `git rev-parse` 为准；
不销：t4 不补 · B6 红不销 · 案卷四件不补 · 外置台架绿不进验收 · 双报告 G4 之后才出 · 不预写 ADR / 不冻接口 / 不新建配置。

### 2026-12-15 交接 · G3-2 进行中：① 已做，② 待做

**G3-2 四步（照 YB 顺序，各自单独 commit）**：① `budget_chars` 进 config ✅（`f1ca4c5`：`RetrievalConfig.budget_chars` + `config.toml.example`；
注意 **`config.toml` 被 .gitignore**，模板在 example、生效在本地 config）· **② `AssembleContext` 上 gRPC（下一步）** · ③ `NeedArbitration` 二段出口 · ④ 卸 O-5。
**已落**：`crates/helix-mind-retrieval/src/assemble.rs` 纯函数 `assemble_context()` + 判据 6 条绿（A1/A2/A3/A10×2/A12）；
**未测（服务层才可测）**：A4 0-LLM · A5 只读 · A6 跨轮稳定 · A9 同输入同 decision · A11 `rule_id` 可追溯；**未做**：A7–A9 二段出口。
**④ 的前置**：A1–A12 全绿前**不卸 O-5**；`anaphase` 零改动；`fold_report` 仍按 (a) 工作（真跑读数 tail_stripped_nodes=24 / lines=36 / total=2241 / injected=729）。
**过渡态**：到期日 **2026-12-22**（1 周）；到期未建成 ⇒ 回执写「过渡态逾期，待重签」，不自动延长；状态行「暂违原则 3 · 正在归位」。
**② 的限定**：`job_id` 只作关联（挂 `anaphase-helix ADR-0041`，**不当稳定身份锚**）；`rule_id` 指向既有规则单源（`anaphase-helix ADR-0039` / FlowModus），**不在 Mind 自造规则集合**。
**(c) 三条分面决策（抗轮次膨胀 / provenance 归白盒 / 来源搬去经历化标签）仍待裁**，不自行裁。
**不销**：t4 不补 · B6 红不销 · 案卷四件不补 · 外置台架绿不进验收 · 待证伪推论不改 `RailScope` 定级 · 主权归位先于 O10 回写 · 双报告 G4 之后才出 · 不预写 ADR / 不冻接口 / 不新建配置 · CI 待确认不补绿。

### 2026-12-15 状态对齐（append-only 修正上段 · 不重写批次表）

**G3-2 四步全部已做**（以 `git rev-parse --short HEAD` 为准；复现：`git -C <repo> rev-parse --short HEAD`）：
① `budget_chars` 进 config（helix-mind `f1ca4c5`）· ② `AssembleContext` RPC（`9b18299`）· ③ `NeedArbitration`（`abb9b21`）·
A4/A5/A7 计数器读数（`521933d` / `dfb686e`）· ④ 卸盲折叠（**anaphase-helix `0a602bb`**）。
**状态行保持「暂违原则 3 · 过渡态·正在归位」**——**未翻面**（翻面条件：最后一跳完成 + 读数齐，见 VISION-DETAILS:474）。
**A6** 服务层跨实例读数：`crates/helix-mind-api/tests/assemble_context.rs::a6_stable_prefix_is_identical_across_two_independent_services`。
**同节点集对照（函数级）**：`anaphase-helix/src/run_cycle/tests.rs::blind_fold_removal_is_byte_identical_when_budget_was_not_hit`
（未触发预算时新旧输出逐字节相同 + 守恒 `injected − SEP + stripped == total`）⇒ 真跑里 total/injected 的差只能是**节点集不同**。
**下一步 = 最后一跳**：anaphase 切到 Mind 的 `AssembleContext`（判据见 VISION-DETAILS 附条）；**(c) 待裁，等最后一跳完成**。

### 2026-12-15 补 · A4 真跑读数 + 降级具名（anaphase `6ba309a` · helix-mind `992dafa`）

- **A4 真跑读数**：`AssembleContextResult.mind_llm_calls` 随事件落在 `context/inject.fold_report.mind_llm_calls`；
  实测真跑 = **0**；**活表自证**：单元判据 bump 一次 ⇒ 读数 +1（否则红）。复现：`cargo test -p helix-mind-api --test assemble_context a4_mind_llm_calls`。
- **降级具名第三态**：`degrade_reason(config_on, has_assembled, tail_empty) -> config_off | mind_unavailable | empty_result`（闭合枚举、单一源）
  落事件 `fold_report.{source:"anaphase_degrade", reason, injected_chars:0}`；三支各一条断言，变异（把 `config_off` 写成 `mind_unavailable`）⇒ 红。
- **真跑（同一条查询「水果」）**：`source=mind_budget_report · mind_llm_calls=0 · tail_stripped_lines=38 · tail_stripped_nodes=25 · injected_chars=685 · budget_full=false · rule_id=config:retrieval.budget_chars`。
  ⚠️ 本次 **25/38**（上一轮 24/36）——每轮检索节点集不同，**只登记不推机理**；口径一致（Mind `budget_report`）。
- **行预算门**：anaphase 压缩 3 行（`memory_retrieval.rs` 合并三行；前后行号见提交 diff），**PASS 且未签 allowance**；「可读性未损」是自评、不进验收读数。
- 版本一律以 `git rev-parse --short HEAD` 为准。

### 2026-12-15 翻面（owner 已签）· 状态 = **已归位**

- **状态**：已归位（主权在 Mind；身体只传 `budget_tier` + 持凭证 + 保留二段出口）。`VISION-DETAILS` append-only 落
  翻面声明 + 覆盖记录（撤「暂违原则 3」标注是覆盖，不静默删）。
- **范围**：**只改 A 层状态读数**；**N 层原则 3 原文不动**；**D 层 ADR 按两态法则另走 Supersede** —— 翻面**不视为**
  原则 10 三层同更已完成。
- **第 4 条理由栏**：已按签批降级为「**等值不可复现；机理未识别，只登记**」。
- **A4 口径**：`mind_llm_calls` = Mind 进程内累计值；真跑判据 = **组装前后不变**；证明的是「**组装路径 0-LLM**」，**不是** Mind 全局无 LLM。
- **12-22 看护触发**：随过渡态自然失效（不另写"可撤掉"）。
- **(c) 三条分面决策仍待裁**；数据源 = Mind `budget_report`（24/36 与 25/38 两次留档）。
- 涉及提交（各标哪次，不混作 HEAD；复现 `git -C <repo> rev-parse --short HEAD`）：
  `anaphase-helix 6ba309a`（A4/降级具名）· `helix-mind 992dafa` · `helix-mind a40282c`（覆盖记录/口径）· **`helix-mind 305b9e8`（翻面）**。
- 保持：A6「跨实例读数已取」· 12/337 只报测试数 · CI 待确认不补绿不当验收 · 行预算 PASS 未签 allowance · SpyMemory 量具自证 ·
  降级 reason 闭合枚举三支变异能红（不编造注入）· 差异只登记不推机理。

### 2026-12-15 裁 (c)（owner 已签）· 三条确认现状 + 三处未量具名

- **C-1 抗轮次膨胀 / C-2 provenance 归白盒过程层 / C-3 来源经历化标签**：三条各自一行 = **确认现状（A 层行为不改）**；
  **不合并成「已验」**，**不视为原则 10 三层同更完成**；状态行「已归位」不变。
- **未量（按条具名）**：**C1** 跨轮序列读数=**未取**（结构不变量仍成立；看护项，不进 A 判据/不进验收）·
  **C2** `?after=seq` 可回放外部读数=**未取**（带 `anaphase-helix ADR-0041 (Proposed)` 限定；不当稳定身份锚）·
  **C3** 标签形状=**不可测**（不造量具）。
- **数据源** = Mind `budget_report`（24/36 与 25/38 两次留档）；不写 anaphase `fold_report`；差异只登记、不推机理。
- **落账边界**：D 层 ADR 按原则 9 两态法则另走 Supersede；不预写 ADR / 不冻接口 / 不新建配置 / 不新建文件。
- 提交：`helix-mind 02392cd`（本条）；版本一律 `git rev-parse --short HEAD`。

### 2026-12-15 更正 · HANDOFF 里写的 `Cellrix run_all.js` 入口**已不存在**

实测（`git log -- Cellrix/web/tests/run_all.js`）：最后一次触碰是 **`725c66f`「t4：web/ 真删」** ⇒ `Cellrix/web/` 目录已无，
`node Cellrix/web/tests/run_all.js` ⇒ **具名不可测**（文件不存在）。**不拿 cargo test 绿冒充 run_all.js 绿**。
**Cellrix 现有自证入口（现量）**：`cargo test --all-features`（99 目标 ok / 0 FAILED，2026-12-15 复跑）·
`node tools/gate_inventory_check.js`（PASS 硬门 10 齐）· `node tools/p0a_domain_check.js`（非 strict PASS；**`--strict` 仍 rc=1**：
3 字段缺退休日期 `SemanticSnapshot.epoch_time` / `layout_overrides` / `AppState.chat_history`）。
**既有红在案（不销）**：`--strict rc=1` · 双报告未齐 · 件辛格 2/3/4 · `focus_user_set` 三案 · K15。
