# Helix 生态导航（ECOSYSTEM.md）

> **版本**：v1.99 ｜ **创建**：2026-08-30 ｜ **最后更新**：见正文最晚日期（2026-10-30，§9 生效）
> **性质**：Helix 生态唯一真相源（SSOT）｜ **维护者**：Jasonmilk / CommonIntents ｜ **所属方法论**：phyt-DNA v1.0
> **活文档政策**：v1.94（去除外部项目名号；逐版变更史见 `git log -- docs/helixECO/ECOSYSTEM.md`）

---

## 0. 工作区目录结构

```
~/Doubao/chats/Jasonmilk/           ← 固定工作区根目录（不按日期分）
├── BIND-19/                         ← 协议传输层（CI-144 家族核心实现；默认分支 v2.0-alpha，main=规范正文）
├── Cellrix/                          ← 展示层（空间语义终端 UI）
├── Tuck/                             ← 安全闸门（免疫系统）
├── anaphase-helix/                   ← 编排中枢（执行体）
├── helix-mind/                       ← 记忆中枢（潜意识核心）
│   └── docs/helixECO/                ← 本导航文档所在地
├── helix-tentacle/                   ← 工具执行（手）
├── HelixECO-Glove/                   ← 生态手套（原生系统适配层）
├── Helix-MCP-Learner/                ← MCP 消化器（MCP Server → Tentacle 插件）
├── FlowModus/                        ← 供应商池 + 路由（度量衡／判断点规则来源；Rust 工程在 `flowmodus-rs/`，ADR 自用 0100+ 号段）
├── lodestone-spec/                   ← 知识表示协议（v2.0-draft 磁石 DAG；v1.3 冻结）
├── lodestone-md/                     ← 协议参考实现（crate mddag，v2 线，零依赖）
├── phyt-DNA/                         ← 方法论体系（自生长方法论）
├── Helix-Callosum/                  ← ⚰️ 已归档（2026-09-06，DEPRECATE.md 见仓库；前缀稳定归 lodestone 投影 + FlowModus canonicalizer）
└── commonintents/                    ← CommonIntents 组织仓库集合
    ├── BIND-19/                      ← 协议规范（权威来源）
    ├── CAPABILITY-13/                ← 能力授权协议
    ├── INTENT-7/                     ← 意图语义协议
    ├── INTENT-7-SECURE/              ← 安全加密协议
    ├── PFP-xCF14/                    ← 物理特征协议规范（发布窗口）
    └── SAP-xCF14/                    ← 安全证明协议规范（发布窗口）
```

### 0.1 生态边界与优先级（2026-09-17 人类裁定）

| 类别 | 仓库 | 含义 |
|---|---|---|
| **生态专属** | `anaphase-helix`、`helix-mind` | **只为 Helix 生态服务**；不为外部生态做兼容设计 |
| **可具外部生态兼容性** | 其余全部（Cellrix / Tuck / helix-tentacle / FlowModus / HelixECO-Glove / Helix-MCP-Learner / BIND-19 / lodestone-* / phyt-DNA 等） | 可承载外部生态的对接与兼容 |

> **`Helix 生态优先`** 是裁决规则：外部兼容**不得以牺牲生态内需求为代价**；两者冲突时，
> **生态内需求胜出**。
>
> 既有实例（不点名，按本文件 v1.94 活文档政策）：`Cellrix` 的 WebUI 曾整体借用外部设计体系
> 实现（见 `Cellrix:ADR-0015`）——那是"可具外部兼容性"的一例；但外部体系的名号不进本文件，
> 生态内的 `Cellrix:ADR-0021` 仍以 CI-144 协议为设计源。


### 0.2 驱动层仓（**不在生态仓清单里**，但它会移动兄弟仓的检查结果）

| 项 | 内容 |
|---|---|
| 路径 | `thinking/phyt-DNA的任务编排思路/`（独立 git 仓） |
| 职责 | 跨仓**判据编排内核**：`kernel.py`（环 c1/c2/c3 三件 + 收据账本）· `portctl.py`（端口派生）· `tools/edges-census.py`（依赖边普查）· `tools/expiry-census.py`（豁免有效期）· `tools/up.sh`（环间隔离启停）· `GLOSSARY.md` / `rings.schema.md` |
| 它监视谁 | **只读地**驱动生态各仓的测试与探测（`anaphase-helix` 的 `tests/upstream_live.rs`、`Cellrix` 的 `tests/anaphase_live.rs` 等），并记录读数 |
| 被谁监视 | `anaphase-helix` 的 I5（`tests/security_gate.rs`：声明覆盖必须等于实际覆盖）。它 `git init` 后是工作区第 20 个 git 仓，未登记时 I5 具名红（2026-10-27 实测） |
| **为什么在生态仓之外** | **监视者外置**（同族已三次：phyt-DNA 引擎不放母仓 · 内核用 Python 不依赖被测物工具链 · 告警代码不放被它自己棘轮监视的仓）。它跑跨仓编排，提交语义与生态仓不同，生态的 ADR 首行门 / `[large]` 标记门对它没有对应物 |
| 登记方式 | `helix-mind/tools/install-hooks.sh` 的 `EXCLUDE` 声明里有一行（`decided` + 理由），**由 I5 断言读取**；**不进 `REPOS`**（不对它装生态钩子） |

> **不把 `EXCLUDE` 改成"登记后就不需要了"**：`EXCLUDE` 是**声明**，不是绕过——I5 的判据是
> 「每个实际存在的仓，要么在 `REPOS`，要么在 `EXCLUDE` 且有理由」，两条路都算登记。删掉 EXCLUDE 行
> 而不同时进 `REPOS`，只会让 I5 重新变红（这正是它该做的事）。

## 1. 项目状态总览

| # | 项目 | 分支 | 测试数 | 当前阶段 | 最后提交 | 状态 | 仓库 |
|---|---|---|---|---|---|---|---|
| 1 | **Cellrix** | rs2 | **351** | **Web 面板的协议投影开篇（ADR-0021 T0/T1a）** —— 根因重定位：协议早已定义 `GridDefinition`/`GridSlot`（`protocol/src/manifest.rs:36-59`）、`SemanticNode.slot_binding`（`snapshot.rs:38`）、`NodeType::Unknown`（`snapshot.rs:45-54`），使用者为 `protocol`/`layout`/`mock-agent`，而 **`web/src` 零使用**；TUI 走「协议网格 → 布局引擎 → ui」= 碳硅同构，**`cellrix-web` 整体绕开协议模型** —— 此即"界面凭凑式"的可证根因。**T0** 槽位契约（`docs/spec/grids.md` v2，含扩展保留区 X1–X3 + 冻结/演进面 + V1–V9 校验）；**T1a** 装配数据化：23 次链式 `.replace()` + 24 个 `include_str!` → `web/assets/boot.json` 起搏图 + `web/src/boot.rs`，**不碰 `base.html`**，三重验证（差分测试 `boot_output_is_byte_identical_to_the_legacy_mechanism` / HTTP 层页面**逐字节相同 244858 B** / `verify_live.py` 59-0 + `coupling_audit.py` 0 unresolved + JS 回归网 8 套）；**命名纠错**——v1 自造「格/格谱」被识别为重复发明协议既有类型，**退役并复用 `GridSlot`（槽位）/`GridDefinition`（网格）**；ADR v2 论证改立于 CI-144 身份（INTENT-7 §15 法定参考实现 + CAPABILITY-13 PC-2 可视化共识层）。**T1b–T5 待做**（T1b 前置：`layout_test.js:127-129` 的 4a 几何断言须先转绿）。此前：证轨 v3 + 视图全资产化解耦（ADR-0015/0016）+ 事件族装配层（ADR-0018，T5 待裁决 / T7 已完成）+ P0-P6 + 候选 G | 2026-09-17 | 🚧 ADR-0021 T0/T1a 完成；面板三缺陷已修（FlowModus 接线 / 新经历被并入旧经历 / 顺序错乱根因）＋**经历列表静默截断已修**（面板可见 50→130） | [Jasonmilk/Cellrix](https://github.com/Jasonmilk/Cellrix) |
| 2 | **Tuck** | rs | **367**（须 `--features gateway`） | 内容治理网关 v1（ADR-0004）+ 旁路焊死：网关服务（feature gateway）+ L2 凭证注入（upstream_key 物理边缘替换）+ 身份门（静态 key + JWT）+ 检测/混淆/拦截/全量审计 + `/v1/audit` 只读查询；Anaphase 零代码改动接入；--all-features 零警告；**准入闸门 ADR-0005 H-1..H-9 全部交付**（白/黑名单同表 `effect`、`llm:egress` / `llm:invoke:<supplier>` / `llm:model:<model>` 三件套能力维度、审计扩字段、通知 sink trait（不内置实现）、观察模式、语料热加载、配置样例；`None` ≠ 空表——未装表 = 闸门不参与，空表 = 拒绝一切）+ **`gov.rs` 解耦 1154→388 行**（五档 + 测试移出，全 crate 14 模块无一超 400 红线）+ `access_test.rs` feature gate 修复（`--all-features` 曾掩盖缺 gate） | 2026-09-15 | ✅ 完成 | [Jasonmilk/Tuck](https://github.com/Jasonmilk/Tuck) |
| 3 | **Anaphase** | rs | **264** | **工具链闭环（本次）**：Reflection 的 finalize 守卫只判"非空"，把模型回的**第二个工具计划**当成了答复——实测 50 段经历中 9 条如此、**全部是工具轮**（8×`web_search`、1×`calc`），而判据 `answer.delivered` 检查的是**工具返回值**（自注 "delivery confirmed at tool edge"）故仍判 Met。已把 `Reasoning` 侧既有的 **P0-D-1**（"never leak the raw JSON as a reply"）延伸到 finalize，并加 `tool_followup_rounds`（协议默认 1，与 `empty_reply_retries` 同形）做**有界重问**；端到端实证回复已是自然语言。附带定位**周期身份不唯一**（`job_id` 由输入派生 ⇒ 同问题重问同 id ⇒ `session_events` `truncate` 覆写 ⇒ **别的周期仍以被覆写的 id 为父** ⇒ 父比子晚 11 小时；129 个事件文件中 8 个含多组 `turn/start`）⇒ **ADR-0041 周期身份唯一化（Accepted）**。 + 此前 **回答被思考吞掉修复（ADR-0034：reasoning 共享 token 预算 + 有界直答重试 + 空回复诚实标记）** + **SSE 事件序运行时焊死（ADR-0030，done 行确定性到达）** + **ProveTrack 正文轨迹 + 全文回放 + /v1/health 生态级自检（看表 SSOT）**（ADR-0004 证轨半体：推理 round trip 脱敏落盘 + 三键合一 x-tuck-trace 头——审计链/正文/ledger 同一 trace_id join）+ P10a 认知工艺触发（ADR-0031：helix_craft 客户端 + MemoryRetrieval 按需触发 + [think-first] 折入）+ P10d 预约制闹钟唤醒侧（helix-mind:ADR-0032：ana_wakeup 客户端 + run_cycle 每交互看表 + action 分发 + 高峰拥挤保护）；O-6 判断点后端可配化完成（ADR-0024：JP-1 复杂度评估 Rules 默认 / SmallLlm 3B 可选 + 失败回退 + 零硬编码收口，judge-points contract 入 FlowModus）；O-5（ADR-0023）（记忆折叠注入 Reasoning：注入打通——serde 默认修复 + fold 剥离账本尾行 + 经历化标签，25 轮近零增长 + 演示输入来源化）；O-4（ADR-0022）+ O-2/O-3 + Rails + 候选 E + O-1 + CI-144 传输层 + **上游计量捕获 ADR-0038**（`assistant/usage` 事件 + `last_meta()`）+ **判断点单一来源 ADR-0039**（规则归 FlowModus，部分取代 ADR-0024 失败回退一条）+ **生态灯四态 ADR-0040**（绿/黄/红/灰 + 生态事实单一来源 + 工具索引式披露）+ **ADR 索引重建**（36 份，跨仓引用仓名限定） | 2026-09-17 | ✅ 完成 | [Jasonmilk/anaphase-helix](https://github.com/Jasonmilk/anaphase-helix) |
| 4 | **BIND-19** | v2.0-alpha（默认） | 142 | 核心实现完成（PFP+SAP 解析器）；默认分支已切 v2.0-alpha，main=规范正文（tag v1.0.0-RFC-4） | 2026-09-06 | ✅ 完成 | [CommonIntents/BIND-19](https://github.com/CommonIntents/BIND-19) |
| 5 | **Helix-Mind** | `rs` | 118 | P0-P10 全部完成：P10a helix_craft 触发链路 + P10b synthesis→L1 策略落盘 + P10c Deep Dream 睡眠复盘 + P10d ana_wakeup 预约制闹钟（高峰拥挤保护，无心跳）+ P10 召回增强（ADR-0033：分词检索 + 种子保底 + 原文透传 + LIKE 短优先） | 2026-09-06 | ✅ P10 完成 | [Jasonmilk/Helix-Mind](https://github.com/Jasonmilk/Helix-Mind) |
| 6 | **Helix-Tentacle** | rs | 153 | P6 生态联调进行中（M1.5 grpc transport + fixture 插件完成，d902151）；T4 部署文档 + CI-144 全组件联调待做 | 2026-09-06 | 🚧 进行中 | [Jasonmilk/Helix-Tentacle](https://github.com/Jasonmilk/Helix-Tentacle) |
| 7 | **HelixECO-Glove** | main | 45 | P4-T1 完成（L1 静态审查 9 条规则），P4-T2 预览 | 2026-09-06 | 🚧 进行中 | [Jasonmilk/HelixECO-Glove](https://github.com/Jasonmilk/HelixECO-Glove) |
| 8 | **Helix-MCP-Learner** | main | 50 | P2/P3/P4-T1 完成（生态联调全链路 + post_learn 审查管道）；实测 50 passed 0 failed（v1.61 物理核对修正 42→50） | 2026-09-07 | 🚧 进行中 | [Jasonmilk/Helix-MCP-Learner](https://github.com/Jasonmilk/Helix-MCP-Learner) |
| 9 | **phyt-DNA** | main | - | 方法论 v1.0 + **保护章节 v1.2**（docs/PROTECTION.md：大厂实践提炼 + 许可策略决策 + 文档语言规范 + 五条保护原则 + 零成本清单 + Prior Art as Code 规范） | 2026-09-06 | ✅ 完成 | [Jasonmilk/phyt-DNA](https://github.com/Jasonmilk/phyt-DNA) |
| 10 | **FlowModus** | rs | **87** | **rs 重构全部完成**（R-1..R-6：五层确定性管线 + 三调用模式 + 控制面 + judge-points 契约 v1.1 Rules 后端，clippy 零警告，工作树干净）；Python v1.7 保留 main 分支；2026-09-07 复测 flowmodus-rs cargo test = 83（72+4+3+4，与 R-5 一致） | 2026-09-07 | ✅ rs 收口 | [Jasonmilk/FlowModus](https://github.com/Jasonmilk/FlowModus) |

**全生态测试总数**：不在此存数 → `bash helix-mind/tools/convergence-screen.sh` · `bash helix-mind/tools/todo-ready.sh --report-head`

> **注**：Helix-Mind P0-P9 全部完成，P10 准备工作已完成（现状探查 + 执行计划制定），待正式启动。Helix-Tentacle 与 Helix-MCP-Learner 生态联调成功，全链路畅通：MCP-Learner 学习 → L1 静态审查 → stable/ → Tentacle 加载 → 执行工具。HelixECO-Glove P4-T1 完成（L1 静态审查 9 条规则），P4-T2（L2 dry_run）预览中。Helix-MCP-Learner P2/P3/P4-T1 完成（生态联调全链路 + post_learn 审查管道），有 1 个测试失败（非阻塞，待修复）。

### 项目状态详情

#### ✅ 已完成项目（6个）

| 项目 | 完成内容 | 关键成果 |
|---|---|---|
| **Cellrix** | P0-P6 全部完成 + 候选 G 驾驶舱 + ProveTrack 证轨（TUI+Web 同构） | 327 测试，Helix 四大组件全部接入，生产就绪；候选 G：AnaphaseClient get_snapshot（一次拉全）+ CockpitWidget（模式栏/经历时间线/Ledger 审查视图）+ renderer strip + attach_cockpit 轮询 + cli --anaphase-endpoint（ADR-0009），双端协议（TUI 先行，Web=G2） |
| **Tuck** | P1-P7 + 内容治理 v1.2 完成 | 369 测试（--all-features 零警告），PFP 第一个消费者，亚微秒级决策，fail-closed，全息审计（tuck-audit + Ed25519 批锚定），四层管控接口，内容治理（三表政策、判字符串不判含义、混淆态入链、trace_id 跨账本），身份门双通道（静态 key + JWT scope 进审计），`/v1/audit` 只读查询，网关服务装配 + L2 凭证注入（ADR-0004 D11/D12） |
| **Anaphase** | M1 + M1.5 + 候选 E + F + D' 4/4 + G + 编排哲学 ADR-0016 + O-1 + **CI-144 传输层 ADR-0017** + **ProveTrack 正文轨迹** | 240 测试（ADR-0034 空回复防护后实测），六 stage 确定性流水线（MET/UNMET/replay 字节级一致），真实 Tentacle gRPC 连通（fixture 插件全链路），Reasoning 结构化输出协议，run_cycle ↔ pipeline 完整 merge，零硬编码收口（RunCycleConfig），会话即经历（ADR-0006），重放守卫指纹（ADR-0007），SecurityGate 接线点 + ledger blocked（ADR-0008），真实场景插件 D'-4（ADR-0009），AgentSnapshot 共享快照投影端点（ADR-0010）；**O-1（ADR-0016）**：结构化命令 `!tool` 分诊零 LLM + probe_ecosystem 生态点亮 + 感知点 + **run_cycle 单周期原语化**（7 状态 DAG 一圈返回 CycleOutcome，循环归调用方，模块 agent_loop→run_cycle 改名归位）；**CI-144 传输层（ADR-0017）**：--stdio 从 JSON-lines 切换为 CIB/1.0 MessagePack 握手 + LE u32 长度前缀帧 + Manifest 首帧 + 1s 节律 Snapshot 推流 + ActionRequest/Response（status/send_message 经真实 run_cycle，协议层业务无关经注入回调），vendored 类型 src/ci144/（serde 逐字段对齐 Cellrix），select 单任务事件循环（biased 确定性），live 实测真实二进制全链路 |
| **BIND-19** | v2.0-alpha 核心实现（默认分支） | 142 测试（实测），33 组测试向量，14 个基准测试，PFP+SAP 解析器；main=规范正文（v1.0.0-RFC-4，tag 锚定） |
| **Helix-Tentacle** | P5 完成 + P6 进行中（M1.5） | 153 测试，性能基准+资源限制+可观测性+STDIO/gRPC 传输层，fixture 插件（numbers/rate，SHA-256），MCP-Learner 全链路联调畅通 |
| **phyt-DNA** | 方法论 v1.0 立项 | DNA/RNA/PLAN/GROWTH/ADR 闭环，项目自生长方法论锚点 |

#### 🚧 进行中项目（3个）

| 项目 | 当前阶段 | 待办内容 | 阻塞项 |
|---|---|---|---|
| **Helix-Mind** | ✅ P10 完成（2026-09-06） | 无（P10a-P10d 全通：触发链路 + L1 策略落盘 + Deep Dream 复盘 + ana_wakeup 预约闹钟） | 无 |
| **HelixECO-Glove** | P4-T1 完成，P4-T2 预览 | P4-T2: L2 dry_run 沙箱预执行 + 审查规则自进化 | L1 静态审查 9 条规则已完成（10 测试全绿），macOS Glove 核心已实现 |
| **Helix-MCP-Learner** | 核心完成 + 生态联调成功 | 升级 mcp_proxy.js 为真实 MCP 代理执行体 + 修复 1 个失败测试 | 全链路联调畅通（学习→审查→stable/→Tentacle加载→执行），真实 MCP 执行待升级 |

---

## 2. CI-144 协议家族状态
> **v1.7 诚实修正（物理事实核验，2026-09-05）**：v1.6 误标 INTENT-7 / CAPABILITY-13 / INTENT-7-SECURE 为"✅ 稳定"。实测 spec 原文（各仓库对齐 commit 2026-08-28）均为 `v1.0.0-RFC-4`——spec 自述 "currently in the early draft stage"，未冻结、未启动正式社区治理。**机制已完备、可支撑落地**：扩展保留区（`x-*` 前缀、`custom_scopes`、开放枚举）在 `.github/CONTRIBUTING.md` 明确。

| 协议 | 状态 | spec 版本 | 说明 |
|---|---|---|---|
| **PFP-xCF14** | ✅ 冻结 | v1.0 | 4 字节固定偏移物理特征头，魔数 0xCF14 |
| **SAP-xCF14** | ✅ v1 完成 | v1.0 | 28 字节安全证明层，防重放 + 双层签名 |
| **BIND-19** | ✅ alpha 完成（默认分支） | v2.0-alpha | 传输层集成 PFP+SAP，142 测试，33 组测试向量；规范正文在 main（tag v1.0.0-RFC-4） |
| **INTENT-7** | 🔄 early draft | v1.0.0-RFC-4 | 语义意图协议，7 核心字段 + 最小语法层，不定义行为；动词 FETCH/WRITE_NODE/TENTACLE/FINISH/CANCEL；autonomy_level=AGENT/OPEN/SURVIVAL；HXR↔L3 对齐 |
| **CAPABILITY-13** | 🔄 early draft | v1.0.0-RFC-4 | 能力授权协议；HITL 挑战-响应队列；dynamic capability_mapping.toml（standard_scopes + custom_scopes + Ed25519） |
| **INTENT-7-SECURE** | 🔄 early draft | v1.0.0-RFC-4 | 安全加密协议；UDS SO_PEERCRED（Linux）/ LOCAL_PEERCRED（macOS）物理身份验证；mTLS 1.3 可选 |

**规范权威来源**：`commonintents/{协议名}/spec/`
**规范发布窗口**：`commonintents/PFP-xCF14/`、`commonintents/SAP-xCF14/`

---

## 3. 当前优先级（2026-09-05）

> ### ⛔ 冻结生效（2026-10-09，M0）—— 本列表四项已「停」
>
> 生态收敛执行计划 M0 已落地，**本列表的下列方向即刻停止**（具名定义见
> [`center/CONVERGENCE-M0-M7.md`](./生态收敛执行计划_M0-M7.md) §三，中心命题见
> [`center/SESSION-DAG-IS-THE-CENTER.md`](./收敛_会话DAG是中心.md)）：
>
> | # | 冻结项 | 状态 |
> |---|---|---|
> | F1 | UI 重建（**只**冻结重建，不是所有 UI 工作） | ⛔ 停 |
> | F2 | FlowModus 接入关键路径 | ⛔ 停 |
> | F3 | 「高度复用 CI-144 实现极速调度」 | 🗑 从目标清单删除 |
> | F4 | FlowModus 清理 / 重构 / 代理面 | ⛔ 挂起 |
>
> **执行序以该计划为准**（M2 先于 M5；M7 UI 为条件触发，无主动启动权）。
> 本节的旧优先级排序**未被删除**，作为历史留痕；与之冲突时**以收敛计划为准**。

> **前置条件已满足**：CI-144 协议家族机制完备（PFP/SAP 冻结；INTENT-7/CAPABILITY-13/INTENT-7-SECURE 为 v1.0.0-RFC-4 draft，扩展保留区已明确，不阻塞落地），Anaphase 候选 E + 候选 F 完成，生态联调成功（MCP-Learner → Tentacle 全链路畅通），Helix-Mind P10 准备工作完成。

> **2026-09-15 快照（当前开放项，详见根目录 handoff/HANDOFF.md §4）**：
> ① **ADR-0018 T5 裁决**（关闭 T5 vs 跨仓扩展 SSE 协议）；② **T7 已完成**（A/B 实测：移走事件族资产 = 3 suites RED → 恢复 = 3 suites GREEN，验收网非空转实锤）；③ **K11 裁决**（词表补 metering 事件——推荐，生产者已在发——vs 移除 Cellrix 期待）；④ **K13**（D3 违约：装配层静默丢弃未知 kind 无诊断计数，需与 K11 一并落）；⑤ **身份绑定**（Anaphase 发起 1对1，方向已定未实施）；⑥ **helix-mind P10 mock 优先验证**；⑦ **结晶闭环实施**（Unmet≥2 → 判据候选 → Tuck hard 规则）；⑧ **生态加固**（项目生命周期管理 / tuck 小白引导）。跨仓缺陷唯一登记处 = 同目录 `register/KNOWN_ISSUES.md`（K12 已结案转 F13，见该表 §2）。

### 第一优先级（立即启动，并行）
1. **Anaphase 候选 D'** — M1.5 深化（seen_entropy_bloom 重放守卫 ✅ / main.rs pipeline 接线 ✅ / **D'-2 Tuck 深度集成 ✅（SecurityGate 接线点，ADR-0008，真实 TuckSecurityGate 连通验证）** / D'-4 真实场景插件待 MCP-Learner）
1.5. **Anaphase CI-144 传输层（✅ 完成 2026-09-06，ADR-0017）** — 驾驶舱闭环咽喉：--stdio 切换 CIB/1.0 MessagePack（握手 + LE u32 帧 + Manifest 首帧 + 1s 快照推流 + Action 响应），vendored 类型 src/ci144/，160 tests 全绿（+6）+ live 实测真实二进制
2. **Anaphase 候选 G（✅ 完成 2026-09-06）** — Anaphase 驾驶舱（正名：监控意识层，Helix-Mind 灵魂本体不驾驶）：G-T2 AgentSnapshot 端点（ADR-0010）+ G-T3..T5 Cellrix 消费/渲染/live（ADR-0009）+ G-T6 文档；**候选 G2（待启动）**：Web 面板（消费同一 snapshot 协议，白盒可视化，低摩擦）
3. **Helix-Mind P10 完成（含 P10d）** — 认知工艺生态深度集成全通（P10a 触发 + P10b L1 策略落盘 + P10c Deep Dream + P10d ana_wakeup 预约闹钟）；后续候选：Anaphase 侧唤醒发起接线（config 默认 8 点 + 交互间隙调 ana_wakeup）

### 第二优先级（可并行启动）
4. **真实 MCP 执行升级** — 将 mcp_proxy.js 从占位脚本升级为真实 MCP 代理执行体
5. **HelixECO-Glove P4-T2** — 审查体系 L2（dry_run 沙箱预执行）
6. **Tuck 管控接线** — CAPABILITY-13 层模式权限映射（三模式令牌：驾驶无 memory scopes / 伙伴 x-fetch+x-write / 生存 x-enter-dream）

### 第三优先级（核心闭环后）
7. **Anaphase 下一阶段裁决** — 候选 A（Tentacle Rust 重构）
8. **HelixECO-Glove-macOS 完善** — 本地系统适配（macOS 生态手套，更多原生工具）
9. **Cellrix 物理沙盒 PoC** — 验证 CPPC v1.1.0 愿景可行性（类 Unity 物理引擎）

---

## 3.5 生态联调成果（2026-08-31 里程碑）

2026-08-31 单链联调通过：MCP-Learner 学习 → L1 静态审查（9 条规则）→ `stable/` → Tentacle 扫描 + SHA-256 → `ProcessTool` → `tentacle-cli` 执行。当轮 6 项修复与提交见 `d21b897` / `500a461` / `79270c5`（三者在 MCP-Learner / Tentacle 仓，本机未核其 commit message）。

## 4. Helix 生态架构图

```
                    ┌─────────────────────────────────────────┐
                    │           Cellrix (展示层)               │
                    │    空间语义终端 UI / 物理沙盒            │
                    └──────────────────┬──────────────────────┘
                                       │ CAP 协议 (Mutations/Actions)
                    ┌──────────────────▼──────────────────────┐
                    │        Anaphase (编排中枢 / 执行体)       │
                    │  Think-Act-Observe / Q0-Q3 任务队列     │
                    └──────┬───────────────────┬───────────────┘
                           │ gRPC (UDS)         │ 工具调用
              ┌────────────▼─────────┐  ┌──────▼──────────────┐
              │   Helix-Mind (记忆)   │  │  Tentacle (工具执行) │
              │  潜意识核心 / 认知工艺 │  │  插件系统 / 调用链    │
              └────────────┬─────────┘  └──────┬──────────────┘
                           │                      │
                    ┌──────▼──────────────────────▼───────┐
                    │         Tuck (安全闸门 / 免疫系统)     │
                    │   PFP 4字节决策 / fail-closed / 审计  │
                    └──────────────────┬─────────────────────┘
                                       │
                    ┌──────────────────▼─────────────────────┐
                    │      BIND-19 / CI-144 协议家族         │
                    │  PFP-xCF14 + SAP-xCF14 + INTENT-7     │
                    └────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────┐
│                     生态适配层（外部世界接入）                      │
├─────────────────────────────────────────────────────────────────┤
│  ┌──────────────────────┐        ┌──────────────────────────┐   │
│  │  HelixECO-Glove       │        │  Helix-MCP-Learner       │   │
│  │  原生生态手套          │        │  MCP 消化器               │   │
│  │  (macOS/Linux/鸿蒙)   │        │  (MCP Server → CI-144)   │   │
│  │  手写原生适配          │        │  自动学习+提炼+重封装      │   │
│  └──────────┬───────────┘        └───────────┬──────────────┘   │
│             │ 静态链接（极致节能）              │ 动态加载（热插拔）  │
│             └──────────────┬───────────────────┘                  │
│                            ▼                                        │
│                   Tentacle 插件体系（统一执行层）                    │
└─────────────────────────────────────────────────────────────────┘
```

---

## 5. 快速入口（各项目文档索引）

### Cellrix
- [PLAN.md](../../Cellrix/docs/PLAN.md) — 开发导航牌
- [GROWTH.md](../../Cellrix/docs/GROWTH.md) — 生长记录
- [ADR 目录](../../Cellrix/docs/decisions/) — 架构决策记录
- [spec/grids.md](../../Cellrix/docs/spec/grids.md) — 网格分卷（ADR-0021 T0：GridDefinition 投影契约）

### Tuck
- [PLAN.md](../../Tuck/docs/PLAN.md) — 开发导航牌
- [GROWTH.md](../../Tuck/docs/GROWTH.md) — 生长记录
- [README.md](../../Tuck/README.md) — 项目说明

### Anaphase
- [PLAN.md](../../anaphase-helix/docs/PLAN.md) — 开发导航牌
- [GROWTH.md](../../anaphase-helix/docs/GROWTH.md) — 生长记录

### Helix-Mind
- [PLAN.md](../PLAN.md) — 开发导航牌
- [GROWTH.md](../GROWTH.md) — 生长记录
- [DNA.md](../DNA.md) — 宪法（7 公理）
- [RNA.md](../RNA.md) — 加载协议

### Helix-Tentacle
- [PLAN.md](../../helix-tentacle/docs/PLAN.md) — 开发导航牌
- [GROWTH.md](../../helix-tentacle/docs/GROWTH.md) — 生长记录

### HelixECO-Glove
- [README.md](../../HelixECO-Glove/README.md) — 项目说明
- [PLAN.md](../../HelixECO-Glove/docs/PLAN.md) — 开发导航牌
- [GROWTH.md](../../HelixECO-Glove/docs/GROWTH.md) — 生长记录
- [ADR 目录](../../HelixECO-Glove/docs/decisions/) — 架构决策记录

### Helix-MCP-Learner
- [README.md](../../Helix-MCP-Learner/README.md) — 项目说明
- [PLAN.md](../../Helix-MCP-Learner/docs/PLAN.md) — 开发导航牌
- [GROWTH.md](../../Helix-MCP-Learner/docs/GROWTH.md) — 生长记录
- [ADR 目录](../../Helix-MCP-Learner/docs/decisions/) — 架构决策记录

### BIND-19
- [README.md](../../BIND-19/README.md) — 项目说明
- [规范目录](../../BIND-19/docs/spec/) — PFP/SAP 规范权威来源

### FlowModus
- [README.md](../../FlowModus/README.md) — 项目说明（rs 重构段含 CLI 用法）
- [VISION.md](../../FlowModus/docs/VISION.md) — 度量衡宣言（v2.0-rs）
- [PLAN.md](../../FlowModus/docs/PLAN.md) — 开发导航牌（R-0..R-6 全 ✅）
- [ADR-0100](../../FlowModus/docs/decisions/ADR-0100-rs-refactor.md) — rs 重构决策记录
- [judge-points contract](../../FlowModus/docs/engineering-manual/judge-points-contract.md) — 判断点契约（v1.1，Anaphase 消费方已就绪 O-6）

### phyt-DNA
- [README.md](../../phyt-DNA/README.md) — 方法论说明
- [DNA.md](../../phyt-DNA/docs/DNA.md) — 方法论宪法

---

## 6. 新对话启动 SOP（**三行现量** · 2026-11-30 改）

> 旧版第 1 条是「读取本文件」（441 行全文）。与 phyt-DNA `RNA.md` 的
> 「开工最小载入＝本圈截＋`PLAN.md`、合计 ≤280 行」、以及 `handoff/HANDOFF.md` 的
> 「**指针，不是容器**」冲突 —— agent 每次会话上下文归零，生态状态每刻在变，
> 写下来的状态必然过期；唯一不过期的是「现在去哪量」和「谁改了会触发我重看」。
> ⇒ 本文件**不是开工读物**，是语义层（边界 + 咬合 + 入口）；状态一律现量。

每次新会话开始，只跑这三条（**无触发不加载**）：

1. `bash helix-mind/tools/todo-ready.sh --report-head` —— 欠账 / 报告头现量
2. `bash helix-mind/tools/convergence-screen.sh` —— 一屏看全（**UNMEASURABLE 不判绿**；屏不自签，签收看 `governance/signoff.toml`）
3. `bash phyt-DNA/tools/validate.sh --index` —— 已有什么闸门（**先查再写**，防重复造门）

之后**只按** `governance/triggers.toml` 命中的 `revisit_when.paths` 取对应卷；
需要方向才读 `center/`，需要语义才回到本文件 §0 / §5 / 文末「入口指针」。
人只写 `handoff/HANDOFF.md` 的「下一件」；`register/KNOWN_ISSUES.md` 记「为什么还没修」。

---

## 7. 方法论闭环检查清单

每次阶段完成后，必须完成以下闭环动作：

- [ ] **PLAN.md 更新** — 当前阶段标记完成，切换到下一阶段
- [ ] **GROWTH.md 追加** — 记录本次健康快照（超过 3 条时归档最旧的）
- [ ] **ADR 创建** — 重要架构决策记录到 `docs/decisions/ADR-XXXX-*.md`（目录名**与仓库实际一致**；曾被误写为 `docs/adr/`）
- [ ] **README 更新** — 项目状态、测试数、完成阶段同步更新
- [ ] **本文件更新** — 生态全局状态同步更新
- [ ] **提交信息关联 ADR** — Commit Message 标注关联的 ADR 编号

---

## 8. 变更日志

> 变更史见 `git log -- docs/helixECO/ECOSYSTEM.md`；清理前快照见 tag `helixECO-before-cleanup-2026-10-25`。


---

**文档结束**

> 本文件是 Helix 生态的唯一真相源（SSOT）。任何项目状态变更必须同步更新本文件。
> 维护原则：按需更新，保持准确，不冗余。

## 9. 源代码语言规则（2026-10-30 生效）

> 独立小节，不与 §0.1 更新混批（§0.1 有未裁冲突）。

| 项 | 内容 |
|---|---|
| **规则** | 源码、注释、提交信息必须是英文（含判据脚本自身的输出：失败文本是后续 grep 要匹配的对象，中文输出会静默失配） |
| **适用范围** | 生态全部仓 |
| **豁免白名单** | **只有 `phyt-DNA`**（其历史包袱见 `docs/V1-TRIAGE.md`）；豁免按**文件**判定，不按调用者传入的根目录判定 |
| **生效日** | 2026-10-30（写入本节之日） |
| **不溯及既往** | 生效日之前已推送的 commit 与已落盘文件**不违规**：不改、不记债 |
| **显式豁免** | 面向用户的文本 / 测试数据需要中文时，行内标 `i18n-ok:`（显式、具名、留痕；不许静默） |
| **判据** | `tools/check-source-language.py`（`--selftest` 7/7，含「全豁免树必须仍 report scanned>0」反样本，防豁免把判据变成「没读到」） |

**当前读数（H0，2026-10-30）**：`python3 tools/check-source-language.py ..` ⇒
`scanned 28242 source file(s), 83 exempt, 28159 checked`，`RED:` 行 **13623**。
分布前六：Cellrix 3569 · anaphase-helix 2559 · helix-tentacle 1150 · helix-mind 1141 · commonintents 1059 · HelixECO-Glove 734。

⇒ **这条判据故意还没有接进任何仓的 CI**：它现在会一次性打红 13623 行，接进去等于让所有仓常红，那样红色就失去信息量。**接入条件**：先按仓分批降到可处理规模（建议从「判据脚本自身」与「新增/修改行」开始），再谈全量门。
⇒ 这一条与 `d-ecosystem-md-stale-42d` 同族：**先有可查的规则，再有可执行的门**；两者都到位之前，红是读数不是门。

**D 组裁决落地（2026-10-31）**：
- **D1 字符串字面量**：代码/注释/commit 必须英文；用户可见 i18n 文本可用中文，但须行内 `i18n-ok:` 具名留痕。判据已有「必然被豁免」正样本（selftest `marker-ok`），且**豁免总数随读数一起打印**（`%d exempt`）。
- **D2 `commonintents` 不纳入扫描**：只读语料，我们明令不改 ⇒ 在它上面得到的红不是违规而是事实陈述，属不可归因的红。工具里是**独立的 `excluded` 计数器**（不是 exempt），并与 checked 分开打印。
  读数变化：`13593 -> 12584` RED 行；`excluded=20` 文件。
- 后续（自治）：冻结基线 → 增量必绿 → 存量按仓分批清零；**复用 anaphase `check_line_budget.py` + `baseline.toml` 棘轮形态，勿增实体**。

## 入口指针（只放指针，不复制正文）

- 合拢签收位 → `governance/signoff.toml`
- 已裁未做队列 → `docs/helixECO/execution-queue.md`
- 一屏读数（7 仓/判据/环/队列/签收/H0） → `tools/convergence-screen.sh`
- 编排仓入口（环/队列/触发器/术语） → `../thinking/phyt-DNA的任务编排思路/README.md`

---

## 启动顺序（2026-12-04 全链实测，append-only 追加）

> 本节只写**我今天真跑过并看到读数的命令**。没跑过的不写；跑不通的连「为什么跑不通」一起写。
> 端口沿用各仓现有默认值，**不新增配置键**。所有命令都在各自仓根目录执行。

### 0. 顺序总览（无依赖可并行）

| 序 | 服务 | 起法（实测） | 端口 | 探活 |
|---|---|---|---|---|
| 1 | **Helix-Mind**（记忆） | `helix-mind/target/debug/helix-mind-cli --config config.toml run` | gRPC `50052` | `helix-mind-cli --config config.toml view --format json` ⇒ `total_nodes` |
| 2 | **Tentacle**（工具） | `tentacle --transport grpc --grpc-port 50051 --plugins-dir ./fixtures` | gRPC `50051` | 由 anaphase `[Execution] Pipeline executed N call(s)` 间接证 |
| 3 | **Tuck**（审计门） | `tuck --config <toml>`（`[gateway] enabled/upstream/api_key/audit_path`） | HTTP `60177`（本机默认另配） | `curl -H 'Authorization: Bearer <key>' ':port/v1/audit?limit=5'` |
| 4 | **Anaphase**（代理） | `ANAPHASE_CONFIG=<toml> HELIX_CODEX=<绝对路径>/knowledge_base/fixture-codex.json anaphase` | HTTP `50061` | `curl ':50061/v1/health'` ⇒ `checks[].configured/detail` |
| 5 | **Cellrix**（界面/出口） | `cellrix-cli run --mode stdio --exec <agent 二进制>` 或 `--slice-file <json>` | 无监听面 | 真 TTY 进备用屏；`cellrix-cli audit --tuck-endpoint … --tuck-key …` |

### 1. 三个**实测踩过的坑**（不是建议，是今天真撞的）

1. **Tentacle 必须 gRPC**：anaphase 的 tentacle 适配器是 gRPC（`adapters/tentacle.rs`）。用 `--transport http` 起，pipeline 会报
   `status: Unimplemented … grpc-status header missing, mapped from HTTP status code 404`。**症状很像"tentacle 挂了"，其实是起错传输层。**
2. **rails 会把所有话都截走**：默认 `[anaphase.rails] enabled = true` 且 `kb_dir` 指向 demo 知识库时，任意输入都命中 `[Reasoning] rail citation answer (0 tokens, LLM bypassed)` ⇒ **到不了 LLM、也到不了工具**。要测工具链必须 `enabled = false`。
3. **codex 路径**：`HELIX_CODEX` 缺省是**相对路径** `knowledge_base/fixture-codex.json`。进程工作目录不是 anaphase 仓根时，读不到 ⇒ pipeline `Unbound`，日志只一条 WARN（`1 tool call(s) parsed but execution pipeline unbound: codex contract missing …`），**表面现象是"工具没执行"**。用绝对路径即可。

### 2. 无外部模型时的最小替身（离线可复跑）

| 替身 | 作用 | 注意 |
|---|---|---|
| OpenAI 兼容上游桩（回 `chat.completion` / SSE） | 让 Tuck 的转发与审计真实走通 | **SSE 必须真的关连接**，否则 Tuck 的流等不到 EOF ⇒ 账本只有 `request` 没有 `response`（我第一次就栽在这，误判成审计漏记） |
| 结构化推理桩（回 `{"calls":[{"tool":"calc","args":{"expression":"2**10"}}]}`） | 让 anaphase 的 Reasoning 产出工具计划 | 计划被解析后走 pipeline；还要能回答「结果是多少」那一轮，否则 finalize 判「回复与证据不符」并降级 |

### 3. 五段链路的读数位置（判据该看哪儿）

| 段 | 读哪里 | 反样本 |
|---|---|---|
| ① trace | Tuck 审计 `payload.trace_id` == 请求头 `x-tuck-trace` | 不带该头 ⇒ `trace_id="local"` |
| ② 流式 model | 流块 `"model"`（上游自报） vs 审计 `data.model`（**请求自报值**） | 让上游回报与请求不同的 model 才分得清 |
| ③ Cellrix 出口 | `cellrix-cli audit` 的 `entries[]` 与账本逐行对账 | 错 key ⇒ 401；端不通 ⇒ 退出码 1（**不是空账本**） |
| ④ anaphase→tentacle | 会话事件 `tool/call` + `tool/result(o ok/outcome/duration_ms)` | 停 tentacle ⇒ `[Execution] REFUSED (… unbound …)` |
| ⑤ anaphase→mind | `[MemoryRetrieval] N memory node(s)` + mind `total_nodes` 增量 | 不配 `ANAPHASE_MIND_ENDPOINT` ⇒ `0 memory node(s)`（**与"查到 0 条"同形**，只有 `/v1/health` 能分辨） |

### 4. 具名局限（本节不承诺什么）

- **没有一键启动脚本**：今天全是手工起。要不要做成 `up`（会新增面/进程管理）由 owner 裁，本节不预判。
- **Cellrix 不负责拉起任何生态服务**：它只消费（HTTP / 子进程 / slice 文件）。"界面能连上"与"服务健康"是两件事。
- **端口只用各仓默认值**：本节未引入新端口、新配置键。

### 5. 口径校准（同一节追加，2026-12-04 复取）

- **端口的 SSOT 不是本节**：正本是 `docs/helixECO/canon/ports.json`（anaphase `50061` · mind `50052` · tentacle `50051`/grpc · tuck `60052` · panel `50050`）。本节上方表里的 Tuck 写的是 `60177` —— 那是**我今天为了不撞本机已有端口临时用的替身端口**，不是默认值。复跑请以 `ports.json` 为准。
- **一处方案与代码不一致（只报不改）**：`ports.json` 给 `mind` 标的是 `"protocol": "http"`，而消费方 `anaphase/src/adapters/mind.rs:18,44` 用的是 `tonic::transport::Channel`（gRPC/h2c）。同一文件开头的规则写着「scheme MUST match the real protocol」，所以这属于**待裁的口径问题**，不是我今天能改的。
- **本节不承诺「与 ports.json 自动同步」**：散文表与 SSOT 的一致性没有判据；要不要加门，先要定「哪些数字是默认值、哪些是本机替身」。

### 6. canon ↔ 链清单 ↔ 代码默认值：一屏漂移表（2026-12-04 只读取数，未改任一份）

三份「事实源」并存，读数如下（**只是读数，没有裁决**）：

| 组件 | `canon/ports.json` | `anaphase-helix/ecosystem/chain.json` | 代码默认值（出处） | 判读 |
|---|---|---|---|---|
| tuck | `60052` / http | `60052` | **`8443`**（`Tuck/crates/tuck-core/src/config.rs:393 default_port`） | **两份 SSOT 一致，代码默认值不同** |
| tentacle | `50051` / grpc | `50051` | `50051` grpc（`helix-tentacle/.../main.rs:37 default_value_t`） | 一致 |
| mind | `50052` / **http** | `50052` | `127.0.0.1:50052`，服务端 `tonic::transport::Server`（`helix-mind-api/src/server.rs:67`） | **scheme 与实现不符**（gRPC） |
| anaphase | `50061` / http | `50061` | `cap_http_port: 50061`（`anaphase/src/config.rs:386`） | 一致 |
| flowmodus-serve | `60053` / http | `60053` | `DEFAULT_PORT = 60053`（`FlowModus/flowmodus-rs/src/serve_cmd.rs:18`） | 一致 |
| flowmodus-reason | `60054` / grpc | `60054` | `DEFAULT_GRPC_PORT = 60054`（`FlowModus/flowmodus-rs/src/grpc_cmd.rs:24`） | 一致 |
| panel | `50050` / http | `50050` | 仓内无监听实现（只在两份 json 里出现） | **只有声明，没有实现** |

**两条具名偏差（需 owner 裁，我不改）**：

1. **tuck 默认值 8443 ≠ 两份 SSOT 的 60052**。今天我是靠显式配置起在替身端口，所以从没撞上这个差异 —— 换个人直接跑 `tuck` 就会开出 8443。
2. **mind 的 scheme 标 http，实现是 gRPC**。`ports.json` 自己的规则写着「scheme MUST match the real protocol」。

**消费侧读数**：`chain.json` 已被 `anaphase-helix/tests/mind_live.rs` 与 `tests/upstream_live.rs` 真实读取（端口不许写死在测试里）；`ports.json` 目前**没有判据读取**（它是给人看的正本）。

### 7. 两份机读源的比对判据（2026-12-04 新增，`tools/canon-drift.py`）

- **判什么**：`canon/ports.json` 与 `anaphase-helix/ecosystem/chain.json` 里**同名组件的端口是否相等**，以及 canon 的形式面（port 是整数 / protocol 在 `{http,grpc}` / 组件不重名）。
- **不判什么**：**代码里的默认常量**。那一类要读源码，属启发式 —— 今天已知 `tuck` 的 `default_port=8443` 与两份 SSOT 的 `60052` 不同，脚本只**打印提示，不进 rc**。
- **退出码**：`0` 一致 · `1` 有漂移（逐行具名）· `4` 兄弟仓不在本环境（**不可量，不是绿**）。
- **CI 能证明的部分**：`helix-mind` 的 CI 只 checkout 本仓 ⇒ 真比对恒为 `rc=4`（记 notice）。所以 CI 里跑的是**判据自测**（三个临时夹具：一致 / 漂移 / 缺兄弟 ⇒ 必须 0/1/4，不符即 `::error`）。**真比对只在本地 12 仓工作区有意义。**

### 8. 投影方向：代码默认值 ← 是 canon 的来源，不是与它平级的另一份事实（2026-12-05 追加）

**读数（`python3 tools/canon-drift.py` 的第二张表，**只打印、不进 rc**）**

| 组件 | canon | 代码默认值 | 判读 | 坐标 |
|---|---|---|---|---|
| tuck | 60052 | **8443** | **不同** | `Tuck/crates/tuck-core/src/config.rs` `fn default_port()` |
| flowmodus-serve | 60053 | 60053 | 一致 | `FlowModus/flowmodus-rs/src/serve_cmd.rs` |
| flowmodus-reason | 60054 | 60054 | 一致 | `FlowModus/flowmodus-rs/src/grpc_cmd.rs` |
| tentacle | 50051 | 50051 | 一致 | `helix-tentacle/crates/tentacle/src/main.rs`（clap 属性） |
| mind | 50052 | 50052 | 一致 | `helix-mind/crates/helix-mind-core/src/config.rs`（host:port 取端口段） |
| anaphase | 50061 | 50061 | 一致 | `anaphase-helix/src/config.rs` |

**方向**：运行时真发生的是**代码默认值**；canon 应当是它的**投影**。所以长期正解不是"人手写 canon 再求代码对齐"，
而是"从代码抽出 → 生成 canon"。今天先做到**抽取并打印**（先读数、不进 rc），因为抽取是启发式的：
`default_value_t` 的闭合形态、`host:port` 与纯端口、函数体与常量——本轮**四种形态各踩过一次**（跨行属性、`)]` 闭合、`127.0.0.1:50052`、函数体默认值）。

**仍不判**：谁"对"。tuck 的 8443 与 canon 的 60052 哪个该改，属 owner 的部署决定（`VISION:489` 层归属同理）。

### 9. 组件级落地：**声明必须能落到代码上**（2026-12-05 追加）

`canon` 里 `panel` 只在两份机读源里出现，**仓内没有监听实现**。按"仓库级"已有的那条元判据（要么 REPOS，要么 EXCLUDE+理由）推广到**组件级**：
`status ≠ planned` 的组件必须给 `listener`（仓+文件），且**该文件里要有起监听的调用**；否则要么补实现，要么标 `planned` + 理由。

**第一版判据被实测证伪（记下来，防再犯）**：先写的是"端口字面量出现在代码里就算落地"，结果 `50050` 出现在
`anaphase-helix/src/bin/up.rs` 的 `WEB_PORT_DEFAULT` 常量里 ⇒ **幽灵组件照样绿**。
⇒ 判据改成三段：**有 `listener` 字段 → 文件存在 → 文件含 `TcpListener::bind`/`axum::serve`/`Server::builder` 之一**。
两个变异都真红：删掉 `panel.planned` ⇒ 「组件缺 listener 坐标」；`listener` 指向不存在的文件 ⇒ 「文件不存在」。

**这条判据的局限（具名）**：它证明"这个文件里有起监听的调用"，**不证明该调用就是那个端口**（端口可能来自配置默认值）。
端口与默认值的关系由上一节的**抽取表**负责；两件事分开判，不互相冒充。

**2026-12-05 追加·两档判读（owner：「设限好，但容易故步自封；要保持灵活与稳定的平衡」）**

| 情形 | 判读 | 理由 |
|---|---|---|
| 给了 `listener`，但**文件不存在** / **文件里没有起监听的调用** | **红** | 事实错误：声明与代码不符，可证伪 |
| 没给 `listener`，且端口**在任何代码文件里都不出现** | **红** | "没实现"可证伪 |
| 没给 `listener`，但端口在代码里出现过 | **只提示**（`请补坐标`） | 可能只是分类没填；一律判红会让每个新组件先撞一次墙 |

⇒ 口径一句话：**门只判可证伪的部分；其余给读数，让人判断。** 这与 phyt-DNA 的定位一致（水平仪，不是守卫）。

---

## 启动补充（2026-12-06 实测 · append-only）

本轮把"能看见"这件事补齐了。以下每条都是当天真跑出来的，没跑过的不写。

### 1. Tuck：一条命令配对（`tuck --init`）

```bash
cd Tuck && cargo build --features gateway,access,audit_chain,anchor
./target/debug/tuck --init            # 生成钥匙 + 配置 + 给邻居的片段
./target/debug/tuck -c ~/.helix/tuck/config.toml
```

写入 `~/.helix/tuck/`：`keys/private_key.pem · public_key.pem`（标准 PEM，openssl 可读）、同名 `.hex`（二进制直接读）、`config.toml`（含**自动生成的 gateway 凭据**）。
`--init` 不覆盖已有钥匙；`--force` 重生成并明说"旧公钥验不了旧锚点"；`TUCK_HOME` 换根目录（**init / 默认审计链 / 日志同一个根**）。
`tuck --help` 末尾就是三步流程；没配置直接跑 ⇒ 打印"下一步"并退码 2。

### 2. 证轨要两件事：审计链 + 打开轮询

| 缺什么 | 现象 | 正解 |
|---|---|---|
| `[gateway] audit_path`（现在有默认 `$HOME/.helix/tuck/audit.chain`） | `/v1/audit` ⇒ `no_audit_chain` | 用默认或显式配 |
| 界面没加 `--enable-pollers` | 证轨显示"未接审计源" | `--enable-pollers --tuck-endpoint … --tuck-key …` |

验链与验签是两条命令（**当前未合并**）：
`tuck --verify-chain <chain>` / `tuck --verify-anchors <chain> --anchor-pubkey <pub.pem->hex>`。
篡改一条 payload ⇒ 前者 rc=1（`hash mismatch`），后者仍 ok —— **签名是真的、内容不是**，这正是两者分工。

### 3. 界面上的三盏灯（语义固定）

`anaphase ● tentacle ● tuck ◐ mind ○` —— 灰=未配置（不冒充绿）、黄=已配置无数据、绿=有数据、蓝=取到审计条目、红=出错。
灯只显示**值得看的组件**（`tentacle/flowmodus/mcp/glove` + 三个主件），**亮的在前、灰的在后**；其余内部检查（trace/ledger/judge…）不占位置。
数据来源：anaphase `/v1/health` 的 `checks[]`（同一端点一次拉取）。

### 4. 让 SA-Core 的决策**看得见**（`session_events_path`）

```toml
[anaphase]
session_events_path = "/tmp/anaphase-sessions"   # 不配 ⇒ SA-Core 照跑，但读数不落盘
```

配了之后，每次检索会在 `context/inject` 事件里留下 `choice`：

```json
{"type":"context/inject","data":{"nodes":20,"chars":800,"injected_chars":845,
 "choice":{"tiers":{"L1":17,"L3":3},
           "top":[{"id":"50e9826e…","activation":0.54,"phase":"liquid","tier":"L1"}]}}}
```

⇒ 实测读数：激活值 **0.30–0.54 且各不相同**、`from_vector=true`（不是持久化 heat 0.5）——**SA-Core 在跑**，不是"参数没送到"。

### 5. 时间：不注入，按需取（`memory_when`）

- 系统提示里**没有**时间戳（每轮只有 `now` 锚点）；记忆折叠保持纯文本。
- 需要"某条记忆何时发生"时，模型调用内置工具 `memory_when{ids:[…]}`，**本进程就地应答**（不跳 tentacle、不二次查 mind），结果带 `id/when/snippet`；id 编错 ⇒ 退回有界全量并给真实 id。
- 实测回答："你第一次提到 77 是在 **2026-12-06 03:38:15**"。

## 六、真链端到端（2026-12-09 · append-only）

**HTTP 侧多了两个可选键**（`GET /v1/agent/snapshot`，不是新端点）：

```
{"status":"Active",
 "snapshot":  { ecosystem, episode, ledger, mode, state },   ← 旧形状不变
 "projection":{ semantic_tree: [6], metrics: {ecosystem_down, ecosystem_total, ecosystem_up,
                                              episode_step, ledger_entries} },   ← 新增
 "manifest":  { actions, agent_name, layout_hints, version } }                  ← 新增
```

**为什么**：投影与 manifest 原来**只存在于 CAP 传输**（stdio/uds），任何走 HTTP 的客户端
（含仓内 `live-agent`）只能靠夹具 ⇒ 会画出一张"看起来对了"的假界面。
**实测教训**：只有快照没有 manifest 时，真节点绑到 `sidebar/conversation`，而夹具槽位叫
`tree/chat` ⇒ **静默回落**，界面像模像样但全是错位。

**怎么用**：`cellrix-cli run --mode stdio --exec <live-agent>`，`live-agent` 自带
`ANAPHASE_ENDPOINT`（默认 `http://127.0.0.1:50061`）；上游可达则转发真投影 + 真 manifest，
不可达则回落夹具**并在 stderr 具名**。

**判据**：`Cellrix/cli/tests/condition_hidden_reaches_screen.rs`
- 真链判别式：屏上必须出现 `├─`/`└─`（状态树）且**不得**出现裸 JSON 键名；
- 全绿（`ecosystem_down = 0`）⇒ 生态面板被条件挡下，状态栏必须 `[nodes:hidden N]`；
- 探活失败 ⇒ **具名 SKIP**（不静默通过）。

**当前真读数（2026-12-10）**：4/4 组件 Available · projection 6 节点 · manifest 4 槽位。
