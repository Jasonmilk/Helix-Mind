# 生态共识台账（consensus ledger）

> **为什么有这个文件**：到 2026-10-30 为止，我们十几轮达成的共识**大部分只在对话记录里**，
> 不在任何一个仓的文件里。这是当前**最大的腐烂风险**——比 108 处悬空引用更严重：
> 悬空的引用至少还在仓里（只是指歪了），**共识根本还没落地**。
>
> 腐烂三形态：① 判据还在、引用漂了（K-131）② 文档改了、索引没同步（ADR-0042 状态行）
> ③ **共识在对话里、不在仓里（本文件要消灭的那一种）**。
>
> **判据**：复用 `anaphase-helix/ci/check_ci144_profile.py` 的「声明-证据-状态」形状，
> 不为台账新造判据（勿增实体）。跑法（在 helix-mind 根）：
>
> ```
> python3 ../anaphase-helix/ci/check_ci144_profile.py --root . --file docs/helixECO/consensus-ledger.md
> ```
>
> **规则**（与 profile 同一份，R1–R4）：
> `adopted` ⇒ evidence 必须可解析（`path` 存在 + `::symbol` 能 grep 到）；
> `absent` ⇒ 必须带 `revisit:` 事件触发；`deviated` ⇒ 必须带 `why:`；
> 读到 0 条 ⇒ exit 3（读到空 ≠ 干净）。
>
> **对称纪律**：`absent`/`deviated` 是豁免机制 ⇒ 它们必须**带触发条件或理由**，
> 且**豁免总数随读数一起报出**（判据会打印 `absent=N, deviated=M`）。
> 否则豁免就变成绕过纪律的一句话理由。
>
> **元声明（必须随本文件一起读）**：本台账**不声称完备**。
> `last-synced: 2026-10-30`。它只覆盖「有明确裁决、或双方无异议且已决定落地」的项；
> 讨论中 / 提出过 / 倾向过的一律不进——**台账的价值来自区分力，不来自条数**
> （200 条台账的绿什么也不说明，29 条台账的绿还有信息量）。
> ⇒ 在读本文件之前请先接受：**没写在这里的共识，可能是我们达成过但还没落纸的**。
> 这个元声明的作用不是免责，是让「覆盖率不可测量」这件事**每次都被读到**。

<!-- profile-claims:start -->
| id | 共识（一句） | status | evidence |
|---|---|---|---|
| C-001 | 三层模型：想/说/做；拦截的前置是分类，不是更多判据 | adopted | `../thinking/phyt-DNA的任务编排思路/GLOSSARY.md::0.5 三层模型` |
| C-002 | 执行点停 + 第四态（bound-then-dark 是一等状态） | adopted | `../anaphase-helix/src/pipeline/mod.rs::BindingState` |
| C-003 | 判据 > 修复：先造判据看它红，再修，再看它绿；修复可分批 | adopted | `../anaphase-helix/ci/check_adr_refs.py::RED` |
| C-004 | 红的价值 = 可变性，不是存在性：读到 0 是假绿，读到恒定的红是假红 | adopted | `tools/check-source-language.py::CHECKER DEAD` |
| C-005 | 声明-证据-状态三态判据可跨仓复用（一个工具，两个表） | adopted | `../anaphase-helix/ci/check_ci144_profile.py::STATUSES` |
| C-006 | 知识防腐烂：共识必须落进仓、有落点、有判据、有触发条件 | adopted | `docs/helixECO/consensus-ledger.md::profile-claims:start` |
| C-007 | AITL ≠ HITL：AITL 只做 authentication（便利），**不得提升授权上限** | absent | revisit: 事件触发「首次实现 agent 间身份认证通道（ssh key 级）」；未拍前不得实现 |
| C-008 | 学习是一等状态：候选 ≠ 已授权；§2 能力注册表是学习闭环的**唯一出口闸门** | absent | revisit: 事件触发「反射集首次需要运行时新增条目」；未拍前不得写学习代码 |
| C-009 | 档位真值源 = 后果探测（① 物理执行面 ② 不可逆·资金能力面，任一命中即升档） | absent | revisit: 事件触发「首个金融动作（购物/汇款）进入能力注册表」 |
| C-010 | 生态自有**不可逆动作清单**（金融与物理同档），不借协议词 `CRITICAL` | adopted | `docs/helixECO/irreversible-actions.md::草稿` |
| C-011 | 字符串字面量边界：代码/注释/commit 英文；用户可见 i18n 文本可中文但须 `i18n-ok:` 具名留痕 | absent | revisit: 事件触发「§0 状态表把本条从 ❌未拍 改为 ✅已定」；现状：判据已支持 marker，但**口径未拍** |
| C-012 | `commonintents` 不纳入源代码语言扫描（只读语料，不能修 ⇒ 红不可归因） | absent | revisit: 事件触发「commonintents 变成可修仓」；现状仍纳入扫描（13593 行里的 1059 行） |
| C-013 | 源代码 + 注释 + commit 必须英文；`.md`（含 `*.zh-CN.md`）允许中文，不溯及既往 | adopted | `docs/helixECO/ECOSYSTEM.md::语言规则` |
| C-014 | 豁免机制必须配「必然被豁免」的正样本，且豁免总量必须可见 | adopted | `tools/check-source-language.py::all-exempt-not-dead` |
| C-015 | 金融操作永远不进反射弧（可做，但必须走审议 + HITL） | adopted | `docs/helixECO/irreversible-actions.md::草稿` |
| C-016 | 撤回项必须可查：撤回清单入台账，第五态 `withdrawn` 必带 `why-risk-gone:` | adopted | `docs/helixECO/consensus-ledger.md::withdrawn` |
| C-017 | 撤回：break-glass（它是被消灭的旁路换了个持有人） | withdrawn | why-risk-gone: 「被约束者不能拥有解除约束的权限」仍然成立；复活须先证「agent 无法自我触发该通道」 |
| C-018 | 撤回：审计影子期（含灰度期 / 试运行 / 观察期任何别名） | withdrawn | why-risk-gone: 加事件类型落 `payload.kind` ⇒ 零迁移 ⇒ 无不可逆风险需要影子保护；改名不算证据 |
| C-019 | 撤回：撤回清单只写在对话/ROAD 文档里 | withdrawn | why-risk-gone: 本台账已存在且判据可跑；只有当台账再次失效才需重建该结论 |
| C-020 | 撤回：「以 §9 为准」代替逐条裁决 | withdrawn | why-risk-gone: §9 就是被驳回那个错的产物；循环批准不可作为证据 |
| C-021 | 撤回：用新 ADR 杀掉 / 驳回 ADR-0007（应写 superseded 或补注） | withdrawn | why-risk-gone: ADR 批准即历史，只能被取代 |
| C-022 | 内容安全四动词：放行 / 拦截 / 打码 / 告警 / **未启用**（五个，第五个最常漏） | absent | revisit: 事件触发「Tuck 出站打码（说侧）开始实现」；现状：入站打码已实现，出站只有 demap |
| C-023 | 两轴拆分：发生自由度（想/说允许→做阻断）与内容控制（边界上打码/切除）不得压成一轴 | absent | revisit: 事件触发「GLOSSARY §0.5 按园丁裁定改写」 |
| C-024 | 「不存在」不许写成「待实现」 | adopted | `docs/helixECO/irreversible-actions.md::待定` |
| C-025 | 状态 SSOT：一份文档只允许一处给批准状态，其余位置只能引用 | absent | revisit: 事件触发「下一版共识转达文档起草时」（防 §0/§9 冲突复发） |
| C-026 | 待拍清单本身必须可枚举：条数由判据数出，且不得为 0 | absent | revisit: 事件触发「首次出现某轮待拍项从清单上消失」；现状靠人工逐条列表 |
| C-027 | 跨规范引用字段前，先确认该字段在本生态有落点 | adopted | `../anaphase-helix/docs/ci144-profile.md::本生态没有落点` |
| C-028 | 同名覆盖 = 静默失效新形态（目标在，但被同名者顶替）；抓到它的是豁免正样本 | adopted | `tools/check-source-language.py::bucket_of` |
| C-029 | CI-144 profile §2.1 **不采纳** PFP 的 `HARD_OVERRIDE`（灾难时无条件放行） | deviated | `../anaphase-helix/docs/ci144-profile.md::HARD_OVERRIDE` ；why: 它是「被约束者给自己开的放行通道」，与 ROAD-18 B-4 直接冲突；复活前提 = 存在物理执行面 且 来源不可伪造 |
| C-030 | 借外部协议词汇（`CRITICAL` / `HARD_OVERRIDE`）做生态动作判据 | rejected | why-never: 借了就要再做一次「协议枚举 ↔ 生态动作」的映射 = 第二份真相；生态自有清单才是单源 |
| C-031 | 把「聊过的都进台账」（产出即留痕，不做准入） | rejected | why-never: 那是把「读到空」翻转成「读进一切」，更坏的假绿；绿必须来自区分力 |
| C-032 | 源代码 + 注释英文（C-013）：`Tuck/crates/tuck-core/tests/financial_hitl_forensic.rs` 与 `financial_hitl_acceptance.rs` 曾是中文（107 + 38 行） | adopted | `../Tuck/crates/tuck-core/tests/financial_hitl_forensic.rs::no_test_fixture_may_encode_break_glass` |
| C-033 | 预期红必须具名：判据红着进仓/进 CI 时，红的理由要写在入口旁边（清单只许缩短，禁 `#[ignore]`） | adopted | `../Tuck/crates/tuck-core/tests/EXPECTED-RED.md::EXPECTED-RED` |
| C-034 | 「冻结」= 我不动它；「没动」≠「它没变」 | adopted | `../thinking/phyt-DNA的任务编排思路/GLOSSARY.md::3.13` |
| C-035 | 两物一名必须拆（K23：`NeedHumanConfirm` 触发侧 ↔ `HitlRequired` 终局） | absent | revisit: 事件触发「B2 的 `NoResponder` 落地时同批拆」；现状：仍是终局拒绝 |
| C-036 | 观察态 ≠ 授权态（候选 ≠ 已授权之外的第二同族） | absent | revisit: 事件触发「反射学习闭环动工（C1）」；现状：无观察态概念 |
| C-037 | 锚定/签名链只增不改前像（改名必断指纹） | adopted | `../Tuck/docs/decisions/ADR-0007-audit-event-vocabulary-lives-in-payload.md::D2` |
| C-038 | C3 判据 A 用 anaphase 本地形态；**B1 落地时必须收敛成一套**（两份分类并存 = 第二份语义） | absent | revisit: 事件触发「B1（Tuck 判定 / anaphase 执行）落地时」；B1 的改动必须触碰本行 |
| C-039 | 不可逆清单数据在 helix-mind、判据在 anaphase ⇒ **跨仓引用 + 校验存在与版本哈希**，禁止内联副本 | adopted | `docs/helixECO/irreversible-actions.md::草稿` |
| C-040 | C3 接线的**当前真值**：`I-1..I-7 一律拒绝`，**不是**「无授权才拒绝」（「已授权」状态依赖 K23 拆分） | absent | revisit: 事件触发「K23 两物一名拆成 Pending{token} + Reject」；代码注释已写死同理一句 |
| C-041 | N 层欠账：判据 A 是生态级变更（改「做」的边界），A 层与 D 层已更，**N 层未动**（原则 10：三层同时更新） | absent | revisit: 事件触发「人类裁定是否进方向锚 `center/SESSION-DAG-IS-THE-CENTER.md`」；`docs/VISION.md:37` 为原则出处，改动需等量替换 |
| C-042 | `tools/expiry-census.py`（豁免有效期判据）**零调用点**：只在文档里被提到，任何脚本/CI 都不跑它 | absent | revisit: 事件触发「豁免机制下次到期前」；读数：`grep -rn 'expiry-census' --include=*.sh --include=*.yml .` ⇒ 0 命中（仅 .md 提及）⇒ 过期豁免只能被线预算判据顺带撞出 |
| C-043 | 跨仓判据的两个读空口子：`git diff --name-only` 不带范围只看未提交改动；CI 单仓检出没有兄弟仓 ⇒ 「根因文件是否被触碰」恒读不到。[revisit: **任何跨仓判据改动时** —— 教训类，永不删除] | adopted | `../Tuck/tools/expected-red.py::def touched_files` |
| C-044 | 跨仓/跨层"根因文件是否被触碰"必须**按仓选池 + 后缀匹配**：纯后缀会让 `anaphase-helix:src/hitl.rs` 满足 Tuck 的 `src/hitl.rs`（两仓同名文件）⇒ 绿得没道理。[revisit: 任何 expected-red 名单/路径改动时] | adopted | `../Tuck/tools/expected-red.py::def touched_files` |
| C-045 | **空名单必须判成功**：把"清零"当故障 ⇒ 压力变成"留一条假条目"，而假条目正是这套机制要防的东西。[revisit: 任何 expected-red 名单/路径改动时] | adopted | `../Tuck/tools/expected-red.py::def judge` |
| C-046 | **B1 裁决（2026-11-01，据实测）**：Tuck `HumanConfirmGate` 零生产调用者，anaphase `ApprovalOutcome` 已是四值闭集 ⇒ **Tuck 判定 / anaphase 执行**；Tuck 侧 gate **废弃，不接 `router.rs:39`**。★ 实测：anaphase 的 `Unavailable` 原文是「**没有应答者或应答者失败**」= **合并语义**，与决策 (a)（窄语义）冲突 ⇒ B2b 迁移**必须收窄，不许沿用**（会让 anaphase 既有测试变红，属预期成本）。；★ 读数（2026-11-02）：anaphase 侧 `ApprovalOutcome` **有生产调用者** —— `src/run_cycle/safety_gate.rs:83-92` 逐值匹配，`admit()` 由 `src/run_cycle/mod.rs:1137` 与 `:1242` 真实调用 ⇒ B1 不是"从一扇死门换到另一扇死门"。[revisit: 任何 HITL 路由/状态改动时；另：若 anaphase 执行侧届时不可达 ⇒ 重评是否保留 Tuck 侧 gate] | adopted | `../anaphase-helix/src/hitl.rs::enum ApprovalOutcome` |
| C-047 | **「空 / 缺席」在同一轮里被处理错三次**：① 空名单 = 故障（清零被惩罚 ⇒ 逼人留假条目）② 无收据 ⇒ `max([])` 崩溃（"没有收据"报成"工具坏了"）③ 外部命令 `rc=127` 不可量却当失败/当绿。三次同族：空集被当成**异常 / 0 / 失败**，唯独没被当成「空」这一独立事实。[revisit: **任何新增或修改判据入口时**（`rings*.json` / `expected-red.list` / `ci/*.py`）—— 旧写法"任何处理集合/收据/退出码的代码路径改动时"几乎命中一切，等于不会响] | adopted | `../Tuck/tools/expected-red.py::def judge` |
| C-048 | **读数更正两处**：①「台账 revisit 363 处 / 消费脚本 0 个」是未核引用 ⇒ 实测 `grep -c revisit` = **21**（带 revisit 的条目行 20）；② 「1 个消费方」**也是假的** —— 那唯一命中是 `anaphase-helix/ci/check_ci144_profile.py:172` 的**文档字符串提到台账名**，它读的是四列结构，**不读 revisit 字段** ⇒ **revisit 消费方 = 0**。⇒ 结论不变但更强：记了，没人消费，且 `governance/triggers.toml` 只装了 6/20 ⇒ lint 一接就会红 14 条（须先补齐或标"纯文档不自动触发"）。[revisit: **任何新增或修改判据入口时**（`rings*.json` / `expected-red.list` / `ci/*.py` / `governance/triggers.toml`）] | adopted | `governance/triggers.toml::C-047` |
| C-049 | **kernel 里 `urgency` 已存在，故不加 `blocks_decision_of` / `cost_grows`**（勿增实体）：`kernel.py:107` 落 `urgency`、`:735` selftest 已用 `urgency="P2"`、`NO-REVISIT-ON` 在 `:481`，selftest `:739` 已有"缺 revisit-on 也算违规"。⇒ 正确形态 = `triggers.toml` 每条注册成 finding（`revisit_on` + `urgency`）⇒ `overdue()` 自动响；**唯一要补的是** `schedule()` 不看 urgency、`overdue()` 无 CLI 入口。[revisit: 任何 kernel scheduler/CLI 改动时] | adopted | `../thinking/phyt-DNA的任务编排思路/kernel.py::urgency` |
| C-050 | **生产上曾生效的合并语义，已收窄（2026-11-03 更新）**：原记录「anaphase `Unavailable` = 没有应答者**或**应答者失败；Tuck 侧窄语义 `NoResponder` 生产调用者为 0」。B2b-1 已把 `Unavailable` 收窄为「只指没人」、`Err` 落 `Rejected`；B2b-2 已把 Tuck gate 标废弃；B2 判据已迁到 anaphase（生产侧只剩一份语义）。★ 原 revisit 触发条件已满足，故本条转为历史记录，不再等 B2b。[revisit: 任何 HITL 状态/路由改动时] | adopted | `../anaphase-helix/src/hitl.rs::enum ApprovalOutcome` |
| C-051 | **判据工具自身的改动，必须过与新增判据同等的 mutation 验证**：C-045 的修复只跑了「复原后 rc=0」，没人跑「改坏后是否 rc≠0」⇒ 装进一个"套件根本不跑"的洞（mutation 第一次真跑就抓到）。[revisit: **任何 `expected-red.py` / `verify.sh` / `rings*.json` 改动时**] | adopted | `../Tuck/tools/expected-red.py::def judge` |
| C-052 | **空集静默第四次**：`kernel.py --status` 的 `if fnd:` 守着输出 ⇒ 台账为空时什么都不打印，与"没有入口"不可区分。已改无条件打印「登记项 0 条」。（前三次：空名单判故障 / `max([])` 崩溃 / `rc=127` 不可量）[revisit: 任何处理集合 / 收据 / 外部命令退出码的代码路径改动时] | adopted | `../thinking/phyt-DNA的任务编排思路/kernel.py::登记项 0 条` |
| C-053 | **「存在即合规」的判据是伪证生成器**：按字面规格（文件存在即可）实现 DEATH-CERT 判据，补 4～6 份**空文件**即转绿，而 `DEPRECATE.md:30` 要求 8 个字段、`:33` 说「不合规的退役写成成就是伪证 = I2 红线」。⇒ 判据必须查**内容非空**，不是查存在。[revisit: 任何 `ci/*.py`、`tools/check-*.sh`、`tools/expected-red.py` 改动时] | adopted | `../phyt-DNA/DEPRECATE.md::死亡证明（强制）` |
| C-054 | **分母按位置取 = 误伤**：`archive/deprecated/*.md` 有 6 份，其中 `kind: plan-done-archive` 与 `kind: truth-source-removal-record` **不是退役记录** ⇒ 按目录 glob 取分母会红 6 条（其中 2 条不可归因）。正确分母 = `kind: deprecation-record`（4 条），id 取 frontmatter 的 `deprecated:`。[revisit: 任何 `ci/*.py`、`tools/check-*.sh`、`tools/expected-red.py` 改动时] | adopted | `../phyt-DNA/archive/deprecated/PLAN-done-2026-10-12.md::plan-done-archive` |
| C-055 | **结构 vs 判据的裁决（实测，2026-11-03）**：DEATH-CERT 能不能靠结构消灭？**当前不能** —— `grep -rln 'DEATH-CERT' --include=*.sh --include=*.py` ⇒ **0 命中**，即「退役」是**手工多步动作**（移文件 + 改 frontmatter + 写指针 + 写账本），**没有唯一漏斗**，结构上无处挂第二个产物。⇒ 结论：先写判据（分母按 `kind: deprecation-record`、查 8 字段非空、分母 0 与目录缺失皆红）；**将来若建 `tools/deprecate.sh` 作为唯一入口，这条判据可降级为结构**。`[revisit: 任何 ci/*.py、tools/check-*.sh、tools/expected-red.py 改动时]` | adopted | `../phyt-DNA/DEPRECATE.md::死亡证明（强制）` |
| C-056 | **不编译的 mutation 不是红，是空转**：B2b-3 判据前两次"mutation 没红"的根因是改法让代码编译不过（删 `Cancelled` 臂 ⇒ 匹配非穷尽 E0004），测试二进制从未用变异后源码跑过；改成把该臂换成 `_ =>`（保持可编译）才真红。⇒ 「测试跑了并通过」≠「测试对着变异源码跑了」。[revisit: 任何 mutation 验证或判据改动时] | adopted | `../anaphase-helix/tests/approval_outcome.rs::the_closed_set_is_consumed_by_the_execution_gate` |
| C-057 | **B2 收口 ≠ HITL 可用（必须每次一起说）**：`HITLApprover::default()` 没有应答者 ⇒ 全部高风险动作落 `Unavailable` ⇒ **fail-closed 全拒绝**。这是**安全**的，也是**已知**的：不是"HITL 在工作"，而是"没有 HITL，所以一律拒绝"。要让它真的能工作，缺的是**应答者注册**（B2 只保证「没人」与「有人没答」可区分）。[revisit: 任何 HITL 接线或应答者注册改动时] | adopted | `../anaphase-helix/tests/approval_outcome.rs::the_four_outcomes_are_reachable_and_pairwise_distinct` |
| C-058 | **脚本报错而判据仍绿**（读数，2026-11-03）：`phyt-DNA` 的 `check-pool.sh` 跑出 **3 行 `fatal: -e option … empty (sub)expression`**（stderr），**rc 仍为 0**。⇒ 子命令失败被吞掉，判据在"有错但绿"的状态下发绿。未定位到具体调用点（只登记，不展开）。[revisit: 任何 check-pool / ci 脚本改动时] | adopted | `../phyt-DNA/tools/check-pool.sh::REG=` |
| C-059 | **`--selftest` 绿 ≠ 真跑绿**：`check-pool.sh:50` 只跑 `regex-census.sh --selftest`（rc=0），而 `:49` 的真跑才是会出问题的那条（本地实测：真跑 rc=0 却打出 3 行 `fatal: -e option … empty (sub)expression`）。⇒ 判据必须验**「这条要跑的那次」**，不是「同类工具的样本集」。[revisit: 任何 `ci/*.py`、`tools/check-*.sh`、`tools/expected-red.py`、`phyt.yml` 改动时] | adopted | `../phyt-DNA/tools/check-pool.sh::REG=` |
| C-060 | **`commit -m "…"` 双引号会把 `${var}` 展开成空串**：写进提交信息的技术文本会被 shell 吃掉（本轮实测：标题里 `\${var}` 变成空白）。⇒ 提交信息里出现 `${…}` 必须用单引号或 `-F` 从 heredoc 读。[revisit: 任何 git commit 写法变更时] | adopted | `../phyt-DNA/tools/deprecate.sh::参数不全` |
| C-061 | **`ADR-20261012`「隔离夹具」成立条件 = 必须落在 git 工作树里，不是 /tmp**（四形实测）：① `/tmp/pt2`（decisions+archive 齐全）⇒ rc=2，红因 `不在 git 工作区（出生日/证据不可量）`；② 删 `/tmp/pt2/archive` ⇒ 同一条红（不是那 4 条指针）；③ `/tmp/wt`（自己 `git init`）⇒ 红因换成 `scanned=0 · 无一门命中 ⇒ 覆盖面为零`(rc=4)；④ **`git worktree add /tmp/wtf HEAD` + 删 `archive/` ⇒ rc=2，且精确点名那 4 条** `ADR-20261009-layer1-total-under-280-lines` / `…-lesson-must-be-replayed` / `…-readme-must-carry-the-on-demand-pointer-block` / `ADR-20261011-layer1-budget-is-attention-not-maintenance`。⇒ **夹具终于能被真读且真会红**（ADR-20261012 的 unproven 可转正）；绊住它的从来不是 `:56` 的路径，而是 **git 边界 + applies-to 覆盖**。[revisit: 任何 check-pool / ADR-20261012 夹具改动时] | adopted | `../phyt-DNA/tools/check-pool.sh::POOL_PATHS` |
| C-062 | **HITL 延后期的三条纪律（含撞墙禁令）**：① **不许 break-glass / 豁免 / 事后补批** —— 永远拒绝的门会产生"缓存/共享首次批准"的组织压力，而那恰好废掉 `AllowedOnce`（一次授权）② **回归触发条件**：合拢完成 **或** 某类动作撞门累计 ≥ 50 ⇒ **必须**回来做应答者注册（不许变成"永远在下一步"，B2b 推迟六轮即此）③ 四态计数 ≠ HITL 可用：`[1,1,1,1]` 只证明状态机对，不证明门后面有人。★ **前置（2026-11-03 补）**：`≥50` 这条硬触发**以持久化落地为前提** —— 事件环不落盘（C-064）⇒ 累计值重启归零 ⇒ 在持久化落地前，触发**只用「合拢完成」**，`≥50` 不具备可判性。[revisit: 任何 HITL 状态/路由/计数器改动时] | adopted | `../anaphase-helix/src/hitl.rs::HitlCounters` |
| C-063 | **A4 三时钟（裁定 2026-11-03）**：① 撤销**不设 TTL** —— 撤销是状态变更，不是租约；② 授权 TTL（5min one-shot）**绑定 RE，不新建第二个时钟** —— 两个新鲜度会漂移（`the_two_defaults_must_not_drift_apart` 投影后恒绿那次）；③ 等人时限**按风险档分档**，`Catastrophic` **不等待、仍 fail-closed**。★ **软登记**：`risk_tier` 在 Tuck 的 PFP 里、anaphase 本层取不到（C-046）⇒ ③ **目前只是裁定，不是可落地状态**，跨仓取值完成后才可实施。[revisit: 任何 HITL 时效/RE 轴改动时] | adopted | `../anaphase-helix/src/hitl.rs::AllowedOnce` |
| C-064 | **事件环不落盘**（读数，2026-11-03）：`grep -rn 'to_jsonl' src/` ⇒ 只在 `src/events.rs` 的测试里出现；`events_log_path` 只被 `health.rs` 检查与 `config.rs` 声明，**没有任何写盘点**。⇒ 每周期那行 `hitl` 读数仍在内存，**重启归零** ⇒ 「持久化」**未**被结构解决，队列项保留（不是重复记账）。[revisit: 任何事件环/落盘改动时] | adopted | `../anaphase-helix/src/events.rs::fn to_jsonl` |
| C-065 | **我自己"信息仍完整落入 commit"是假读数（实测推翻）**：`git log -1 --format=%B | grep -c revisit` 在 anaphase 那条带 `[revisit: …]` 的提交上 ⇒ **0**。⇒ commit body 里的方括号文本**没有落进提交信息**，而我当时报"仍完整"。⇒ 这是 `C-060`（`commit -m` 双引号吃特殊字符）同族**第四次**，且这次是**被读数推翻的断言**。[revisit: 任何 git commit 写法变更时] | adopted | `../Tuck/tools/expected-red.py::def judge` |
| C-066 | **合拢的定义（写死，防止变成第二个 B2b）**：合拢 = **一屏读数达标**；**队列尾部项不阻塞合拢**（7 环 READY 是"合拢后做什么"的门槛）。可复跑输出必须把 K32 两条 caliber 红写成**已知基线**，否则一屏永远带红、判不了完成。[revisit: 任何"合拢/收口"定义或那一屏内容改动时] | adopted | `../Tuck/tools/expected-red.py::def judge` |
| C-067 | **C-062「回来做应答者注册」的确切含义**：合拢完成唤回的是 **HITL 观测/就绪评估**，**不是立刻实现**；实现由撞门数据触发。⇒ 顺序 = 合拢（不阻塞）→ 观测态 → **持久化先落地**（否则 ≥50 不可达，C-064）→ 真实授权需求出现 ⇒ 才实现注册。[revisit: 任何 HITL 观测/实现边界改动时] | adopted | `../anaphase-helix/src/hitl.rs::HitlCounters` |
| C-068 | **C-060/C-065 族第 4 次 ⇒ 升硬（机械判据，不是"不再靠记"）**：`tools/hooks/commit-msg` 新增方括号配对检查（`tools/hooks/check_brackets.py`），失衡即拒。实测：失衡消息 rc=1、配对消息 rc=0。[revisit: 任何 git commit 写法变更时] | adopted | `../helix-mind/tools/hooks/check_brackets.py::sys.exit` |
| C-069 | **合拢由人签，不由屏自签**（`phyt-DNA/DNA.md:44` 守卫不自签 · `SPEC.md:112/228` 代行结论按例不可自签）：屏只能判**各分项达标**；"可声称合拢"这一句必须由人签。⇒ 我此前说"这是屏自己判的"踩了这条基因。★ **signed（2026-11-03，园丁）** ⇒ 落成 `governance/signoff.toml:signed=true`，屏读它、不自签。[revisit: 任何"合拢/达标"结论的产出方式改动时] | adopted | `governance/signoff.toml::[convergence]` |
| C-070 | **屏的三条补挂（2026-11-03）**：① 排除 `ledger/hits-*.jsonl` 已补**负样本**（在 Tuck 造一个非豁免脏文件 ⇒ 屏 rc=1，复原 ⇒ rc=0）；② 队列 6 条 blocked **逐条具名**（1 条 `red-or-dead`/mutation 未验证 + 5 条 `missing`/无收据 + 1 条 `upstream-not-done`）⇒ 空 ready 不是"没事做"，是"未跑"；③ 屏是**快照**，收据 7 天过期 ⇒ 复跑触发 = **每次 `kernel --run` 之后 / 每交付一批时人工跑一次**（谁跑：维护者；STALE 会自己现形，见屏③）。[revisit: 任何 convergence-screen / kernel 收据机制改动时] | adopted | `../helix-mind/tools/convergence-screen.sh::ledger/hits-` |
| C-071 | **`check-pool:30` 空集修法已落地（`phyt-DNA 5f017fa`）**：空目录 ⇒ rc=4 UNMEASURABLE / 目录不存在 ⇒ rc=2 / 默认 41 份 ADR ⇒ rc=0；按 `upstream-manifest.sh --write` 正门重签引擎清单 + `check-baseline.sh --update`。★ **我先把「冻结」误读成禁令、把可做的工作回滚了一次** —— 台账 C-034 的定义是「冻结 = 我不动它；没动 ≠ 它没变」，是自律不是禁令；`--write` 一直是维护者正门。[revisit: 任何"某面不能动"的判断 —— 先去该面脚本文件头找正门] | adopted | `../phyt-DNA/tools/check-pool.sh::UNMEASURABLE` |
| C-072 | **「让状态不存在」只在"被指对象不可变且可获取"时成立**：实测 driver 无 remote ⇒ `git cat-file -e <driver-sha>` 在 Tuck 里 **rc=1**（对象不在本地库）⇒ 跨仓锁 sha 的指针**打不开**，除非面板先**发布**（属升级②）。⇒ 吸收其原则（不可变事实不装心跳/不设 TTL），驳回「把 L1/L2/L3 搬进面板 + 各仓 README 只留一行 sha」：① 面板未发布 ⇒ 指针结构性不可解析；② 面板文档锁 sha ⇒ 变成「快照被读成现状」（C-066 同族），而 docgen 的源是**可变量**（实测 0.04s），本就不该改成 pin。 [revisit: 面板仓建立 remote 且有人负责发布时 / 任何"跨仓锁 sha"提议] | deviated | why: 只吸收原则，形态驳回 · `../thinking/phyt-DNA的任务编排思路/tools/docgen.py` |
| C-073 | **接线要按"真跑"计数，不按"写了 step"计数**：`check-terms.py` 已进 CI（每次真跑，真词表违规即 rc=1）；但 docgen 在 CI **恒 SKIP**（Actions 只 checkout 本仓 ⇒ `../thinking/…` 恒不存在）⇒ 恒 SKIP 的 step 是「绿着守非生产对象」，已改成具名 `UNMEASURABLE` 文本，docgen 的真实消费方是**读时**（屏 + docgen.py）。★ 另修：队列引用判据原只守路径不守符号（`::symbol` 是非捕获组 ⇒ 把 `hitl.rs` 里 `ApprovalOutcome` 改名仍绿）⇒ 已改为捕获组 + 唯一定义行断言，mutation 实测红。 [revisit: 任何 CI step / docgen / 队列引用判据改动时] | adopted | `../anaphase-helix/ci/check_ci144_profile.py::def check_queue_refs` |
| C-074 | **H0=A2 已落地**：`governance/managed-naming.toml` 列可枚举表面（代码 `pub enum` + 对应 `term`），`check-terms.py --naming` 判四条：清单为空 ⇒ H0-D 红（分母 0）· 路径不存在 ⇒ H0-P · 符号不在唯一定义行 ⇒ H0-E · term 不在词表 ⇒ H0-T。接线 pre-commit / CI / 屏三处。mutation 实测：加一条 `term=""` ⇒ H0-P 红。★ **存量 DEATH-CERT 按既有裁定走 B2**：`archive/deprecated/` 4 条退役记录在 `deprecate.sh` 漏斗之前产生，**不回溯、不动历史**，`deprecate.sh` 只管今后的退役。[revisit: 任何新增退役（须走漏斗）/ 清单新增表面时] | adopted | `../helix-mind/governance/managed-naming.toml::surfaces` |
| C-075 | **B 起跑第一条真实撞门数据（2026-11-04，复用既有采集通路，未加 CLI 面）**：① `anaphase --help` 只打印 `bound: no — /v1/bind/start to bind your human (HITL)` ⇒ **绑定端点存在但未绑**；② 二进制无常驻外的一次性运行入口（`src/main.rs:6` 只有 `AgentLoop`，`:17` 只认 `--config`）⇒ 采集走既有测试通路；③ 通路读数 8/8 通过，含 `the_counters_are_emitted_into_the_observable_stream`，并真实打印 `execution point refused: execution pipeline unbound: no tentacle endpoint configured`（fail-closed 在真实路径生效）；④ `phase=="hitl"` 那一行**未出现在测试输出**（断言可发射、不打印）⇒ **未取到 = 未取到**，不填空；⑤ `risk_tier` 具名 UNMEASURABLE（`hitl.rs:213`）。命名：通路叫 **cycle-runner / 采集夹具**，不叫 harness（一词一义，不进 terms）。[revisit: 事件环落盘（C-064）落地时 / 需要 ≥50 累计判据时] | adopted | `../anaphase-helix/tests/approval_outcome.rs::the_counters_are_emitted_into_the_observable_stream` |
| C-076 | **C-064「事件环不落盘」收窄为精确版本（2026-11-04 实测）**：仓里**有两套事件通路** —— ① `SessionEventStream`（`session_events/types_and_stream.rs:145`）**确实落盘**：每次 `emit` 都 `writeln!` 到 `{period_id}.events.jsonl`；② `EventRing`（`events.rs:40`）是**内存 `Vec` + cap，满了计 `dropped` 并丢弃**，而 `phase=="hitl"` 那行走的正是它（`run_cycle/mod.rs:716 emit_cycle` → `events`）。⇒ 准确说法不是「事件不落盘」，是「**HITL 计数行只进内存环，没镜像进落盘流**」⇒ ≥50 累计不可达。修法薄且单点：`emit_cycle` 里若 `session_events` 为 Some 就镜像一行（需事件类型位）；mutation = 跑两次 ⇒ jsonl 两行 hitl；删文件 ⇒ 零行可观测。[revisit: 实现该镜像时 / 任何事件通路改动时] | adopted | `../anaphase-helix/src/events.rs::struct EventRing` |
| C-077 | **C-076 的实测边界（2026-11-04）**：写入通路**只在测试路径验过**；生产路径默认**不落盘**——`config.toml` / `config.toml.example` 里 `session_events_path` 出现 **0 次**，`src/config.rs:401` 默认 `None`，只能靠 `ANAPHASE_SESSION_EVENTS_PATH`（`:475`）显式打开。⇒ 「≥50 累计可达」**降级为「写入通路已通（测试路径）」**；生产可达的前提是配置显式 opt-in + 真起服务跑一轮。另：`drive_mode_black_box` 的「end 关闭周期」红为**预存在**（`git stash` 在 HEAD 上复现：left `hitl` / right `end`），已随 `f8bdbc9` 前移 hitl 汇总结论修掉，golden `event_rows 7→8` 同批重基线。[revisit: 真起服务跑出第一行 hitl 时 / 改 session_events 配置默认值时] | adopted | `../anaphase-helix/src/config.rs::session_events_path` |
| C-078 | **真实周期取到 hitl 行（2026-11-04，B-2 形态：仓库 0 改动，env opt-in + /tmp）**：① `POST /v1/chat` 喂一轮 ⇒ `{"done":true,"success":true,"job_id":"run-6093bc1827d5bbb8"}`；② `{job_id}-p<period>.events.jsonl` 落盘，`grep -c 'phase":"hitl"'` = **1/文件**（两次真实周期各 1 行）；③ 首次尝试落空的原因是 **50061 被上一实例占用**（日志 `AddrInUse`，`lsof -t` 找到 pid 49367）⇒ 那一轮的 200/200 应答来自**没有开 session_events 的旧进程**，不是镜像失效。★ 同时收窄 `C-075`：所谓「起跑口不存在」不成立——**既有 HTTP 入口就在**（`/v1/chat` 等 12 个），当时只查了 CLI。⇒ `≥50` 累计**生产可达**（前提：env opt-in + 服务在跑）。[revisit: 任何 session_events / chat 入口改动时] | adopted | `../anaphase-helix/src/config.rs::session_events_path` |
| C-079 | **真实周期的事件流是「残的」：只有 3 行**（2026-11-04 实测，两份 jsonl 一致）：`seq0 assistant/reply` · `seq1 turn/end` · `seq2 check/status(phase=hitl)`；**缺** `turn/start` / `user/message` / `context/inject` / `assistant/think` / `assistant/attempt` / `tool/call` / `tool/result` / `verdict`（golden 里那 8 行齐全 ⇒ 测试路径有、服务路径没有）。⇒ 结论：**会话流在服务路径上是「迟到开启」的**，周期前半段的事件在流打开之前发掉（无文件 ⇒ 静默丢弃），所以落盘只剩尾部三行。**AG-UI 映射暂不开工**：连 `TEXT_MESSAGE_*` 的源事件都不在流里，画 adapter 就是对着残缺形状画。措辞收口：`≥50` = **写入通路生产可达；累计 / cap 边界待真实流量举证**。[revisit: 会话流改为周期开始时开启时 / 任何 AG-UI adapter 开工前] | adopted | `../anaphase-helix/src/run_cycle/mod.rs::fn mirror_hitl_line` |
| C-080 | **分界读数（真正的一轮，2026-11-04）**：内存环 `GET /v1/agent/events` = **8 行**（`begin×1 · state×5 · hitl×1 · end×1`，`dropped=0`）；同一轮落盘 `{period}-p<id>.events.jsonl` = **3 行**（`assistant/reply · turn/end · check/status`）。⇒ 周期**确实完整走过**（环里有 begin…end 全序列，非"路径不发前半段"）⇒ 落盘缺前半段的归因成立在**流开启时机**，不在"没发"。⚠️ 但两套读数是**不同词汇表**（环 = `StageEvent{phase:begin/state/end}`；流 = `session event{type:turn/start…reply}`）⇒ 8 vs 3 **不能直接相减**（"两个数只有在同一棵树上才能相减"），本条的结论只取自"环有完整 begin→end 而流缺 `turn/start`"这一对事实。四态计数本轮 = `allowed_once 0 · rejected 0 · cancelled 0 · unavailable 0`（**未走到授权段**：`NoToolNeeded` 直接完成）。[revisit: 前移 open 之后复测真实 jsonl 首行是否变为 turn/start 时] | adopted | `../anaphase-helix/src/run_cycle/mod.rs::fn run_cycle` |
| C-081 | **前移 open 的实验读数（2026-11-04）**：把 `SessionEventStream` 的开流从 Reasoning 前移到 `run_cycle` 周期入口（幂等，Reasoning 侧 `is_none()` 才开）后，**真实周期 jsonl 仍是 3 行、首行仍是 `assistant/reply`，无 `turn/start`** ⇒ 前移**未改变落盘结果**。读数为数据非失败：`turn/start` 的发射点在 `run_cycle/reasoning.rs:208 emit_period_start`，即**流内事件由 Reasoning 段自己决定何时开始**，与"文件何时打开"是两件事 ⇒ 「路径本就不发前半段」这一支成立的可能性上升，需下一步用 `emit_period_start` 的调用条件（是否仅在 non-structured / 有 memory 时）来判定。[revisit: 查清 emit_period_start 的调用条件后] | adopted | `../anaphase-helix/src/run_cycle/reasoning.rs::emit_period_start` |
| C-082 | **真因是 `open` 覆盖而不是开得晚（2026-11-04，一次改动验证）**：`types_and_stream.rs:145 open()` 用 `create(true).write(true)` ⇒ **写入位置从 offset 0 起**，同一 period 一个周期内被打开多次（周期入口 + Reasoning 兜底）⇒ 后开的句柄**覆盖**先写下的行，文件只剩「最后一次 open 之后」的 3 行。⇒ 改成 `append(true)` 后**真实一轮**：`turn/start · user/message · context/inject · assistant/attempt · assistant/reply · turn/end · check/status` = **7 行、首行 turn/start**（改前 3 行、首行 assistant/reply）。`open_append` 的文档早就写明同一事故（ADR-0048 §319）——这是**同一事故的第二处**。★ 方法论：`A/B` 两候选（构造顺序 / 实例不同）都不必成立即可解释现象；判别器 = 「清空目录 + 唯一 job_id」（排除旧文件）+ 「open 是否 append」（读文档即得，不必改代码）。[revisit: 任何 events 流写入路径改动时] | adopted | `../anaphase-helix/src/session_events/types_and_stream.rs::open` |
| C-083 | **界面地基反向 mutation（2026-11-05）**：把同生态位的终端多路复用器当**镜子**而非依赖，吸收三条可红变异、驳回一条反模式。吸收：① 帮助面板必须由**同一份 keymap 数据**生成（换 keymap ⇒ 面板同变、事实层零改动）；② `detach ≠ stop`（关界面进程仍跑，`stop` 才杀）；③ 新项目**零改动**接入（接第 2 个项目 diff = 0）。驳回：**「认不出的提示版式静默归为一个状态」** —— 与我们 `UNMEASURABLE` 三态 / 读到空具名红直接冲突，照抄即引进假绿家族（`AddrInUse` 被 200 掩盖、`NoToolNeeded` 空分母同族）。判据方向改为：**喂陌生版式 ⇒ 必须具名 UNMEASURABLE；归 idle 即红**。★ 不新增格子、不改路线图数字、不引外部运行时、不新增状态权威（`P0d` 一字段一写入者仍是尺子）。[revisit: 任何界面 keymap / 提示版式解析 / 项目注册表改动时] | adopted | `../helix-mind/docs/helixECO/execution-queue.md::界面三层` |
| C-084 | **「授权段为何不可达」具名结论（2026-11-04 真跑一次）**：给一个**明确要求用工具**的输入（`Use the numbers tool to compute 7^9`）⇒ `/v1/chat` 返回 `{"done":true,"impasse":true,"success":true,"reply":"","reason":"impasse"}`；真实 jsonl 7 行里 `assistant/reply` 的 `text=""`、`turn/end` 的 `verdict=null`、**零条 `tool/*` 事件**、四态计数全 0。⇒ 授权段不可达的成因**不是**「模型判断不需要工具」：是**推理适配器产出空回复 ⇒ 周期以 `impasse` 结束**，工具调用根本没被组装，而 HITL 门挂在"工具调用被组装之后"⇒ 结构上不可能触发。（前 6 次读到的 `NoToolNeeded` 是另一条 reason，两种都不经过工具组装点。）[revisit: 推理适配器能产出非空 tool_calls 时 / 任何 HITL 门位置调整时] | adopted | `../anaphase-helix/tests/approval_outcome.rs::the_four_outcomes_are_counted` |
| C-085 | **根因再上游一格：推理上游未配置（env-only），不是"模型判断不需要工具"**。真跑读数：`ANAPHASE_REASONING_ENDPOINT=http://127.0.0.1:19999 ANAPHASE_REASONING_MODEL=stub` ⇒ `impasse:false · success:true · reason:"completed"`，jsonl **10 行**（首次出现 `assistant/think`·`attempt`·`usage`）；配置事实：`src/config.rs:390` 默认 `None`，只能靠 `ANAPHASE_REASONING_ENDPOINT`（`:467`），`config.toml` 里没有这一行。**收窄但不推翻 C-084**（空回复 ⇒ 工具未组装 ⇒ 门在组装之后仍成立）。★ 计数口径：本次是**桩诊断跑**，不计入生产周期（第 7 次仍标探针）——不同来源的数不相加。★ 撤销「造不可逆 tool_calls 探针」这一刀（**取消，不是挂起**）：① `0 轮` 是 `bound: no` + 无 tentacle + `risk: high` 豁免下的**结论**，不是缺口；② 拿不可逆类别当探针违反「不试错」分级，边界被先例磨薄；③ `unavailable≥1` 在门没开时本就是预期值，桩造出来净信息 0，属「为产读数而造跑」第五次换装。`numbers` 不触发 HITL 门 = 判据正常工作，不是待补的洞。[revisit: 真实推理上游被配置并产出非空 `tool_calls` 时 / jsonl 出现 `tool/call` 行时] | adopted | `../anaphase-helix/src/config.rs::reasoning_endpoint` |
| C-086 | **独立 WebUI 退役完成（死亡证明转正式，2026-11-05）**：三层前置各自有红有绿后执行删除。读数：`Cellrix` PRE sha `dc31969` / web **1396 文件 18M** → POST **0 文件**（commit `725c66f`，`[large]` 标记过门）；删后 D1/D2 `rc=0`（`d1_d2_check.js`）· D3 `rc=0`（6 行对照，baseline 冻结 `269f2b7e`）· `web_removal_probe rc=0` · `l1_manifest_test rc=0`（核心目录改 `protocol`）；三层反样本仍可红：删 `turn/end` ⇒ `rc=1`、`metadata` 多键 ⇒ `rc=1`、baseline 缺失 ⇒ `rc=4`。四处引用同批改（`ci.yml` / `determinism.sh` / `l1_manifest_test.js` / `d3_compare.js`），workspace `members` 移除 `web`。[revisit: 任何 UI 重建提议 / 恢复 web 目录时] | adopted | `../Cellrix/docs/deaths/DEATH-CERT-standalone-webui.md::正式` |
| C-087 | **CI 长期红的四个根因（2026-11-16，全部修毕 ⇒ 六仓 success）**：① `jobs=0` 是 **workflow YAML 无效**（`run: echo "…: …"` 的 `: ` 被当映射），不是测试红；② 改了被指纹覆盖的文件未重签 ⇒ 走维护者正门 `--write`；③ 300 行三无阈值被造成门 ⇒ 删 `--budget`，只报数 + ratchet 判增长；④ **单仓检出被当成多仓违规**（连红四次）：判"仓不存在"要看**磁盘**而非兄弟仓计数（`repo_dirs()` 会注入 self alias，CI 工作区还可能有陪衬目录），仓目录不存在 ⇒ 不可验 ⇒ 具名 `UNMEASURABLE`；仓在但无该 ADR ⇒ 真违规。读数：单仓 clone rc=0 且打印 UNMEASURABLE 144 · `mkdir` 空 Cellrix ⇒ rc=1（106 处悬空节号点名）· 删掉 ⇒ rc=0。**helix-tentacle「no runs」按本口径记为 UNMEASURABLE（无 workflow ⇒ 无对象可跑），不算缺口、不补门、不扩 CI 覆盖率**。[revisit: 任何 CI step / 跨仓判据 / 阈值改动时] | adopted | `../helix-mind/docs/helixECO/observations/2026-11-16/ci-red-root-causes.md::四个根因` |
| C-088 | **L2 证轨接入闭合（owner 2026-12-16 签）**：真上游一轮重跑 —— llama-swap coder-3b @127.0.0.1:8080（预热 22.5s）→ tentacle gRPC 50051（fixtures 5/5）→ anaphase 50061（helix-mind 50052 未起，health 的 mind=false，不影响工具轮）；`job_id=run-605c9e5003508d92` · tape 15 行 · `model=coder-3b` · `verdict=Met` · `tool/call=1` · `tool/result=1` · `turn/end.success=true`；同 tape `bin/agui` 8 条标准事件；`d1_d2_check.js` rc=0（官方副本 schema `4b5c93226838a0e7`）；`l2_casefile.js` rc=0（`selection=expect:run-605c9e5003508d92`，选中边 5 条）；`d3_compare.js` rc=0（5 项对得上 + 1 项具名缺口 `unselected_reason`）。证据：`/tmp/l2`（临时；本轮重跑读数见观测 `docs/helixECO/observations/2026-12-16/convergence-instruments-and-real-cycle.md`）；另 11-18 首绿读数在 `observations/2026-11-18/first-green-cycle.md`。owner 原文「我接受你的建议!签!」；queue 的 L2 行已删除。[revisit: 任何 L2/证轨闭合判据或真链路径变更时] | adopted | `../helix-mind/docs/helixECO/observations/2026-12-16/convergence-instruments-and-real-cycle.md::L2` |
| C-089 | **D3 对照收口（owner 2026-12-16 接受建议）**：不补 tape 的 `unselected_reason` 字段（该原因只有模型自述，不能进证据链）；D3 的收口口径改为「6 项逐条有交代（有 / 具名缺）」。现量：5 项对得上（选中边、时间/区间、用量、按 turn 索引、候选选择）+ 1 项具名缺（`unselected_reason`）；`d3_compare.js` rc=0（`/tmp/l2/case.json`）。**`web/` 终局验收未被本签覆盖，仍待 owner 终签**。[revisit: 任何 D3 记录面或对照口径变更时] | adopted | `../helix-mind/docs/helixECO/observations/2026-12-16/convergence-instruments-and-real-cycle.md::D3` |
| C-090 | **合拢一屏的口径澄清（owner 2026-12-16 接受建议）**：C-066 的「一屏达标」解释为 **fail=0 ∧ unmeas=0 ∧ 未闭合段=0**；未闭合段此前只打印、不进 rc，是假绿口；未闭合段>0 ⇒ 屏 rc=1 并打印「未达标（未闭合段 N 项）」。签收读 **queue**（唯一作数账，11-20 裁定），`signoff.toml` 仅作历史快照展示；queue 无「合拢签收」即失败。改动在 `tools/convergence-screen.sh`；本轮实测（修正后）：未闭合段 1 项（`web/`）⇒ rc=1。[revisit: 任何 convergence-screen 判据口径变更时] | adopted | `../helix-mind/tools/convergence-screen.sh::未闭合段` |
| C-091 | **`web/` 终局验收闭合 + 合拢签收（owner 2026-12-16 22:37 签）**：owner 原文「1. 签web! 2. 接受推荐A! 其它按照你的建议来!」；`web/` 行删除；三项全部闭合（L2 C-088 / D3 C-089 / web 本行）。依据：信息面读数 0 丢失（rebuildable 8 / UI 态 7 / 缺 tape 来源 0），C-086 死亡证明已正式；D3 按 C-089 以具名缺口收口。`conversation` 写方 A 已确认（Mind 写内容、anaphase 原样转运；实施未做，归 queue）。[revisit: 任何 UI 重建/恢复 web 目录或签收口径变更时] | adopted | `../Cellrix/docs/deaths/DEATH-CERT-standalone-webui.md::正式` |
| C-092 | **Lodestone 对话方式 + conversation 写方收口（owner 2026-12-17）**：owner 原话「aligned 允许 Helix 自己签，也允许人类再签」「像 calc 一样…Helix 调用工具完成确定性工作」「整理一下，收敛我们的结论，让我们继续推进」；结论：一次会话=一份 lodestone 文档；话题/片=根磁石；历史=WAL/time+DAG，当前态=Lodestone；L0/L1/L2；上下文只读当前态；阈值只提示，Helix 自签 aligned，人类补签可选（不做双签门槛）；确定性 ops 由 Mind 工具执行，anaphase 只转运；A 修订为 conversation(记录)+lodestone(上下文) 两线。原型见 scratch（未改 lodestone 两仓）；实施未做。[revisit: 若状态/签名语义或写方归属改动时] | adopted | `docs/helixECO/proposals/CONCLUSION-lodestone-conversation-2026-12-17.md` |
| C-093 | **跨会话记忆 + Helix 自己的长期主题卡（owner 2026-12-17 补充）**：owner 原话「Helix 可否实现跨会话的记忆获取的能力？」「Helix 有自己的生活，它的『话题』很多：社交网络（人物画像…）、自画像、工作、爱好」；结论：经历卡≠全部。经历卡=一次会话/经历；长期主题卡（自画像/人物画像/工作/爱好）为独立文档，跨会话存在、稳定 id/path；`library`+`index`+跨文档链接做枚举与跨会话读；人选优先，自忆召回候选须标注、不冒充选定；长期主题卡可链回经历卡/WAL；**不阻塞**既定 lodestone tool/自签闭环，但接口必须按 card id/path 存取，不能写死当前会话。见 §5。[revisit: 若长期主题卡目录/索引或召回规则改动时] | adopted | `docs/helixECO/proposals/CONCLUSION-lodestone-conversation-2026-12-17.md::§5` |
| C-094 | **层级术语纠正（owner 2026-12-17 指出）**：Helix-Mind 的层级是 **L0 基因锁 / L1 自画像 / L2 知识 / L3 经历**；不是 Lodestone 的读深。C-092/C-093 及已落实现曾把 Lodestone 读深也写 L0/L1/L2，属混称；自此文档/工具统一用 Lodestone CLI 的 **`lodes` / `lode` / `body`**（proto 字段 `depth`），不再用 L0/L1/L2 指读深。四层不变：经历卡=L3、自画像=L1、知识=L2、L0 不动；长期主题卡只是文档形态，不是第五层。[revisit: 任何题名/接口再引入层级简称时] | adopted | `docs/helixECO/proposals/CONCLUSION-lodestone-conversation-2026-12-17.md` |
| C-095 | **短引用（owner 2026-12-17 想法）**：LLM 不应背哈希/长 id；工具做类似“短链接”的解析。已落 lode 短引用 `@rN`：`add_lode`/`read lodes` 返回 handles，后续 `slug`/`topic` 可原样填 handle，Mind 解析回真 slug；`handles.json` 是别名登记表，**不是事实源**。card 短引用、time+DAG 边/事件引用尚未做。详见同日期观察 `lodestone-short-handles.md`。[revisit: 把 short handle 扩展到 card/边/事件时] | adopted | `docs/helixECO/observations/2026-12-17/lodestone-short-handles.md` |
<!-- profile-claims:end -->

## 当前读数（H0：我由哪条命令派生）

```
python3 tools/check-source-language.py
  scanned 28242 source file(s), 83 exempt, 28159 checked
  RED 13593 行（单位：行；分项见下，分项之和恒等于总数，按构造）
```

分项（2026-10-30，节选最大的几个）：anaphase-helix 2559 · Cellrix 3569 · helix-tentacle 1150 ·
helix-mind 1141 · commonintents 1059 · Glove 734 · thinking 705 · Cellrix update 594 · Tuck 482。

**`exempt 83` 已核对**：`find ./phyt-DNA -type f | grep -cE '\.(rs|py|go|ts|tsx|js|mjs|c|h|cc|cpp|sh|java|rb|kt)$'` ⇒ **83**，与该计数器相等。

**此判据故意未接 CI**：一次打红 13593 行会让所有仓常红 ⇒ 红失去信息量（C-004）。
接入条件（事件触发）：按仓降到可处理规模，或改为只判「新增/修改行」。

## §4.4 正交表 · 拆成独立三行（**允许写三行，不许合并**）

原来一格「金融 = HITL / 委托 / 2PC」把三样不同成熟度的东西并在一起。拆开：

| 项 | 状态（三选一，不许写「待实现」以外的含糊话） | 落点 |
|---|---|---|
| **2PC** | **已有协议落点** | CAPABILITY-13 §3（慢路径共识） |
| **HITL** | **形状未拆** | K23 两物一名：`Tuck::NeedHumanConfirm`（触发侧）↔ `anaphase::HitlRequired`（终局拒绝） |
| **委托** | **不存在** | 无代码、无协议、无判据。写「待实现」会让读者以为它在路上 |

⇒ 纪律：**「不存在」不许写成「待实现」**（已入册 C-024）。
⇒ 这三行的成熟度不同 ⇒ 它们**不能共用一句话描述**，否则最强的那一行会给最弱的两行背书。

## 覆盖率读数（2026-10-30，H0：见下方命令）

```
grep -c '^| C-' docs/helixECO/consensus-ledger.md          # 已入台账
```

台账 **28** 条。**已共识但未入台账的差额**——我要诚实说明：**我没有一份权威的「已共识清单」**，
所以这个差额**不可机械枚举**（这本身就是 C-026 那条的实例）。我能逐条点名的是**我记得住且能落到仓里的**，
下面这些**仍未入台账**，也就是说它们**正在腐烂**：

| 未入台账的共识 | 现在住哪 |
|---|---|
| 「冻结 = 我不动它；没动 ≠ 它没变」 | `thinking/.../GLOSSARY.md §3.13`（只在仓里，没进台账，所以没有触发条件） |
| 「存在性 ≠ 生效性」母题（七例谱系） | 同上 §3.12 |
| 「两物一名必须拆」（K23：`NeedHumanConfirm` ↔ `HitlRequired`） | helix-mind KNOWN_ISSUES K23 |
| 「判据要能红得有意义才配叫门」 | 同上 §3.17 + 台账 C-004 |
| 「观察态 vs 授权态」（候选 ≠ 已授权之外的第二个同族） | 无落点 |
| 「不借外部协议词汇做生态判据」 | 本台账 C-010 隐含，未单列 |
| 「锚定/签名链只增不改前像」 | Tuck ADR-0007 D2（有落点，未入台账） |
| 「先造判据看它红，再修，再看它绿」（K24 范式） | 本台账 C-003（已覆盖） |

**一条实测更正**：本轮之前台账读数 `deviated=0`，而 C-029 这条偏离**确实存在**（`ci144-profile.md` §2.1 自述「本条是对不可协商部分的显式偏离」）
⇒ **`deviated=0` 不是「本仓无偏离」，是「那条偏离没进台账」= 读到空的第 N 次**。补上后读数 `deviated=1`。

⇒ **结论**：台账覆盖率**不可测量**，因为缺一份「已共识」的权威清单。
在补齐清单之前，本台账**不能声称自己覆盖了全部共识**——它只覆盖「我记得住的那部分」。
这是本文件的**具名局限**，不是谦虚。
