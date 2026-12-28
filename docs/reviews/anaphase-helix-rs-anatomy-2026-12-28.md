# Anaphase-Helix `rs` 现状一页纸 · 只读解剖（2026-12-28）

- **对象**：`/Users/jason/Developer/Jasonmilk/anaphase-helix`，branch **`rs`**，HEAD **`d25f713`**（2026-12-22），工作树干净。
- **读法**：只读清查；**不改 Anaphase、不提议新 crate/运行时/重构**，没有套 Linux/K8s 类比。
- **先纠正数字**：建议里写 `main.rs 1135 行 / run_cycle/mod.rs 870 行`；当前实测 **1674 / 1564 物理行**，
  行预算 NOCL 是 **1196 / 943**（`wc -l` + `python3 ci/check_line_budget.py --root .`）。本页以当前源码为准。
- **说明**：仓内没有找到“4 条 Unix 尺子”的原始定义；下文的 4 条尺子是本页采用的**可检版自拟**，不是冒充原话：
  ① **一件事做好** ② **显式接口、可组合、无环** ③ **失败显式，不假绿** ④ **单一事实源 / 可重放**。

## 1. 两个大文件实际装了几件事

### `src/main.rs` — 1674 行，主函数本身占 `12–947`（936 行）

| 行段 | 装的职责 |
|---|---|
| `12–68` | CLI `--config` / `--input` / cwd 解析；`--stdio`/`--mode stdio` 分流；读 config；`build_agent`；启动 demo 输入闸 |
| `69–805` | **HTTP daemon 整体**：`Router::new` 在 `103`，**20 个 `.route` 在 `103–546`** 全在 `main` 内联 closure 里（`/v1/lodestone`、snapshot、events、trace、sessions、rename、crystallize、pins、periods/*、refs、health、bind/*、chat SSE/JSON）；绑定/鉴权 middleware `769–797`；建 TCP listener/spawn `799–801` |
| `807–947` | daemon 生命周期：启动 gate 警告、`SessionNotes::wake_up`、无 demo 输入时等 Ctrl+C、cycle_cap 循环、Tuck gate、增量把 EventRing 写 `events.jsonl`、刷新 snapshot、`dehydrate`；`main` 结束于 `947` |
| `960–1208` | `build_agent`：**共享装配**（identity → memory adapter → reasoning adapter/route → tool/safety/ui/fear/reflex → judge → rails → pipeline/events → session events） |
| `1212–1410` | `run_stdio_mode`：CI-144 transport 的 snapshot provider、`send_message`/偏好 action handler、流桥、事件发送 |
| `1413–1605` | identity/system prompt：`build_identity_block`、gene lock、builtin tools、`SOURCE_DISCIPLINE` |
| `1642–1674` | `#[cfg(test)]` 单测（builtin tools、启动 demo 闸、source discipline） |

**客观说**：`main` 一个函数里同时有 CLI、HTTP 路由业务、鉴权、daemon 调度；`build_agent`、`run_stdio_mode`、identity 又是三个独立大块。不是“入口 + 少量胶水”。

### `src/run_cycle/mod.rs` — 1564 行，循环本体之外的活也在里面

| 行段 | 装的职责 |
|---|---|
| `1–35` | 模块自述 + import 块（该模块树全量静态引用 22 个其它顶层模块，另有自引用） |
| `37–133` | `TransitionCondition`、`Episode`、`EpisodeDigest`、`AgentSnapshot`、`CycleOutcome` 等状态/结果投影类型 |
| `139–254` | `AgentLoop` 字段：memory/reason/tool/safety/ui/fear/reflex、状态转移表、stream/ci144 通道、HITL、gate、pipeline/binding、mode、events、clock、episode、rails、memory/L2/context budgets、convergence、judge、trace、session events、route slot…… |
| `255–365` | memory-fold（带 FoldReport）、L2 claims fold、proof-chain UI event、memory summary、degradation reason |
| `405–516` | `AgentContext`（输入、calls、job、evidence、memory_nodes、episode、snapshot、路由等整个运行上下文） |
| `517–749` | `AgentLoop` 构造器与 `with_*` builder（model routing、tool command、run config、pipeline、binding、rails、mode、events、clock） |
| `751–887` | `capture` snapshot、`begin_episode`/`end_episode`、`check_wakeup`（`798`）、`emit_cycle`、`mirror_hitl_line` |
| `887–1214` | `run_cycle_gated`、`run_cycle` 驱动主循环（`902`）——含周期 identity、状态迁移、事件、HITL mirror |
| `1215–1219` | `run_cycle_continued`（ReAct 续跑） |
| `1220–1395` | `execute_current_state`：七臂 match——Perception `1222`、PreAssessment `1233`、MemoryRetrieval `1243`、Reasoning `1244`、ReflexCheck `1245`、Execution `1288`、Reflection `1393`（其中 3 臂已调子模块） |
| `1403–1448` | `answer_read_instruction`：`!lodes/!lode/!sediment/!reject/!revoke/!settle/!body` 的本地收敛动作 |
| `1449–1546` | `execute_structured`：pipeline 执行、HITL/safety gate、证据/事件/ci144 流发送 |
| `1548–1564` | 子模块声明（usage/reasoning/reflection/memory_retrieval/plan_extract/safety_gate + tests） |

**过期注释/waiver**：文件头 `12–15` 仍写“`execute_current_state` is one 863-line match… STAGE 2 待做”；
实测该函数 `1220–1395` = **176 行**，已有 3 臂外移。这个自述与当前代码不符；`run_cycle/mod.rs` 仍持有已过期
CI-6 waiver（见 §4）。

## 2. 真实依赖图（静态 `crate::` 引用，31 模块 / 46 条边 / 1 个环）

```text
  [main.rs 双入口] ──> build_agent ──> adapters / memory / reasoning / pipeline / events / trace / ...
        │
        ├──> ci144 ──(AgentSnapshot)──> run_cycle        ← 反向直插（跨 transport/engine）
        │        ▲                        │
        │        └────(AgentEvent)──── run_cycle
        │
        ├──> session_events / bind / lifecycle / governance / health / model_routing / config
        │
  run_cycle ──> 22 个其它顶层模块（不含自引用）：
        adapters, ci144, config, context_budget, contract, events, evidence, gate, gloves, health,
        hitl, irreversible, judge, ledger, model_preference, model_routing, pipeline, rails,
        reflex, session_events, states, trace
        │
        ├──> pipeline ──> adapters, contract, criteria, events, evidence, hitl, irreversible, ledger, security
        ├──> session_events ──> config, ledger, trace
        ├──> adapters ──> config, health, model_routing, security
        ├──> ledger ──> criteria ──> contract
        └──> evidence ──> contract
```

- **唯一环**：`ci144 ↔ run_cycle`。具体边：
  - `src/ci144/mod.rs:245`、`:410` 用 `run_cycle::AgentSnapshot`；
  - `src/run_cycle/mod.rs:156`、`:284`、`:1487`、`:1489`、`:1533` 用 `ci144::AgentEvent`。
  传输层拿引擎快照、引擎直接发传输事件——单向 import 图已经被破坏。
- **跨层直插**：`run_cycle` 直接引 23 个模块（含 `session_events::convergence`、`health`、`gloves`、
  `model_routing`、`ci144`）；`pipeline` 直插 `adapters/hitl/irreversible/security`；`adapters` 又直问
  `health`。这些不是“纯底层库”关系，是引擎知道所有层。
- **休眠/死模块**：静态无 inbound 的 6 个模块中，`agui` 由 `src/bin/agui.rs` 独立使用；
  `bind/governance/lifecycle` 由 `main.rs` 使用。**只有 `task_dag`、`capability` 在 `src/`+`tests/`
  都没有外部调用**（`rg` 只匹配自身/lib 导出）；`task_dag.rs` 文档还写“待建”，`capability.rs`
  只留 API/自测。另 `hitl.rs:535-543` 的 `WaitMode` 枚举没有调用点。
- 不把“no inbound”直接当死：本图只收 `crate::`, `main`/bin/tests 的 `anaphase::` 另行查过。

## 3. 关键符号：实际干什么、稳不稳

| 符号 | 位置 | 实际做什么 | 稳不稳 / 边界 |
|---|---|---|---|
| **`anaphase job_id`** | `contract/mod.rs:426-429`（`derive_job_id`）；字段 `:52` | 输入串 FNV-64 → `run-<016x>`；同输入同 id，做 trace/ledger/stage 连接键 | 确定但不唯一到一次经历（同输入可复用）；**不是**可承载状态的 Job；`period_id` 是另一个由 ADR-0041 修的身份。用它做 RuntimeJob id 会撞语义 |
| **`TtJob`** | `contract/mod.rs:51-56`；组装 `pipeline/mod.rs:172-174`；入 context `run_cycle/reasoning.rs:75,454`；使用 `run_cycle/mod.rs:1471` | pipeline 组装的**调用信封**：`job_id, created_at, calls`（LLM 的计划转成工具调用） | 无状态/无 owner/无 stop/无 wait；只是短命 plan 信封，不是长任务运行时 |
| **`EventRing`** | `events.rs:40-110`；共享点 `main.rs:1162`（从 events.jsonl 恢复）、`run_cycle/mod.rs:714` 注入、`main.rs:884` 增量落盘 | append-only 有界过程事件环：满则拒+`dropped`计数，`after(seq)` 拉取，from_jsonl 恢复；**事件=过程** | 语义清晰/可重放，但**不是控制总线**（无订阅/推送）；硬 cap 会丢事件但计数；启动从 jsonl 恢复。不是运行时调度器 |
| **`WakeupAlarm`** | `adapters/mod.rs:120-126`；Mind 实现 `adapters/mind.rs:226-261`；检查点 `run_cycle/mod.rs:995` → `check_wakeup` `:798-833` | Mind agenda 的 due 闹钟：`job_id/action/due_at/mode/claim_id`；`run_cycle` 内 claim → 白名单 action → consolidate → ack | **不是独立定时器**：只有 `run_cycle` 被输入/HTTP/stdio 触发时才看表；无交互不醒。失败只 warn/ack done（重试策略未来），属 enhancement |
| **`hitl.rs`** | `hitl.rs:1-30, 262-310, 482-525`；默认 `run_cycle/mod.rs:625` | 高/低风险分类（命令+参数两轴）、`ApprovalOutcome` 四值闭集、approver 回调、计数器、WaitMode 类型 | **生产只装 `HITLApprover::default()`**（`hitl.rs:270-276` 返 `Unavailable`）；非测试代码没有 `HITLApprover::new`；`WaitMode` 未用。当前真实路径是高风险 fail-closed 拒绝，**人类确认通道没接通**；安全但不叫“HITL 已工作” |
| **`safety_gate.rs`** | `run_cycle/safety_gate.rs:1-120`；调用点 `run_cycle/mod.rs:1351-1358`（`ReportSuccess`）与 `:1456-1464`（`Block`） | HITL → safety audit 的执行闸；把 `ApprovalOutcome` 四值折成 `TransitionCondition` | **K-033 未统一**：legacy 审计 Err 报 `Success`（不跑工具）、structured 报 `Failure`（`safety_gate.rs:103-118`）。K-033 的旧注释说由 `pipeline.is_some()` 选路，但当前实际是 `calls.is_empty()`/binding 选路（`run_cycle/mod.rs:1301`），**注释与代码已漂移**。当前 calls 非空走 structured；legacy 仍存在（calls 空、`suggested_actions` 可由 `memory_retrieval.rs:66` 来），但生产 `with_tool_command` 没调用点，故不把它夸成线上必然触发 |

## 4. 按 4 条 Unix 尺子，最刺眼的前 3 个真实问题

1. **8 个过期豁免仍 PASS（假绿；违反“失败显式/单一尺子”）**
   - `ci/baseline.toml:16-70` 的 8 条 CI-6 waiver（bind/rails/mind/http_reasoning/contract/up/main/run_cycle）
     due 为 2026-10-18 … 2026-12-11；2026-12-28 实测 **active=0、expired=8**。`baseline.toml:1-6`
     自己写“on due the waiver STOPS WORKING and the check goes red again”。
   - 实际 `ci/check_line_budget.py:1017` 把 `budget` 传成 **`None`**；`617-623` 注释确认仓库已取消
     行数政策阈值 ⇒ 不再产生超线判定。`load_waivers` 在 `:524` 返回 `waived, expired`；`expired_note`
     在 `:634-639` 生成，却只在 **失败路径** `:964` 打印——PASS 路径提前 `:935` 返回 0。
   - 实测：`python3 ci/check_line_budget.py --root .` → `PASS ratchet held (no policy threshold)`，退出 0；
     `--json` 为 `{"exit": 0}`；stdout 无 expired 警告。**8 个过期 CI-6 豁免对判定完全失效，却显示 PASS。**
2. **K-033：同一次 safety audit 失败，两条路径一个报成功、一个报失败（违反“失败显式”）**
   - `safety_gate.rs:103-118`：`ReportSuccess` 返回 `Refused(TransitionCondition::Success)`（明确写着
     “ALLOWING and reporting success without running it”）；`Block` 返回 Failure。
   - 调用点 `run_cycle/mod.rs:1357` 用 ReportSuccess（legacy），`:1463` 用 Block（structured）。
   - 附带漂移：`safety_gate.rs:10-18` 仍把选路写成 `pipeline.is_some() && !calls.is_empty()`；
     当前 `run_cycle/mod.rs:1301` 实际按 `calls.is_empty()` + binding 选路。**策略未统一 + 注释过期**。
3. **“人类确认”未接线：`HITLApprover` 生产默认永远 `Unavailable`（违反“单一事实/不假称有”的尺子）**
   - `run_cycle/mod.rs:625` 生产构造固定 `HITLApprover::default()`；`hitl.rs:270-276` 的默认回调
     直接返回 `ApprovalOutcome::Unavailable`。非测试源码无 `HITLApprover::new`/`with_hitl`。
   - 后果：高风险动作当前是**一律 fail-closed 拒绝**（没有意外允许，安全），但“人能批一次”的
     通道仍未工作；`WaitMode`（`hitl.rs:535-543`）没有调用点。不能说 HITL 已上线。
   - 结构上并列刺眼、但按安全优先没进前 3：`main.rs` 1674 → 一个 `main` 936 行 + 20 路由 +
     双入口装配；`run_cycle/mod.rs` 1564 仍混合 9 类职责，且 `ci144 ↔ run_cycle` 是真实依赖环。

## 5. 没做的/不许当已证

- 本页只读：未改 `anaphase-helix` 任何文件；未跑 `cargo test --all-targets`（不是测试验收页）。
- 没有裁决/修复这些缺陷；未决定新 crate/拆分/重构。
- 未核远程 GitHub 与本地 `rs` 是否同一 commit；本次以本地 `d25f713` 为准。
- P2 的 Gate 2 仍停在门口；P3 未开始。
