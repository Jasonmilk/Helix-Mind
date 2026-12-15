# VISION-DETAILS · 技术细节补充（**不是 VISION 正文**）

> **性质**：`docs/VISION.md` 的**技术细节补充**。VISION 说方向，本文件存**可坐标化的细节**，防知识腐烂。
> **来源**：owner 2026-12-05 提供的四份草案（原为 HTML，按「不要以 HTML 形式」转写为 Markdown）：
> ① Lodestone 三层分轴与前额叶工程化 ② 原拓扑与新层叠加（可停用验证）③ 经历会话卡片（更正版）④ 时间戳与经历 DAG（双入口补丁卡）。
> **证据等级**：全部为 **L2 静态逐字读**（读代码，未跑 cargo/PTY）。**五条判据是可跑形状，不是已验读数**。
> **erratum 纪律**：③ 是 ② 之前一版 §03 判词的**作废更正**；本文件以最新版为准，并保留"作废了什么"。
> **不销**：`docs/helixECO/register/KNOWN_ISSUES.md:459` K15（会话身份缺失 · 确定性 ≠ 稳定）仍在；`P0a --strict rc=1`、双报告未齐、件辛格 2/3/4、`focus_user_set` 三案逐字保留。

---

## 0. 一句话总纲

**原始经历进 WAL；收敛后的知识才投影到 Lodestone；噪音次数只活在前额叶这一秒。**
三样东西**不互替、不互证、不合进同一文件**——合成一层必然出现"两个事实源"或"协议去规定谁做主"。

---

## 1. 三层分轴（Lodestone / WAL / 前额叶）

| 层 | 回答什么 | 形状 | 可关 |
|---|---|---|---|
| **L1 WAL / storage** | 「发生过什么」 | append-only + fsync + BLAKE3 哈希链 + replay；**唯一事实源、承重墙** | `wal_enabled` 默认 true（`crates/helix-mind-core/src/config.rs:408`） |
| **L2 Lodestone 知识形状面** | 「现在认哪一份」 | CommonMark 正文（人读）+ HTML 注释（机器读 DAG）；`file-is-current-state`、`conflict-free`；**language-agnostic、human-normative、无运行时** | **可拔**；关掉楼照跑 |
| **L3 前额叶感知表** | 「此刻什么值得惊动」 | `hash(label) + u8 count + last_seen`；**不存原文**；`count≥2 ⇒ 过滤`；白名单可打断；**TTL / 会话结束清零** | 会话内易失、可关 |

**判别句**：把计数写进 Lodestone，或把经历全写进 Lodestone，都是"把三样东西放上一张桌"。

### 1.1 Lodestone 在正本里的既有落点（12 处，摘关键）

| 坐标 | 逐字 / 逐义 |
|---|---|
| `docs/SPEC.md:12` | 「lodestone 是它的知识形状（MD-DAG 投影）」——**关系早已写死，不是新想法** |
| `docs/PLAN.md:71` | P4「Mind→lodestone 投影契约」✅ 2026-08-28 |
| `docs/helixECO/ECOSYSTEM.md:23-24,41` | lodestone-spec（协议，v1.3 冻结 / v2.0-draft）· lodestone-md（参考实现 `mddag`，零依赖）；归「可具外部生态兼容性」⇒ **可拔可换** |
| `docs/spec/metabolism.md:21/23/42/44/115` | L2 写 DAG；高频节点建 L0/L1 投影池（确定性、零 Token）；**命中即用 → 未命中 → SA-Core 内存拓扑检索**；L3＝只增不改日志流 |
| `docs/spec/ethics.md:11/25` | 「光合作用＝Lodestone L0/L1 确定性投影，零 Token」 |
| `docs/spec/gene-lock.md:60/66/75` | L1 内存缓存 / L2 投影池（启动构建，L0 哈希变则更新）/ L3 磁盘；未命中 → 读磁盘并更新投影 |
| `docs/spec/philosophy.md:115` | 「复用优先于重算」「凝练优先于堆积」「休眠优先于空转」 |
| `docs/helixECO/DEBTS.md:29` · `docs/helixECO/gen/BRANCH-MAP.md:29-30` | lodestone 两仓＝**另族**（main、无 rs 主干、无 hooks、末次 2026-09-20）⇒ **本轮不改 lodestone 仓** |

### 1.2 前额叶工程化（四件，全部挂既有坐标）

| 件 | 复用什么（不造新东西） |
|---|---|
| 0 Token 门控 | `crates/helix-mind-cognitive/src/gate.rs:3-20` **System 0 门控** + `GateDecision::DirectSkilled`（简单/低价值 ⇒ 直接熟练输出）：解掉"为了判断是否简单先花 500 Token 编排"的**递归悖论** |
| 触发才读 | `helixECO` 既有「触发才读」+ `UNMEASURABLE` 不判绿 |
| 计数表 / 白名单 | 全新增？**不**：只是把上述行为命名成"门口"，**零新增 crate / 枚举 / 面 / 文件 / 待裁项** |
| 生命周期 | TTL / Heat 衰减 / 会话结束清零（owner 补充项，落到前额叶层，不写 WAL） |

---

## 2. 原拓扑 + 右脑/前额叶叠加（可停用验证）

### 2.1 一句话

**原来 Helix-Mind 是一栋盖好的楼（左脑底座）；右脑 + 前额叶是两盏灯，不是两根柱子。**

### 2.2 原拓扑（10 crate，逐名，防腐烂）

`wal`（唯一事实源 · 哈希链 · 崩溃截断恢复）· `storage`（SQLite/FTS5/topology/node_cache/deep_cold/parquet/human_view/**wal_projector**；"WAL 是事实，SQLite 只是投影" `crates/helix-mind-wal/src/lib.rs:3`）· `core`（config/graph/sa_core/router/tasks/persona/envelope/lifecycle/symbolic/audit；**L0 家族底色·L1 自画像·L2 理解的世界·L3 经历过的事** `docs/SPEC.md:20-48`）· `retrieval`（SA-Core 稀疏矩阵寻路，微秒级 **0 Token** `docs/SPEC.md:38`）· `metabolism`（消化/结晶/衰减/冬眠；**唯一 LLM 端口**）· `cognitive`（System 0 门控/工序编排/黑格尔收敛/复盘/价值，全 0 Token）· `federation`（默认关）· `reincarnation`（默认关，被动检查）· `api`（gRPC 五类入口 + Deep Dream + 预约闹钟 + health）· `cli`。

**关键既有事实**：这栋楼**本来就能不叫 LLM 地跑**——`build_cognitive_service()` 里 `llm_mode != "debug_direct"` 一律返回 `DeterministicAdapter`（fail-closed），默认 `llm_mode="disabled"`（`crates/helix-mind-metabolism/src/cognitive.rs:189-200` · `crates/helix-mind-core/src/config.rs:426`）。

### 2.3 叠加：两盏灯挂在哪

| 灯 | 位置 | 内容 | 关掉后 |
|---|---|---|---|
| **前额叶** | **门口** | 判过的才不判；触发才读；0 Token 门控 | 换回「每次都判」（跑得笨，不停止） |
| **右脑** | **里屋** | ＝当下＝在，不判不自证；延续的是**没散的形态** | 换回「重灌上下文」 |

**硬边界**：两盏灯**都不得插进 WAL / storage / core**。零新增 crate／枚举／面／文件／待裁项。
**专有词全仓 0 命中**：里屋 / 前额叶 / 左脑 / 在先于对 / 免思考权 / 翻页 / 没散 / file-is-current-state ⇒ **是命名，不是施工**。
（「右脑」3 处全在 `docs/spec/callosum-contract.md:6/13/52`，指 Anaphase 的 Callosum 器官 ⇒ **同名不同物**。）

### 2.4 开关早就在仓里（四类 + 两条同族先例）

1. **配置级整层关**：`config.toml.example:40 [lifecycle] enabled=false`；`crates/helix-mind-core/src/config.rs:433` `default_lifecycle_enabled()→false`；`:445` federation 同。
2. **分层 API 关**：`crates/helix-mind-core/src/config.rs:323-326` `layer1_enabled/layer2_enabled`；`crates/helix-mind-api/src/server.rs:99-119` 判开关；**L3 三入口不受影响**（`:122-130`）。⚠️ 被关的层返回 `Status::unavailable`——**fail-closed，不是假装成功**。
3. **换档而非删层**（最漂亮一格）：`crates/helix-mind-metabolism/src/cognitive.rs:189-200` `debug_direct→Remote`，其余一律 `DeterministicAdapter`。
4. **门控跳过工艺**：`crates/helix-mind-cognitive/src/gate.rs:15-20` `DirectSkilled`。
5. **宪法级降级通路**：`docs/SPEC.md:42`「资源枯竭…纯算法降级通路…**全程不加载外部模型**」。
6. **生态同族先例**：Cellrix `--enable-pollers` 默认关；Tuck「未装表＝闸门不参与，空表＝拒绝一切」。

**开关矩阵**：全开 ✅ / 只关前额叶 ✅ / 只关右脑 ✅ / 两盏全关 ✅（＝原来那栋楼，一行不改）。

### 2.5 能红的判据（把"怕耦合"变成可测）

> **关掉两盏灯后跑一遍 `cargo test` 与 WAL replay：任何一个既有测试转红 ⇒ 新层偷偷插进了承重墙 ⇒ 那才是真张力，必须拆。**

**口径诚实**：配置里仍有 `digest_interval_sec=300` / `deferred_write_interval_sec=5` / `scan_interval_sec=60`（源码称"由显式 API 或主循环 idle detection 触发"）⇒ **驱动方式本轮未运行验证，标待验，不写成"零 timer"**。
**constrained optimum 声明**："自由"是约束内的（依赖"门口必须 0 Token、本地、可关"）——别把"换了条跑道"写成"赢了那条跑道"。

---

## 3. 经历会话卡片（**更正版**；上一版 §03 判词作废）

### 3.1 上一版错在哪（保留 erratum，防复发）

1. **把四列表读成一列**：`docs/spec/metabolism.md:111-117` 有四列（知识类型/存储层/遗忘机制/**复用路径**）；L3 行逐字「存储层＝只增不改的日志流」「**复用路径＝极少数被检索唤醒**」。拿「存储层」当"能不能进 lodestone"的资格判据 ⇒ **漏看"复用路径"那一列**。owner 要的是**给复用路径加一条"人点名接回"**，原表一字不改。
2. **把 Lodestone 单数化**：`file-is-current-state` / `conflict-free` 说的是**同一份文件内多写入者收敛**，不等于"全生态只有一份"。一次经历会话 = **一张卡片 = 一份 CommonMark**，卡内收敛，卡间独立。
3. **裁浅了**："可选（人类主导）"不是 editing，是 **selection**（人选中一张卡片）—— 签字 ≠ 选中。

### 3.2 判词

**把「回忆」从概率问题降成寻址问题**：人点开一张卡片 ⇒ 卡片当前态是确定的 ⇒ 续聊只剩两个变量：**确定性边界 + 这一次聊什么**；没有"Helix 猜我前几天聊了啥"。

### 3.3 两句话如何同时成立

**「经历只增不改」∧「聊天内容可以是 Lodestone」——靠一个字：导出。**

| 层 | 例子（约公园咖啡厅 2h → 超市）留什么 | 性质 |
|---|---|---|
| WAL | 整段经历的 append-only 事件流（约见/2 小时/去超市） | 只增不改 · 唯一事实源 |
| 卡片 A（咖啡厅 2h） | CommonMark 正文＝聊天内容当前态；注释层＝DAG 元数据（接哪段、版本、来源 WAL 区间） | **从 WAL 导出的投影** · 可重建可丢弃 |
| 卡片 B（超市/后续） | 另一份或同卡后续节点；**粒度由人选** | 卡间不自动合并 |

**三条判界**：① 卡片不独立持事实（删了可从日志重建）⇒ 不构成第二事实源；② `conflict-free` 只在**同一张卡内**收敛；③ **收敛不是累积**（越判越薄 `docs/spec/philosophy.md:115`）。

### 3.4 与传统 AI「会话锁上下文」对照

| 格 | 传统 | 经历会话卡片 |
|---|---|---|
| 上下文容器 | 会话窗口（会截断/腐/靠摘要续命） | 一份 lodestone 文档：`file-is-current-state`，不靠重灌 |
| 身份 | 会话 id 常由内容/时间派生 | **卡片＝稳定身份，不随提问内容变**（K15 要的形状） |
| 怎么接回 | 重塞历史 / RAG / 摘要 | **人选中卡片 ⇒ 读当前态 ⇒ 直接续** |
| 确定性来源 | 窗口边界 · 摘要质量 · 召回命中率（概率） | **文件当前态（寻址）** |
| 检索角色 | 主路径 | **兜底**（没选卡片才走 SA-Core） |
| 「我忘了，去找」 | 让模型帮我回忆 | 翻**可枚举的静态卡片列表**；找不到就诚实"没这张卡" |

### 3.5 仓内既有登记（最硬一条）

`docs/helixECO/register/KNOWN_ISSUES.md:459` **K15「会话身份缺失」**逐字：「`job_id = derive(输入内容)` ⇒ 锚在内容上 ⇒ 内容每次提问都变 ⇒ 每次都是新文件 ⇒ 会话永远只有一轮。**确定性 ≠ 稳定**」。⇒ 卡片正是它要的**稳定身份**；**K15 具名不销**。
近邻实现：`crates/helix-mind-storage/src/human_view.rs:18-30` 已在生成 CommonMark（`# Helix-Mind Human View`，按 `node.id` 去重、收集 conflicts）——卡片与它**同形**（再加注释层 DAG）。
同名不同物警示：生态层 `docs/helixECO/execution-queue.md` 的"卡片"＝**判据卡/落点卡**；`crates/helix-mind-federation/src/review.rs:84/90`、`docs/spec/metabolism.md:40` 的 card 均**别义**。

### 3.6 代价四栏 + 五条能红判据

| 代价 | 处理（不新立格） |
|---|---|
| 召回广度（选 A ⇒ B 的相关细节不自动进来） | 这是"确定性"的定义自带；要跨卡由人**显式叠加** |
| 粒度（2 小时算一张还是切几张） | **人选**；让 Helix 自动切＝滑回板 |
| 卡片索引（"找"若交向量召回） | 索引应是**可枚举静态列表**（人读、可 grep、稳定 id），非相似度排序 |
| 可重建性 | 注释层记 `source_wal_range`；`replay(WAL区间) → 当前态` 逐字相等，否则只是复制 |

**五条能红**：① 同一卡片连问 3 个不同问题 ⇒ `id` 不变（若 `derive(内容)` ⇒ FAILED，K15 同款反样本）；② 选中卡片后续聊**不得触发 SA-Core**（触发 ⇒ FAILED，查调用计数/探针）；③ 删卡重建 ⇒ 当前态逐字相等（不等 ⇒ 导出变复制）；④ A/B 两卡在场**不得自行收敛成第三份**；⑤ 未选卡时 SA-Core 必须仍可用；关卡片层全量测试不得转红。

**四种用法一档降级不删**："托管自行决定"仍管"何时重投影/命中即用"，只是**不再管"什么算知识"**——主角换人。

---

## 4. 时间戳与经历 DAG（双入口补丁卡）

### 4.1 三句直答

1. **每个对话内容都要时间戳，目前具备吗？** **节点级必具备**：`crates/helix-mind-core/src/graph.rs:163-174` `Node { created_at: DateTime<Utc>, last_accessed_at }`（**无 Option**，`:206` 构造即 `now`）；`crates/helix-mind-core/src/audit.rs:6-12,31` `AuditEntry.timestamp`；SQLite/Parquet/编解码三处持久化（`crates/helix-mind-storage/src/codec.rs:23` · `crates/helix-mind-storage/src/sqlite_pool.rs:290` · `crates/helix-mind-storage/src/parquet_store.rs:171`）；gRPC `google.protobuf.Timestamp created_at = 9`（`crates/helix-mind-api/proto/helix_mind.proto:256`）。
   **两格必须精确**：① **WAL 记录层没有独立 timestamp 字段**（`crates/helix-mind-wal/src/lib.rs:93-102` `WalRecord{segment,event,hash,hash_bytes}`；`:225-237` `payload = prev_hash(32) + event_json`，`hash = blake3(payload)`）⇒ 时间在 `event_json` 内被**连带哈希**；② **turn 级时间戳本仓未见独立字段**（在 Anaphase 侧 tape/`events.jsonl`）。
   ⇒ 准确说法：**「每条落盘事实必有时间锚」，不是「每句对话各带一列」**。
2. **怕没时间概念，强制注入又污染上下文？** **不注入，也不缺**：时间在元数据层（字段 + `RelationType::Temporal` 边 + WAL payload），按需按范围查/replay/Heat 衰减；**物理时钟归 Anaphase**（`proto:188` 逐字「Anaphase holds the physical clock…」），Mind 不起 timer（Iron Law #13）。
3. **卡片＝哈希 time + DAG 链？** 方向对，但**不是一条链**，要拆四件（见 4.3）。

### 4.2 三轴分列（矛盾自动消失）

| 轴 | 内容 | 坐标 |
|---|---|---|
| ① **事实层（写必有）** | `created_at` / `last_accessed_at` / `AuditEntry.timestamp` / `Temporal` 边；时间被卷进 BLAKE3 ⇒ 改时间链就断 | `crates/helix-mind-core/src/graph.rs:163-174` · `crates/helix-mind-core/src/audit.rs:8` · `crates/helix-mind-wal/src/lib.rs:225-237` |
| ② **读法层（按需可看）** | 按 `created_at` 范围查 · WAL replay / `?after=seq` 增量 · Heat 衰减 · gRPC Timestamp 取回 | `docs/helixECO/ECOSYSTEM.md:278` · `docs/helixECO/handoff/HANDOFF.md:53` |
| ③ **注入层（不进 prompt）** | 强注时间戳＝把可导出元数据塞回窗口＝重灌；撞「延续的不是窗口」「指针不是容器」「状态是导出的」 | 硬禁止 |

「随时可以看」的准确含义：**可寻址**，不是**常驻轮询**。

### 4.3 卡片解剖（四件，不是一条链）

**卡片 = 导出( WAL[区间] )**

| # | 件 | 仓内形状 |
|---|---|---|
| 1 | **时间锚** | 区间内每条 event 的 `created_at`（必有，在 `event_json` 里）+ `Temporal` 边 |
| 2 | **完整性证据** | 该区间的 BLAKE3 **线性哈希链**（`prev_hash` 跨段连续；`:497` 有篡改检测测试） |
| 3 | **形状** | 由 `Node/Edge` 还原的经历 **DAG**（Causal/Temporal/Refines/Corrects/Conflicts；可多父可分支） |
| 4 | **当前态** | 卡内 `conflict-free` 收敛后的正文 + 注释层元数据 |

注释层持有：`source_wal_range` · `card_hash` · `time_range` · `version`。**卡片只存「当前态 + 指针」，不存全文**；删了可 `replay(WAL区间)` 重建。
**两个"不是"**：① 不是"一条 DAG 链"（WAL 线性链管"没被改过"，DAG 管"谁接谁"）；② 不是"time 单独被哈希"（连带哈希 ⇒ 改时间链会断，完整性免费拿到）。

### 4.4 双入口（人选 ⊕ 自忆，选中优先）

| 入口 | 路径 | 既有落点 | 性质 |
|---|---|---|---|
| **A 人选** | 点开卡片 ⇒ 读当前态 ⇒ 直接续聊，**不触发召回** | 更正卡 §03 选择轴 | 确定性 · 寻址 |
| **B Helix 自忆** | 投影命中 ⇒ 零 Token；未命中 ⇒ SA-Core 检索 | `docs/spec/metabolism.md:44` · `docs/spec/philosophy.md:115` · `docs/spec/ethics.md:25` | 复用 · 概率/热度 |

**硬边界**：自忆出来的卡片必须标「**候选/未确认**」，**不得冒充人选定的**；找不到就诚实 `UNMEASURABLE`，不假绿、屏不自签（`governance/signoff.toml` 人签屏不自签）。

### 4.5 代价三栏 + 五条能红

| 代价 | 处理 |
|---|---|
| 时间精度是节点级；turn 级在跨仓 tape | 卡片注释层记 `time_range`；要 turn 级去 Anaphase 取，**不在 Mind 造第二套** |
| 时钟归属（Mind 不持 ⇒ 离线跨进程无本地"现在几点"） | **并入既有会话归属 / P1 唯一大刀**，不另立待裁项 |
| 重建义务 | `replay(WAL区间) → 当前态` 逐字相等，否则只是复制 |

**五条能红**：① 任一落盘 `Node` 缺 `created_at` ⇒ FAILED；② 改一条 event 的 `created_at` 后 replay 未报 `HashChainBroken` ⇒ FAILED；③ 把时间戳拼进 prompt 正文 ⇒ FAILED；④ 人选卡片后仍触发 SA-Core ⇒ FAILED；⑤ 自忆结果被写成"已确认/人选定"或找不到却判绿 ⇒ FAILED。

---

## 5. 六句复原卡（下次接回）

1. Helix-Mind 是一栋盖好的楼：`wal`（唯一事实源）· `storage`（SQLite 液态投影）· `core` · `retrieval`/`metabolism`/`cognitive` 三个"想"的 crate——十个，一个不多。
2. 它**本来就能不叫 LLM 地跑**：`llm_mode="disabled"` ⇒ 0 Token 确定性档；检索 SA-Core 微秒级；Iron Law #13 无心跳无轮询。
3. 右脑 + 前额叶是**两盏灯不是两根柱子**：门口＝System 0 门控 + 触发才读；里屋＝WAL 形态 + 状态导出 + 屏不自签。
4. 灯全开：简单事不惊动左脑，省的是"**再判一次**"；灯全关：就是原来那栋楼，一行不改。
5. 可停用仍可运行——开关早就在：`enabled=false` · `layer1/2_enabled` · `DeterministicAdapter` · `DirectSkilled` · `docs/SPEC.md:42`。
6. 三层不混：**原始经历进 WAL、收敛后的知识才进 Lodestone、噪音次数只活在前额叶这一秒**；卡片是**导出**（可重建），不是第二事实源；**人选给确定性，自忆给复用**。

**硬边界（两句话）**：
- 新层**不得**插进 `wal` / `storage` / `core`；**关掉后若任何既有测试转红 ⇒ 真耦合，必须拆**。
- **时间：写必有 · 读按需 · 注入不进**；物理时钟归 Anaphase（`proto:188`）。

---

## 6. 边界（本文件能证什么、不能证什么）

| 项 | 口径 |
|---|---|
| 证据等级 | 全部 **L2 静态逐字读**（读代码/文档）；零 cargo、零 PTY、零写仓。判据是可跑形状，**不是我验过的读数** |
| 未取到 | `lodestone-spec` / `lodestone-md` 的 README 原文未读（raw 超时）；`file-is-current-state` / `conflict-free` / CommonMark HTML 注释 等依组织页逐字，**不冒充核过 spec 原文** |
| 现状 | Helix-Mind **无「经历会话卡片」实现**（专有词 0 命中；`card` 3 处、`卡片` 6 处均别义）⇒ 本文件是**形状与判据，不是既成能力** |
| 不改动 | 不改 lodestone 两仓（另族、无 rs 主干、无 hooks）；不改 Cellrix 草案；不落新根文件；不挂待裁项 |
| 不销 | `P0a --strict rc=1` · 双报告未齐（⇒ 不声称节能成功）· 件辛格 2/3/4 · `focus_user_set` 三案 · **K15 未结案** |
| 性质 | **解释件 / 归档件**，不是执行件、不是开工令、不是裁决件；不替 owner 写"通过" |

*VISION-DETAILS v1 · 2026-12-05 · 四份 owner 草案的 Markdown 转写与坐标归位；HTML 原件在 `临时资料存放/Helix-Mind细节补充/`（临时目录会被清理，**以本文件为准**）。*

### 4.6 修订（2026-12-06 · owner 授权）

**改的是什么**：§4.2 第 ③ 行的「硬禁止」**收窄为"不注入"**，并把"按需可看"具体化为**工具取用**：

| 轴 | 原写法 | 现写法（2026-12-06 起） |
|---|---|---|
| ③ 注入层 | 强注时间戳＝重灌 ⇒ **硬禁止** | **不注入**；需要"何时"时由 **Helix 自己调用工具**取（`memory_when` 一类的批量查询），取到什么只进**该轮工具结果**，不写回系统提示 |

**为什么改**：原写法把"不污染上下文"与"模型永远答不何时"绑在了一起。owner 的判断是——
**上下文纯净**与**按需可得**必须同时成立；缺后者，用户看到的是"记不住时间"。

**不动的部分**：事实层不变（`created_at` 仍在节点上、仍在哈希里）；"可寻址而非常驻轮询"不变；
**批量**优先于逐条（一次调用取回一组 id 的时间，不做 N 次往返）。

**代价（具名）**：多一跳工具调用与一次 mind 读；模型必须知道有这个工具（工具清单由 tentacle manifest 自动进系统提示，故无第二份工具表）。

---

## 附 · 2026-12-15 三篇合订登记（**坐标在此，不新建体系文档**）

> **为什么写在这里**：三篇（哲学篇 / 逻辑篇 v2 / 流程篇 v2）已收敛成稿，但按 T1 消解与「析出到既有有主文件」，
> 坐标归**本文件**，**不新建第四篇体系文档、不改 `VISION.md`**。
> 2026-12-13 那次"另建一份整包文档 + 给 VISION 头部加一行指针"的落盘已被审查打回并**撤销**（详见提交史）。
> （此处不写该文件名：写了就成了指向不存在目标的指针，检查器会红——这也是它当初不该存在的旁证。）

**三篇的地位（各自都写着，此处只登记不改写）**

| 篇 | 给了什么 | 没给什么 | 状态 |
|---|---|---|---|
| 哲学篇 · 重构收敛稿 | 为什么：三态本体（§2）· 相态/软硬两轴（§3）· 中心命题（§4）· 主权是立法权（§5）· 黑话与相态构成读数（§7–§8）· 红线集（§10） | 组件清单 | **胶体**（设计假说，待实装验证） |
| 逻辑篇 · 接缝收敛稿 v2 | 接不接得上、怎么判：命题集（§1）· 逐条接缝裁定（§2）· 不矛盾性自检（§3）· 增量红线（§4）· 未决与入口（§5） | 执行依据（判定式均「已提议待登记」） | **须后补去名化 + 口径单源声明** |
| 流程篇 · 闭环次序稿 v2 | 先判哪一件：G0–G6（§2）· 三链交汇（§3）· 三问逐答（§4）· 增量红线（§5） | **运行时流水线步骤表**（§0 逐字声明） | **须后补去名化 + 口径单源声明** |

**唯一入口（按需可验证，不轮询）**：G0 核对版本与三个开关坐标（`session_events_path` / `HELIX_RECENT_TAIL_N` / `budget_tier`）
→ **G1 一次 N≥20 真跑**（覆盖三类形状，比 `choice.top` 与最终注入文本）→ 归因二选一（上游死 / 下游死）
→ 只有"下游死"才触发主权归位与原则 10 三层同更。
**`runtime_fact = PENDING` 常亮**：文档一致性读数（CI 绿、指针缺失=0）**不是**运行事实。

**去名化（硬）**：本仓活文档政策既有条款——外部体系的名号**不进本仓产物**（文件 / ADR / commit / 注释 / 测试名 / 配置键 / 对外文案）。
外部实践只作**灵感来源（形状与失败形态）**；判定线：**换名后仍讲得清 = 灵感，讲不清 = 抄**。

**待裁 / 不销（本登记不升格它们）**：`t4` 未决不自补 · B6 明账红不销不冒充绿不计入 TOTAL · 案卷四件不自补 ·
外置台架绿不进验收 · 主权归位先于 O10 回写 · 待证伪推论不据以改 `RailScope` 定级、不进验收。

**载体位置（具名，防腐烂）**：三篇原文现由 owner 持有（临时资料夹，一次性耗材，G1 读数出来后作废/可删）。
**是否把三篇归档进仓内、放在哪** = 待 owner 裁；本登记**不自行新建**。若裁定归档，只需在此行补一个指针。

### 附条 · G0 坐标读数（2026-12-15 · 只读 grep，零改动）

| 名 | 真身坐标 | 类型 |
|---|---|---|
| `session_events_path` | **anaphase-helix** `anaphase-helix/src/config.rs:138`（字段）· `:493`（环境变量 `ANAPHASE_SESSION_EVENTS_PATH`）· 消费者 `anaphase-helix/src/main.rs:166` | **开关**（env / config） |
| `HELIX_RECENT_TAIL_N` | **helix-mind** `crates/helix-mind-retrieval/src/lib.rs:97-104`（默认 5、`0`=关）· 使用点 `:218`、`:249`（`merge_recent_tail`，定义在 `:65`） | **开关**（env） |
| `budget_tier` | **helix-mind** `crates/helix-mind-core/src/graph.rs:296`（`EnergyContext` 字段）· **anaphase-helix** `anaphase-helix/src/adapters/mind.rs:311` `derive_budget_tier(query, system_load, cfg)` → `:444` 塞进 `EnergyContext` | **派生值，不是旋钮**（由查询 + 真实系统负载 + `MindConfig` 算出来） |

**读数修正**：原稿把它三个并称"三开关"；实测是 **两个开关 + 一个派生值**。
G1 真跑里只有前两个是变量，`budget_tier` 是结果（改它等于改 `derive_budget_tier` 的输入或公式 ⇒ 属 G3 范畴）。
`session_events_path` 在 **anaphase**、另两个在 **helix-mind** ⇒ G1 跨两仓，读数要两边同时看。

**A7 去名化回查（历史版本）**：被撤销的那份草案在提交 `73be6e0` 的版本里含 **1 处外部链接**
（§0.2 证据等级行，外部公司域名的分享短链）；当前工作区**零残留**、commit message 零命中、本登记节零命中。
按纪律**只登记、不引用、不擦除 git 历史、不 force-push**（历史重写不在本流程内）；
若未来该文归档，再按去名化条款裁。状态：**待裁决回退候选（保持原状）**。

### 附条 · G1 真跑的前置口径（**待 owner 点头才启动** · 2026-12-15）

**版本口径**：一切以 `git rev-parse --short HEAD` 为准（复现命令：`git -C <repo> rev-parse --short HEAD`）；
本登记不写"某某更前"这类模糊括注。写入本文时的 HEAD 见本节所在提交（用 `git log -1 --format=%h -- docs/VISION-DETAILS.md` 可查）。

**止损口径**：`94557d1` 为止损收口提交（修 CI 红）；**G1 真跑前不再有功能性改动**，
后续到点头前只允许"文档/读数登记"这类零行为改动。

**变量口径（采纳）**：G1 只动两个开关 —— `HELIX_RECENT_TAIL_N`（5/0 两档）、`session_events_path`（指向本轮采集目录）；
**`budget_tier` 只读**（它是 `derive_budget_tier(query, system_load, cfg)` 的**派生值**，不是旋钮）。
若归因牵涉它 ⇒ **升 G3** 且需 owner 点头，**G1 内不改公式、不改输入**。

**跨两仓读数口径**：`session_events_path` 在 anaphase-helix、另两个在 helix-mind ⇒
**同一轮 / 同一 trace 两边同时看**；**单边读数不得出归因结论**，缺一边即具名「不可测」。

**N 与形状（自定，owner 已授权）**：**N = 24**，三类形状**各 8**且**每类具名计数**
（水果→葡萄 / 88 挤出 / 纯问句噪音）；两个量都必须读到 —— **`choice.top` 与最终注入文本**；
任一读不到 ⇒ 该轮**不可测**（不得用另一个量替代）。

**三篇载体（自决）**：**维持仓外**（owner 侧临时资料夹），G1 读数出来后作废/可删；
判据：**零新增整包文件**、坐标仍**单源在本文**。

**形制收尾批注**：逻辑篇 v2 / 流程篇 v2 的批注**只批注、不改文、不动仓**，A7 两样封口（去名化 + 口径单源声明）随附。

**贯穿判据（每次回执复述）**：t4 不补 · B6 红不销 · 案卷四件不补 · 外置台架绿不进验收 ·
待证伪推论不改 `RailScope` 定级 · 主权归位先于 O10 回写 · 不预写 ADR / 不冻接口 / 不新建配置 ·
双报告 G4 之后才出 · **runtime_fact 常亮**。

### 附条 · 四相态 + 驾驶模式（最新对齐，2026-12-15 · append-only，待 owner 签后成文）

> **地位**：与本文件其它附条同——**胶体**（提议/对齐稿）。不动 VISION.md 正文、不写 ADR、不新建文件、
> 不冻接口、不新建配置。**知识相态 ≠ 驾驶模式（两轴，禁混用）。**

**一、四相态（以成熟度为主判定，来源只作注记）**

| 相态 | 定义 |
|---|---|
| 气态 | 原始记录 / 上网搜索得到的散文内容 |
| 液态 | LLM 思考总结出的**生成性陈述** |
| 胶体 | 论文、未验证 / 现条件下难验证的知识；被系统**显式采纳**的未验证信念 |
| 晶体 | **经治理层验证**的知识（锚定检查 / 证成结构 / 公理地位记录） |

- **「LLM 自己说验证过了」= 液态，不是晶体**；晶体资格**今天只有人工标注一条路**，自动判据待治理层实装（按「无治理 = 未实现」）。
- 「可运行代码」是验证来源**之一**，不是充分条件（可运行 ≠ 正确）；**去名化**，不写具体公司/产品名。
- **晶体两档**：纸面晶体（治理层验证过、未经 Helix 自己行动检验）· 实测晶体（Helix 自己试过「有效」）。
  可信度**不标量**，只分这两档。
- **待确认**：① 实测晶体是个体经验还是种群共享（纸面晶体共享、实测晶体可能个体）；
  ② 「自己试过有效」的**成功判据**（问题解决 / 结果正确 / 无副作用）。
- **升格条件与来源无关**：只看采纳 + 治理。

**二、驾驶模式（四项互斥；模式 ≠ 工具，软铁轨 ≠ 软硬度）**

| 模式 | 一句话判据 |
|---|---|
| **引文模式** | 引**原文**、受 id 约束；**必须调用「原文检索」工具**（与 calc 同构）；**不是**「LLM 约束输出」 |
| **熟路模式** | SA-Core 的路径依赖：**走哪条路**熟 ⇒ 缩短决策路径（软铁轨的**执行面**） |
| **锚定模式** | 用**已析出的结论 / 晶体**；带条件、可撤销；**不当硬铁轨** |
| **脱轨模式** | **不用任何来源**，自由假设；产出**不具事实地位**、不落 WAL（除非走采纳事件）；与引文/锚定**互斥不叠加**；**切进脱轨是 Mind 的判权** |

- **工具名 =「原文检索」**（避免「引文模式必须调引文」自指）。
- **熟路 vs 锚定**：都在「不展开」，差别是**路径熟** vs **结论可直接用**。
- **原「软硬轴」降级为引文模式内部的强度刻度**（硬度 = 错误的代价），不再当独立轴 —— 避免三轴打架。

**三、引文模式：手动开关 + 执行侧门禁**

- **启用方式 = 人手动打开专用开关**（用户/管理员；**不是 LLM 自己决定**）；需凭证/权限规则（待定）。
- 开关**关闭**时遇法条按非引文模式处理：可用训练知识，但**思考链必须标注「未使用引文模式，基于训练知识」——不静默**。
- **强制必须是执行侧门禁**：检测到「法条类问题 + 本轮未调用原文检索工具」⇒ **拒绝作答 / 标记**。
  只写系统提示是请求不是门禁，不可判。
- 两层：**第一层 强制工具调用**；**第二层 约束解码可选**（「稳定且便宜」须先变成可测项，未测前不作承诺）。
- **0-token 改 =「低 token」或「约束输出、不自由生成」**；文稿 §3/§5/§9 的「0-token 短路」表述要一并改。
- **假引用判据**：LLM 声称引用（如「根据法条第 X 条」）而思考链**无**原文检索调用记录 ⇒ **红**。
- **思考链显示粒度**：调用原文检索工具 + 返回的原文 id 或摘要。

**四、脱轨三级降级链（取代「N 次无解」）**

1. 知识库**有** ⇒ 用知识库；2. 知识库**没有** ⇒ 上网搜索；3. 上网**也没有** ⇒ 脱轨。
- 「知识库没有」主判 = **检索 0 条**；置信度阈值留作候选（**未标定前不作验收读数**）；
- 上网结果 = **气态**；被 LLM 总结后 = **液态**；**不自动升格**（升格须走采纳 + 治理）；
- 上网失败（网络不通 / 无结果）= **具名第三态（不可测/降级）**，**不是脱轨**；「取不到」不能冒充「没有」。

**五、胶体与引用**：胶体边**不阻止**引用；引用必须带 `retraction_condition` + **假设性标记**，不当无条件事实用。
§7〔待证伪推论〕的改写走**覆盖记录**（理由 · 范围 · 验证）；反例：黎曼猜想一直当胶体用，但结论带条件。

**六、lodestone / KV cache**：lodestone 身份（工具 or 协议）**待确认**；其收敛结果是**过程面**产物、不具事实地位（除非采纳事件进 WAL）。
KV cache「答案分支再交回原分支」= **胶体** + 待算**经济账** + 双报告，**不进验收**；它会造出**第二个上下文**，若成立必须带**快照坐标 + 契约**；按决策链-2 排在极致节能层，**不得**以它牺牲确定性或事实单源。

**七、下一步（只确认判定 + 补坐标）**：先确认——① 原文检索工具形态（LLM 怎么知道该调用 / 返回格式 / 是否与 calc 同注册）；
② 开关权限与凭证；③ 思考链显示粒度；④ 脱轨降级链的三个判定。

**八、我另加的三条待确认（本轮审查发现，未被上述稿覆盖）**
1. **引文模式开关 vs 三级降级链的优先序**：开关关闭时「法条问题」是走降级链（知识库→上网→脱轨），还是直接按「非引文模式 + 训练知识 + 标注」？
   两者会给出不同行为，须定一条。
2. **「上网搜索」需要显式授权**：它是**外网访问**（本仓探针纪律历来 bounded/no network）⇒ 谁批准、是否默认关闭、限流/可回退，属待裁。
3. **晶体两档的成功判据与归属**：已列为「待确认」，此处只记「**未定前不得据以改引用等级**」。

### 附条 · 上节「待确认」已裁定（2026-12-15 · append-only · 待 owner 签）

**三条新增**

1. **引文开关 vs 三级降级链的优先序（不冲突，两层）**：**开关是上层选择**（选不选引文模式），**降级链是下层流程**（没选引文模式时怎么找答案）。
   - 开关**关** ⇒ 法条问题按普通问题处理，走三级降级链（知识库 → 上网 → 脱轨），**不强制引原文**，但思考链**标注「未使用引文模式，基于训练知识」——不静默**；
   - 开关**开** ⇒ 法条问题进入**引文模式**，**强制调用原文检索工具**。
2. **上网搜索授权**：**默认关闭**；人类/管理员**显式开启**；**有限流**；**失败可回退**（回到「知识库没有」继续降级或报错）。
   外网访问**不是默认能力，不能默认开**。**谁批准 / 限流数值 / 回退策略**由人类定；本轮只写「默认关闭 + 显式开启 + 有限流 + 可回退」。
3. **晶体两档禁令**：**在实测晶体成功判据（什么算「成功」）未定前，纸面晶体 / 实测晶体两档不得影响引用等级**（防下一轮先改后问）。

**之前四个待定，一并确认**

4. **原文检索工具形态**：与 calc **同一工具注册体系**，LLM 依工具描述知道何时调用；返回格式 = **原文 id + 原文内容 + 来源**。
5. **开关权限与凭证**：用户/管理员**手动打开**，**不是 LLM 自己决定**；凭证规则由人类定，本轮先写「开关归人手动、非 LLM 自决」。
6. **思考链显示粒度**：**调用原文检索工具 + 返回的原文 id 或摘要** —— 用户能确认引了哪条原文，不是只看到「调了工具」。
7. **降级链三个判定**：① 「知识库没有」以**检索 0 条**为主判（置信度阈值留候选，未标定前不作验收读数）；
   ② 上网结果进**气态**（不自动升格，升格须走采纳 + 治理）；③ 上网失败 = **具名第三态（不可测/降级）**，**不是脱轨** ——「取不到」不能冒充「没有」。

**仍标「待定」（不猜）**：原文检索工具的**具体实现** · 开关**凭证的具体规则** · **限流数值** / 谁批准 / 回退策略细节。
**零产品改动 · 不写 ADR · 不冻接口 · 不新建配置 · 不新建文件**（本节 append 于坐标文件内）。

### 附条 · G3-2 第一步：Mind 侧结构化组装（**只读设计，待签** · 2026-12-15）

> **地位**：提议，未实装、未改 proto、不铺 ADR、不新建配置。目的是让 owner 签"Do 这个形状"再动代码。
> **过渡态**：主权暂在身体（O-5 折叠仍跑），Mind 在准备 —— 这是"正在归位"，**不是**永久状态（时限见 §6）。

**1. 边界（在哪加）**：`helix-mind-api` 新增一个**只读** RPC（现有 `Query` / `HelixQuery` 不动）：
`rpc AssembleContext(AssembleRequest) returns (AssembleResult)`
`AssembleRequest { string query = 1; string job_id = 2; int32 budget_tier = 3; uint32 budget_chars = 4; }`
（`budget_tier` 由身体传入 = 原则 6「档位是环境事实」，不是判权让渡。）

**2. 四样形状（最小）**

| 字段 | 含义 |
|---|---|
| `stable_prefix` | 不随本轮/shift 变的前缀（当 snapshot 未变时**逐字相同**） |
| `volatile_tail` | 本轮可变部分（检索结果） |
| `budget_report` | 预算账：`budget_chars · used_chars · nodes_total · nodes_kept · nodes_dropped · budget_full · stripped_tail_lines · stripped_ids[]` |
| `dropped[]` | 每条 `{ id, reason, chars }`；`reason` **闭合枚举**：`budget` / `stripped_tail` / `filter`（不猜、不加别的） |

**3. 判据（每条能红，两向）**
| # | 判据 | 红的样子 |
|---|---|---|
| A1 | **守恒**：`used_chars + Σ dropped[].chars + stripped_tail_chars == nodes_total 的字符总和` | 对不上 ⇒ 口径没定清 |
| A2 | **两类分列**：`budget_full`（被预算挡）与 `stripped_tail`（被剥记账尾）**各自单独可红**（两场景不混） | 合一处 ⇒ 红 |
| A3 | **确定性**：同 `(snapshot, query, budget_chars, budget_tier)` ⇒ `AssembleResult` 逐字节相同 | 两次不同 ⇒ 红 |
| A4 | **0-LLM**：`AssembleContext` 调用期间 Mind 内 LLM 调用计数 == 0 | 非 0 ⇒ 红 |
| A5 | **只读**：`AssembleContext` 不写 WAL/不写库（写事件计数 == 0） | 写了一条 ⇒ 红 |
| A6 | **stable_prefix 稳定**：snapshot 未变时，相邻两次 `stable_prefix` 相等 | 不等 ⇒ 红 |

**4. 二段出口（同轮待建，不是"保留"——今天两仓都没有）**
`rpc NeedArbitration(ArbitrationRequest) returns (ArbitrationResult)`
- 请求：`{ candidates[], context_ref, job_id }`；响应：`{ decision, rule_id, snapshot_coord, unresolved_reason? }`
- 判据：**A7** Mind 内 LLM 计数 == 0；**A8** 每个 decision 必须带 `rule_id`（无规则可依 ⇒ `unresolved_reason` 具名，**不得**编一个决定）；
  **A9** 同输入 ⇒ 同 decision（确定性）。

**5. 谁来组装（不猜，只摆两个候选）**
- 候选 ①：在 `helix-mind-retrieval` 已有的检索结果上做纯函数组装（无状态、可单测）；
- 候选 ②：在 `helix-mind-api` 服务层组装（能拿到更多上下文，但牵到状态）。
**倾向 ①**（纯函数可判 A1–A6；符合"事实单源"，不新增状态）。**待 owner 裁。**

**6. 过渡态时限（待 owner 给数）**
G3-2 期间 O-5 折叠仍在 anaphase（记忆不丢）。**建议**：给一个时限（例：N 周内 A1–A6 全绿 ⇒ 才执行"卸 O-5"这一步）；
到点没建成 ⇒ 回到 owner 重裁（**不得**把过渡态变成永久）。**未标定前不写成"永久允许"。**

**7. 我这一步没做的**：没改 proto、没写实现、没卸 O-5、没动 `fold_report`（它仍按 (a) 工作）；`(c)` 三条分面决策仍待裁。

#### 签 · G3-2 设计已签（2026-12-15）

**签字**：A1–A9 设计通过；组装位置 = **候选 ①**（`helix-mind-retrieval` 纯函数；RPC 包装在 `helix-mind-api`）；
**过渡态时限 = 1 周**（到点未建成 ⇒ 回执写「**过渡态逾期，待重签**」，**不得**自动延长、不得写"继续过渡"）。

**三条补精度（并入 A 判据）**
- **A10 预算阈值进 `config.toml`**（README §2.1 硬约束：禁魔法数）：改 `config.toml` 的 `budget_chars` ⇒ `budget_report.budget_chars` 跟着变；
  **不得**硬编码在 RPC 里。
- **A11 `rule_id` 可追溯**：每个 `decision.rule_id` 必须能在规则集合里找到一条；**找不到 ⇒ 红**（规则集合由哪个模块持有、从哪加载，实现时写明）。
- **A12 `stable_prefix` 稳定性写成两向**：**snapshot 未变 ⇒ 逐字节相同（含不同输入）；snapshot 变了 ⇒ 允许不同**。

**过渡态显式标注**：主权暂在身体 ⇒ **暂违原则 3，状态 = 「过渡态·正在归位」**，到期日 **2026-12-22**（1 周，只作看护触发，**不进 A 判据、不进验收、不构成"到期前完成"的承诺**）；到期未归位 ⇒ 重签或回退。
**状态翻面条件（未满足前，不写「已归位」）**：最后一跳（anaphase 切到 Mind 的 `AssembleContext`）完成 **且** 结构判据 + 真跑读数齐（同 trace 下 `budget_report` 出现在 anaphase 注入路径；Mind 内 LLM 计数 0 且活表自证；二段出口保留；卸后 `tail_stripped_nodes` 仍 24）。
**(c) 三条分面决策**：标「**待裁，等最后一跳完成**」；届时口径由 anaphase `fold_report` 换为 Mind `budget_report`，并注明。
**未做（等实现轮）**：proto 未动；`helix-mind-retrieval` 纯函数未写；A1–A12 判据未落。
