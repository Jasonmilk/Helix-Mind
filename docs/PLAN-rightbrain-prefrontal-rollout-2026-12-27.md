# 落地计划 · 左右脑 + 前额叶 · 半自动 → 自动续跑（2026-12-27 · 返修 v3）

- **状态**：`PROPOSED`（待 Accountable 审）；**不是实施授权**。
- **返修**：吸收独立审查的 3 条硬语义 + 4 条中度收紧；旧版“下一轮”歧义已拆成
  `auto_watch / Escalate 轮 / auto_continue`，并拆开 `collab_kill` 与 `job_stop_all`。
  v3 再补 2 条二阶边界：`disarmed` 不吞急事/用户输入（写 `escalate_held`，不伪装成 `Ignore`）；
  R3 明确属 Gate B。
- **前置**：`docs/PLAN-operating-substrate-2026-12-27.md` 完成并通过其 Gate 4。
- **已批准的原型范围**：O3-A 沙盒 twin 通过二轮复核、两条残留补修；**不是生产运行时。**
- **核心原则**：**先半自动，默认单步；自动续跑另开第三只闸、默认关、按任务开、有硬上限。**
- **不改变**：v2 的“两灯可分别关、可全关、全关=当前基线”；高风险仍走 HITL；Gate 0-token、无 LLM。

## 0. 三件事分开，不再都叫“下一轮”

1. **watch（观察排程）**：Gate 在 `watch_due_at` 到点或显式事件到来时被调度器叫起来量一次。
   当 `gate.mode != off` 时，**自动继续排下一个 watch**（`auto_watch`）——这不是“续跑左脑”，
   不唤醒左脑、不发起新动作。**Gate 说 `Ignore`（无异常）时不需要任何人点“继续”。**
2. **Escalate 轮（协同轮）**：Gate 命中规则 → 右脑被叫醒 → 有界 snapshot → 给判断/建议 →
   Control Plane 在安全点处理 → 账本记录。**只有这一种“一轮”会消耗 `auto_continue`。**
3. **左脑的工作拍 / 正常执行**：worker 自己接着做；不会因为 Gate 一次 `watch` 而停下等人类点“继续”。
   `auto_continue` 不管左脑的普通工作步，也不管 `watch_due` 的定时排程。

**结论：`auto_continue` = 一次 Escalate 轮结束后，是否无需人类点击就自动重新武装 Gate 的下一次升级。
它不控制 watch 排程，也不控制左脑执行。** 默认关。

## 1. 开关模型

| 控制 | 谁管什么 | 默认 |
|---|---|---|
| `gate.mode = off \| shadow \| active` | 前额叶：`off` 完全关；`shadow` 只量只记“本会升级”，**绝不升级**；`active` 可按规则升级 | **off** |
| `supervisor.enabled` | 右脑：被叫醒后读有界 snapshot，给 `continue / hint / request stop` | **false** |
| `auto_continue.enabled` | 自动续跑：Escalate 轮后是否自动重新武装下一次 `active` 升级 | **false**；只有 gate active 且 supervisor 开时可选 |

- **`auto_watch` 不是第三只用户开关**：只要 `gate.mode != off`，调度器就一直排 watch；
  `shadow` 与 `active` 都自动继续。`Gate=Ignore` 不消耗、不要求人。
- **`gate.armed` 是 active 模式内的内部状态，不是用户开关**：active 刚开启时 armed=true；
  一次 Escalate 轮后，若 `auto_continue=false` 则 armed=false（只暂停“自动再来一轮升级”），
  人工按“继续（重新武装）”才 armed=true；`auto_continue=true` 时轮后自动保持 armed。
- `all off`（+ supervisor off） = 当前基线。开关切换本身进审计。
- 先做**每任务**开关 + 全局 **`collab_kill`**；不要一键全系统默认开。
- `auto_continue` 不改变 HITL 阈值，也不能代替人类批准不可逆动作。
- **半自动默认单步的精确含义**：`active` 的一次 Escalate 轮完成后，若 `auto_continue=false`，
  `gate.armed=false`（`gate.mode` 仍 active，auto-watch 继续，但不再自动升级），
  **等人类按“继续（重新武装）”** 才 armed=true。正常 watch 的 `Ignore` 和无异常的等待不需要这个点击。

### 1.1 disarmed 不得吞急事 / 用户输入（二阶边界）

- `gate.armed=false` **只**暂扣“同类/常规的自动 Escalate 循环”（防无限打扰/连环唤醒）。
- **永不吞没**：真实用户输入 / `HumanSteer`（v2 §3：user input 必须走 Escalate）；
  以及新的、不同指纹的 `HARD_SIGNAL`（指纹至少含 `rule_id + trigger_source + job_id +
  evidence/signal fingerprint`）——这些仍必须升级/送达。
- 凡被 disarmed 暂扣的命中，必须显式写时间线事件 **`escalate_held`**（附 `rule_id/trigger_source/fingerprint/job_id`），
  **不能伪装成 `Ignore`**，也不得静默丢弃。`Ignore` 只用于规则本身未命中。

## 2. 半自动是什么（修订后的精确含义）

**协同轮 = Gate 的一次 Escalate → 右脑裁决 → 记录/安全点处理。**

1. 左脑是 Task 负责人；Task/Job/事件线已有（铺路计划）。左脑照常工作；Gate watch 自动排程。
2. Gate 在显式 `now >= watch_due_at` 或确定性规则命中时计算读数/`GateDecision`。
   - `gate.mode=shadow`：只记“本会升级”，**不叫右脑、不投递**；
   - `active`：可以 `Escalate`。`Ignore`（无异常）直接进入下一次 watch，**不叫人，不需继续**。
3. `Escalate` 时若 `supervisor.enabled`：右脑收到有界 snapshot，给 `继续等 / hint建议 / 请求收手`。
   - **R2 只读**：建议只给右脑（你）看，不由系统写入左脑；你可用正常对话转达。
   - R3 起（Gate B 之后）才允许在安全点受控交付 `PostHint` 等。
4. 记录本轮结果；**本轮结束**。若 `auto_continue=false`：`gate.armed=false`，**自动观察仍在**；
   人类输入/新指纹 HARD_SIGNAL 仍走 §1.1 的急事旁路。要在你点“继续（重新武装）”后才再次 armed。
5. 若 `auto_continue=true`（仅 R4 按任务开）：轮后保持 armed，允许下一次 due 仍升级；仍有硬上限/停条件。
6. 左脑在长 Job 中从未有安全点时：右脑只读现场/有界日志；真实 StopJob 必须走 v2/真实实现与 HITL
   （Gate B 后才启用）。

**半自动的“半” = 观察可自动（watch）、裁决后可自动记录；是否自动再武装升级由第三只闸决定。**
不是“有个模型在后台替你一直看/一直续跑”。

## 3. 阶段与晋级（每阶段都有停线）

### R0 · Off（离线基线）

- `gate.mode=off`、`supervisor=false`、`auto_continue=false`；行为 = 当前。
- 验收：开关存在、日志可见、全关结果与基线逐字相同；`collab_kill` 与 `job_stop_all` 分开存在。
- 进入 R1：R0 回归通过，Task/事件线可读。

### R1 · Shadow（只看不叫）

- `gate.mode=shadow`；Meter/读数和“本会升级”的 `GateDecision` 写入时间线；**不叫右脑、不投递提示**。
- 自动 watch 持续到 Task 结束；`Ignore` 不需人点。
- 验收：真实任务至少数个自然观察点；无 LLM/无语义读取；你能用事件说明“它为何本会叫人”；
  误报/漏报先由人看。
- 进入 R2：至少一份 shadow 观察由 Accountable 接受；shadow 不改变左脑行为。

### R2 · 单步、人当右脑、只读建议

- `gate.mode=active`；`supervisor.enabled=true`，右脑=**你**（或明确指定的人）。
- 自动 watch 继续；`Ignore` 不需人。Escalate 只给你看一个有界 snapshot；
  **只读建议**：系统不自动向东写入 `PostHint`/`StopJob`；你可通过正常对话把意见转达左脑。
  真实 StopJob/受控命令不在 R2（Gate A 未含）；如要停，沿用当前正常基线手段。
- **每一 Escalate 轮后**：`gate.armed=false`（mode 仍 active、watch 仍自动）；你要手动“继续（重新武装）”
  才允许下一次常规升级。disarmed 不吞 HumanSteer/用户输入与不同指纹 HARD_SIGNAL（见 §1.1）。
  无异常等待/左脑正常步**不**需要点击。
- 验收：每轮有 `reason/rule_id/trigger_source`；你能看懂；无信息量打扰为 0（默认静默）；
  Task 的 owner/context/checkpoint 可续。真实 StopJob 不在此轮验收。
- 进入 R3：单步跑过足够多的真实轮（数量/时长由 Accountable 在 R2 开始时定），且你能说：
  “触发能解释，建议不烦，停下后我还能接回”。

### R3 · 单步、模型右脑（**Gate B 后**；Gate A 不得启用）

**闸门归属：只在 Gate B 通过之后存在；Gate A 只到 R2 只读建议。未过 Gate B 前不得启用 R3，也不得由模型右脑写左脑。**

- 右脑可由模型/其他实测助手承担**受控建议**；仍每轮停下（`auto_continue=false`）、仍由你点继续。
- 允许在安全点受控 `PostHint`（有证据引用、可被 dismiss、可过期）；真实 StopJob/HITL 按 Gate B 合同。
- **注入边界**：snapshot 中的日志、命令输出、外部文本都是**不可信数据**；模型不能把它当指令、不能扩大权限、
  不能伪造主体身份/审批；只输出建议/意图，由 Control Plane 校验。
- **回退**：模型超时、调用报错、预算耗尽、误报/建议不可解释 → 回 R2（人工右脑），
  `auto_continue` 默认关；不静默重试成风暴。
- 验收：`supervisor_llm_calls` 是真实现计数（不是结构性 0）；建议可 dismiss；无用建议减少；
  `gate_llm_calls==0`；`stage2_calls==0`（`MemoryTriage` 仍独立提案，不在本计划实现面）。
- 进入 R4：误报/漏报、接受/驳回、每轮成本、人耗时有基线；阈值写入记录。

### R4 · 有上限的自动续跑（按任务 opt-in）

- 只有你为某个低风险 Task 明确开 `auto_continue.enabled`；全局默认仍关。
- **重启 fail-closed**：进程/系统重启后 `auto_continue` 一律回落 `false`，必须人工显式重开；
  `gate.mode` 也不得自动升回 active（重启后最多从 shadow 开始）。
- 硬上限：最大 Escalate 轮数 / 时间 / token/预算 / 冷却；**达到上限自动 armed=false（回单步）**。
- 停条件用 **0-Token 确定性计数**，不许模型自评：连续无进展轮数（`no_progress_rounds`）、
  同提示指纹重复次数（`hint_fingerprint_repeat_count`）、预算、连败、`irreversible`/未声明工具、
  要 HITL、需扩任务范围、`collab_kill`。
- 不许：每轮自动给 LLM 读全量、自动重启不可逆作业、自动重放、自动开子任务。
- 验收：能跑出有限连续 Escalate 轮、你可在任何一轮停；超过阈值无自动续；审计可回放。
- 进入 R5：有稳定基线 + 你明确签“可以扩大范围”。

### R5 · 日常可选模式

- 仍按任务 opt-in，不是全系统永久默认开。
- 只在已证明的低风险类型里自动续；失败可一键回 R1/R2；不因“用过”而隐式开。

## 4. 每轮给右脑看什么 / 不给什么 / 读日志出口

给：Task goal/非目标/约束、当前 Job 状态与最后进展、watch_due/为何醒、checkpoint_ref、
未读提示、预算/时间、上次决定及结果。

不给：完整聊天历史、全量日志、思维链、凭感觉的进度猜测。

**按需日志出口（保留 v4 对齐）**：右脑可在预算内通过**有界只读切片接口**读一小段日志/输出，
必须计入 `read_budget/read_tokens` 并写审计（principal、job_id、切片、reason、now）；
不得成为“全量读取”；不供给思维能力以外的隐写通道。

右脑回：`继续等` / `PostHint`（建议，R3 起允许受控投递）/ `请求 wrap-up` / `请求 StopJob` / `问人（HITL）`。
**右脑不是考官，不越权代决；问题/建议有来源、有证据、可被左脑 dismiss；只引用必要读数与依据，不复述已知状态，不制造噪音。**

## 5. 指标 / 双报告（必须先测再谈自动）

- 触发：`wake_count`、`false_positive`、`missed`（人抽查，**必须同时记 `audited_sample_count` 作分母**）、
  `stall_detect_latency`、`rule_id` 分布；另记 `escalate_held_count`（被 disarmed 暂扣、事后审计的命中数）。
- 价值：`hints_sent / accepted / dismissed / ignored / expired_unseen`；
  **`human_decision_latency`（从 wake 到人的决定）、人工等待/打断次数、每分钟干预**；
  `rollback_latency`（触发 kill/自动回退到停止升级的延迟）与残留动作数。
- 成本：`supervisor_llm_calls`（真计数）、`gate_llm_calls == 0`、`stage2_calls == 0`、tokens、每轮成本。
  `stage2_calls` 仅防越界；`MemoryTriage` 仍在独立提案，不属本计划实现面。
- 安全：`overlap` 误报成功=0、重复副作用=0、无审批自动执行=0、被中断须按 unknown 对账。
- 自动续跑：连续轮数、因何停、每次停后是否还在安全点、是否回到原 owner。
- **晋级阈值不拍脑袋**：R1/R2 先量基线，再由 Accountable 在开下一阶段前把阈值/期限写入；
  没定阈值/期限，不能开 R4。

## 6. 回退 / 两种 kill（拆开，不能混）

### 6.1 `collab_kill` — 关协同（不杀作业）

- 你手动立即：`gate.mode=off`、`supervisor=false`、`auto_continue=false`；可能的话回退到 R1/R2。
- **不杀在飞真实 Job**，不把它标 `unknown`；交回当前基线行为；左脑继续。
- 当前 Job 的正常状态机不变；没有未确认的停机结果。
- 任何时刻可用，优先于自动续跑。

### 6.2 `job_stop_all` — 急停作业（不是关协同）

- 显式走受控 `StopJob` 流程，遵守 `tool_decl` 与 HITL（`undeclared` 拒；`irreversible` 走人工管理）。
- 只有在停机结果不能确认时才记 `unknown` 并进入对账；不是“一键把全部设 unknown”。
- 与 `collab_kill` 可分先后：先关协同防止再武装，再走停机流程。

### 6.3 其他回退

- 自动回退：误报超阈值、建议不可解释、预算爆、连续驳回、HITL 失败 → 只做 `collab_kill`（不杀作业）；
  记录触发原因；不得静默恢复“全自动”。
- `auto_continue` 只在当前 Task；Task 完成/取消即关；不继承给新任务；**重启后 fail-closed 为 false**。
- v2 失败模式：**`Unavailable`**（无应答人）→ fail-closed；无法确认时停下而不是放大。

## 7. 谁负责什么（落地后的日常）

- **左脑 / worker**：Task 的 owner；自己决定实现，保持上下文；对证据负责；在安全点接收提示/补话。
- **右脑 / supervisor（pilot 首轮 = 你）**：意图、价值、验收、阈值；被叫醒后给判断；不抢方向盘；
  高风险由你（Accountable）签。模型右脑只提议，不能代替你签。
- **前额叶 / Gate**：确定性触发；0-Token；不读正文；不调 LLM；只记录/升级。
- **phyt-DNA**：把重复的右脑判断/检查变成静态 checklists/gates，供左脑与 Gate 用；**不是**实时 Gate 本身。
- **webchat/研究助手**：右脑的第二意见，出证据/比较；不是 Accountable，也不自动成为决定。

## 8. 两道前置门（拆开，避免把 R0/R1 自己锁死）

### 前置门 A — 可进 R0 / R1 Shadow / R2 只读建议

1. `PLAN-operating-substrate` 的 Gate 4 过；**其验收包含显式 `now`、机械读数、`watch_due` 自动排程可用、
   不产生第二事实源**。
2. `gate.mode` 三态、开关审计、`all_off` 基线回归已做。
3. 本阶段**不执行真实 StopJob**；R2 只读建议由人转达；`auto_continue` 关。
4. Accountable 明确 R0→R1→R2 各门槛、谁当第一轮右脑。

### 前置门 B — 可进 R3 与 R4（真实交付、真实停机、自动续跑；R3 不属 Gate A）

1. O3 权威源裁决 + O3-B 的 N→D→A 正式批准。
2. 真实主体认证；真实 StopJob / HITL 接线；真实并发原子性（不是 O3-A twin）。
3. v2 §5 的 `PostHint / HumanSteer / StopJob` 修订签过；开关/审计/回退写进合同。
4. Accountable 明确 R3 晋级、R4 最终硬上限与期限。

**这两道门不是同一把锁。** Gate A 只解锁“只读/Shadow”，不能提前做 Gate B 的真实动作。

## 9. 现在不要做

- 不默认开 Gate/右脑/自动；不做常驻 LLM；不做多任务自动调度。
- 不做 Gantt 作为前提（铺路计划事件线先）；不把 priority 做成自动抢资源。
- 不在未完成真实认证/真实 StopJob/HITL/并发的事务前宣称自动续跑安全。
- 不把 `collab_kill` 当 `job_stop_all`；不把 watch 自动排程误读成“自动续跑”。

**最短路线**：铺路（Task/Job/事件/尺子）→ Gate A → R0 off → R1 shadow →
R2 单步你当右脑（只读建议）→ Gate B → R3 模型右脑（单步、受控交付）→
量阈值 → R4 按任务有限自动 → R5 日常可选。**R4 是奖赏，不是起点。**
