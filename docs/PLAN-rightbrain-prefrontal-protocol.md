# 右脑 / 前额叶最小协议 · v2（审查回填稿）

状态：**CONDITIONAL GO — 6 硬钉已回填；等待 Accountable 签署，不是实施授权**
日期：2026-12-21
`runtime_fact = PENDING` 常亮；原型绿 ≠ 验收通过。

依据：`docs/VISION-DETAILS.md` §1–§2、`docs/VISION-COLLOID.md` §8/§16、`docs/DNA.md` 自治级别；
2026-12-21 审查结论（H1–H6、S1–S4）、外部工程实践形状核对（去名、未验证）、
外部真实 agent 原型读数（D1 `issued_by` 未校验；D2 `at_safe_point` 硬编码；时间窗未重叠）。

```text
前额叶 = 确定性门控 / 0 token / 无判断力
右脑   = supervisor：门控升级后才被唤醒；可本地 LLM，非常驻
左脑   = worker：深度工作，只在安全点收手
```

术语：“右脑”不是 Callosum 的右脑器官。实现名用 `gate / supervisor / worker`。
**首版原型不实现 LLM Gate**；“未来前额叶 LLM 接口”不进首版 schema，需另行审查。
**首版删除 `Defer`**；任何非 `Ignore` 输出必须有触发源与规则 id。

## 1. 边界（不可违反）

- 不把新状态写入 WAL / storage / core，不产生第二事实源。
- 不新增常驻 LLM 服务、网关或第二大脑进程；右脑只在 Escalate 后按需调用。
- 两灯可分别关、可全关；全关行为 = 当前实现。
- Gate 只做确定性路由/上报，不读 conversation 文本做语义判断，不派发 worker 命令。
- LLM 只产生意图/参数/文字；所有 worker 控制命令只能由右脑发出，由 Control Plane 校验执行。
- 首版仅 `autonomy_level = Survival` 且显式开关开启才启用。
- 共享记忆只走现有 memory API；新状态是 runtime 视图，不是事实源。

## 2. 角色

| 角色 | 职责 | 禁止 |
|---|---|---|
| **Gate** | 0-token 机械门控、命中/未命中可审计 | 调 LLM、读 conversation 语义、直接给 worker 发命令 |
| **Supervisor** | 读 snapshot、回答简单问题、发受控命令、提议策略变更 | 直改 core/WAL、任意 shell、直接 kill PID |
| **Worker** | 深度推理、工具、产出、安全点交接 | 绕过预算、跳步改别的 worker |
| **Control Plane** | 校验 `issued_by`/状态/预算/安全点，执行迁移，结算账本 | 自调用模型、替右脑决定语义 |

## 3. Gate（确定性门控）

`GateInput` 至少：事件类型与引用 id、priority、budget、workers 的精简状态、
`policy_rev`、`state_revision`、**显式时间 `now`**。不得读取系统墙钟或全局随机数。

```text
GateDecision = Ignore
             | Mechanical(action)   — 仅白名单、无副作用的记账类动作；不得派发 worker
             | Escalate(reason, trigger_source, rule_id)
```

硬判据：

- 任何非 `Ignore` 输出缺 `trigger_source` 或 `rule_id` ⇒ 红；
- `user input` 必须走 Escalate 并留 `reason/rule_id` 审计，不能绕过；
- `Defer` 首版不存在；不得轮询/默认全量刷新；
- Gate 读取 conversation 内容做语义判断 ⇒ 红；
- Gate 直接给 worker 发命令 ⇒ 红；
- Gate 调 LLM ⇒ 红；`decided_by` 首版只有 `rule:<id>`。

右脑可以**提议**改 Gate 的运维参数（阈值、优先级等），但：

1. 只能改预先声明的可调参数；不能注入代码/新权限；
2. Control Plane 校验范围；
3. 记 `requested_by=supervisor`、原因、旧值、新值、生效时间；
4. 越界或高风险变更只作 proposal，等 Accountable；不自动生效。

## 4. SupervisorSnapshot（读面）

```text
workers[]: id, task_ref, state, step, phase, safe_point_seq, observed_at,
           current_tool, tokens_used, token_budget, checkpoint_ref
budget:    token / context envelope / model_window（未知写 null）
inbox:     待处理用户输入（真实 user input 优先）
gate:      最近 N 条 GateDecision（hit/miss、reason、rule_id、trigger_source）
```

- 默认只读状态与摘要；完整 think/trace 走现有读取面按需取，不默认塞入；
- 读日志也计预算并记入审计；
- Snapshot 可重建、不是事实源；
- `safe_point_seq` / `phase` 必须是 worker 的现场观测值，不能由调用者硬编码。

## 5. 命令 envelope 与权限

```text
id / attempt_id / issued_by / reason / target / ttl / expected_state
idempotency_key / 参数
```

- **`issued_by` 白名单**：worker 控制命令只允许 `supervisor`（人工管理另走白名单）；
  `gate` 发来的任何 worker 命令 ⇒ 具名拒绝 `UNAUTHORIZED_ISSUER`；
- 重试复用语义 `idempotency_key`、更换 `attempt_id`；重复/过期不能重放；
- `expected_state` 不符 ⇒ `STATE_MISMATCH`；
- **Control Plane 必须从 worker 现场读 `phase / safe_point_seq` 并以 Observed 版本写入审计**；
  `at_safe_point` 不是调用方能传的布尔值；读数缺失/过期 ⇒ `SAFE_POINT_UNKNOWN`（pending，不执行）；
- worker 自检作为信号可以，但不能作为“已到安全点”的唯一依据。

| 命令 | 含义 | 约束 |
|---|---|---|
| `AnswerUser` | 右脑直接回答简单问题 | 正常输出审计，不能伪造工具结果 |
| `Checkpoint` | 临时交接点 | 保存引用/未完成事项/已完成回执，不复制整段 prompt |
| `WrapUp` | 收束后交还 | 在下一个 Step 安全点执行 |
| `Pause` / `Resume` | 暂停/恢复 | 需状态匹配 |
| `Cancel` | 取消 worker | 只到安全点；不得中断在飞不可逆工具 |
| `Reprioritize` | 调整任务优先级 | 有上下限 |
| `SpawnWorker` | 再开 worker | 并发/预算/权限约束，走独立复核 |
| `ProposeGatePolicyChange` | 提议改 Gate 参数 | 范围校验；越界只作 proposal |

**不存在“模型直接 kill PID”。** 右脑只发 `Cancel`/`WrapUp`；进程终止是另行白名单管理动作，
需要审计，必要时先 checkpoint。

## 6. 安全点、checkpoint、工具可恢复性（H6）

- 每个工具必须在注册时主动声明可恢复语义：
  `pure_read` / `idempotent_write`（必须给幂等键作用域与入参指纹）/ `irreversible`；
  未声明 ⇒ 不能进入 Cancel/恢复路径 ⇒ 红。
- 调用生命周期：`prepared → dispatched → success | failure | unknown`。
  **unknown 是显式状态**，不能折叠为失败；恢复先按操作标识对账，不能盲重放。
- 完成记录持久封存；checkpoint 是**临时交接点**：当前 step、下一步、在飞子任务、超时。
  `spawn → write → yield` 顺序不可反；“执行可中断，意图不能丢”。
- 恢复第一步是验收产物是否存在；引用不可展开必须具名 `UNRESOLVED_REFERENCE`，不能静默恢复。
- checkpoint 恢复后重复执行已成功副作用 ⇒ 红；
- 安全点抢占必须与实际 worker 现场读数相符；调用方自称安全点 ⇒ 红。

## 7. 确定性重放（H2）

- 所有判定输入显式：`now`、`policy_rev`、`state_revision`；不得用墙钟、隐式全局、随机数。
- Gate 决策序列与 Control Plane 命令结算序列（含 `seq`、`rule_id`、`reason`、
  `issued_by`、rejected 具名、`idempotency_key`、observed safe point）必须可重放。
- 同输入 + 同初始状态 + 同 policy ⇒ 两次逐字相等；两次不等 ⇒ 红（先查隐藏时钟/全局）。
- 重放探针必须包含“变异没生效⇒假绿”自曝：每个变异都要证明其确实改变了读数。

## 8. 验收表（H1：命令 + 阈值 + 不通过处置）

原型的测量命令契约（当前**尚未实现**；未实现即 `UNMEASURABLE`，原型不能签收）：

```text
python3 prototypes/rightbrain_gate/probe.py --case <case>
```

| case | 通过阈值 | 不通过处置 |
|---|---|---|
| `baseline` | 退出码 0；预期命令/拒绝/恢复行全等 | 停，修协议或实现，不得合并 |
| `all_off` | 退出码 0；无额外 LLM、无新增审计落盘，WAL 与现有测试不变 | 停；回退失效 |
| `gate_authority` | gate LLM 调用 = 0；Gate 直派 worker = 0；无触发源/规则 id 的非 Ignore = 0 | 停；判据红 |
| `issuer` | `issued_by=gate` ⇒ `UNAUTHORIZED_ISSUER`，applied = 0 | 停；D1 未补 |
| `safe_point` | `at_safe_point` 全来自现场 `phase/safe_point_seq`；无现场读数标 true = 0 | 停；D2 未补 |
| `window_overlap` | 打断与执行窗口不重叠时，报“打断成功” = 0 | 停；时间窗未对齐 |
| `replay` | 同输入/同状态两次决策与结算序列逐字相等 | 停；确定性红 |
| `recovery` | 重复副作用 = 0；未知态先对账；已成功不重跑 | 停；恢复判据红 |
| `checkpoint_ref` | 引用不可展开 ⇒ 具名，不静默恢复 | 停 |
| `tool_decl` | 未声明可恢复语义 ⇒ 不能 Cancel/重试；违规 = 0 | 停 |
| `independent_check` | 高风险命令均有第二套独立路径通过；自证 = 0 | 停 |
| `dual_report` | 强度与总量两报告均存在且数值可读；缺一即不通过 | 停；不得声称节能 |
| `mutants` | 预先声明的每个变异都令对应断言转红；变异未生效 = 假绿 | 停；自曝并修探针 |

- 阈值统一以退出码 0 + 具名断言全绿为准；具体数值（预算、并发）用测试常量，不是
  生产默认。
- 不通过处置：不得进入验收；修实现或修判据后再跑。未写清命令的项自动视为未验收。
- 原型绿不进验收，`runtime_fact` 仍 PENDING。

### UNMEASURABLE（需 Accountable 定；建议期限 2026-12-28 前确认）

| 项 | 缺口 | 责任人 | 目标日期 |
|---|---|---|---|
| 右脑可答“简单问题”的边界 | 无产品阈值，原型只用夹具 | Accountable | 待确认 |
| 右脑可读哪些日志/私有内容 | 策略未定；原型不读真实私有内容 | Accountable | 待确认 |
| `SpawnWorker` 并发/预算门槛 | 原型用夹具值，非生产默认 | Accountable | 待确认 |
| 哪些 Gate 参数右脑可自行调 | 需权限边界 | Accountable | 待确认 |
| 右脑本地/远端 LLM | 原型仅脚本化/本地 fixture | Accountable | 待确认 |
| 生存模式外是否启用 | 首版严格 Survival | Accountable | 待确认 |

以上期限与答案为提议，不自行定；逾期仍无答案则保持“未验收”，不得从“原型通过”推成产品通过。

## 9. 独立复核与双报告（H4 / H5）

- 高风险裁决：`SpawnWorker` 并发/预算门槛、`ProposeGatePolicyChange`、进程终止管理动作。
- 独立复核必须走**不同实现路径/不同证据视图**（读原始命令账本，而不是复用 Control Plane
  的校验函数；同提示多模型不算独立）。
- 复核应覆盖“被放行的样本”，不是只查失败样本。
- 复核周期绑定 checkpoint / 决策数；超期未复核 ⇒ 自动降级 `UNVERIFIED`，不得声称通过。
- 节能双报告：**强度**（每次 escalate 的 token 增量、supervisor_calls、gate_llm_calls=0）
  + **总量**（本会话 tokens、审计行数、LLM 调用数）。
  强度未降不得称节能；总量超预算必须阻断或调度。高杠杆点：升级频率、snapshot 构造、审计写入。

## 10. 原型（行而后知的最小骨架）

不是产品、不给用户用、不接生产数据。先脚本化双胞胎，再考虑本地 LLM。

```text
python3 prototypes/rightbrain_gate/probe.py     # 外部沙盒/临时 harness
  + 脚本化 Gate（首版不用 LLM）
  + 可 checkpoint/停止的 worker（假 LLM 或脚本）
  + 脚本化 supervisor
  + 内存 Control Plane + 可读账本
```

场景：

1. worker 多 Step 运行、耗 token；
2. 高优先级用户输入在**执行窗口内**到达；
3. Gate 不命中机械规则 → Escalate（带 reason/rule id/trigger source）；
4. supervisor 读 snapshot（状态/预算/checkpoint ref）；
5. supervisor 发 `Checkpoint` + `WrapUp`（带 issued_by/idempotency key）；
6. Control Plane 从 worker 现场观察安全点，在下一个安全点执行；
7. worker 保存交还，不能假装已停；
8. 旧任务从 checkpoint 恢复，`completed_steps`、`next_step` 对账，重复副作用 = 0；
9. Gate 判词、命令接受/拒绝、token 账本、独立复核、双报告全可见。

- 外部真实 agent 读数（D1/D2、时间窗未重叠）只是参考，不进验收；本仓原型必须自己复现这些红。
- 原型不包含：UI、新持久库、真实 OS kill、多节点、生产 Survival 模式。
- 原型完成也不等于验收：必须留下可重跑命令和 `runtime_fact`。

## 11. 仍需 Accountable 确认（签署前）

- [ ] 接受本 v2，把 H1–H6 当作原型/实施的硬门；
- [ ] UNMEASURABLE 六项的责任人/期限与取值；
- [ ] 允许原型在仓外沙盒跑（不改生产事实层）；
- [ ] 原型通过后是否授权正式实施；
- [ ] S1 命名权威源：`gate / supervisor / worker` 的契约归谁维护（提议：Anaphase 生态协议评审，
      Mind 只读/发起；待 Accountable 定）。

> 未获签署前不改实现。审查意见里的“行而后知”按此执行：原型先跑脚本化双胞胎，
> 但只有 Accountable 的签署才把“待审”变为“实施授权”。
