# 执行计划 · Job Runtime `/ PostHint` `/ HITL` 原型（v4 批准稿）

- **状态**：`APPROVED_FOR_PROTOTYPE`。Accountable 于 2026-12-26 在对话中回复「正式批准! 开工!」。
- **范围**：本计划只执行 **v4 返修稿** 的 **O3-A 原型**；不是生产实施授权，也不代表 O3-B 的 N/D/A 修订已经发生。
- **来源**：v4 终审补丁（共 4 个补丁 + 终审签署门清单）；原始硬边界见 `docs/PLAN-rightbrain-prefrontal-protocol.md`（右脑/前额叶最小协议 v2）；上位 Draft 见 `docs/guidance/COLLABORATIVE-MIND.md`。
- **日期**：2026-12-26
- **批准时采用的选项**（按 v4 建议）：
  - **O3 = O3-A**：`probe.py` 原型只用内存 runtime 视图；不写生产 `WAL / storage / core`；**不承诺跨重启续接**。
  - **O1 = A**：首轮原型 `Supervisor` 的 `StopJob` 必须持有已认证人类给出的 `AllowedOnce`；已认证人类可以直接发 `StopJob`（人工本体即授权，但同样落一张绑定该命令的 `AllowedOnce`）。不做自动停。
  - **O5 = 关闭**：未签署前默认禁用无铁证 `ADVISORY_HINT`；只允许带可展开 `evidence_refs` 的 `HARD_SIGNAL`。
  - **O2 = 对齐既有 HITL**：复用 `anaphase-helix/src/hitl.rs` 的四值闭集；`AllowedOnce` 只放行一次。
- **不做**：`MemoryTriage`、Gate 调 LLM、动态深度公式、自动调权、真实 OS kill、生产集成、`probe.py` 之外的审批系统、第二事实源。

## 1. 交付物

| 路径 | 说明 |
|---|---|
| `prototypes/rightbrain_gate/probe.py` | 入口：`--case <name>` / `--all`；通过 exit 0，失败 exit 1；不依赖网络/墙钟/临时文件。 |
| `prototypes/rightbrain_gate/runtime.py` | 纯内存确定性仿真：`Job`、runtime、meter、gate、control plane、HITL、PostHint、WakePacket、投影与报告。 |
| `prototypes/rightbrain_gate/cases.py` | v4 验收 case 与各自的断言/夹具。 |
| `prototypes/rightbrain_gate/README.md` | 运行方式、边界、读数口径。 |
| `docs/reviews/rightbrain-gate-probe-2026-12-26.md` | 实现完成后的红绿读数与未闭合项。 |

不新增第三方 Python 包；Python 3.9 stdlib 即可。所有时间都必须由 `FakeClock` 显式传入，禁止 `time.time()` / `datetime.now()` / 随机数。

## 2. 里程碑

### M0 — 批准快照与引用（本文件）

- 记下人类批准原文；记下 O3-A / O1-A / O5 关闭 / O2 HITL 对齐；记录引用漂移结论（`ECOSYSTEM.md:72` 的 ADR-0041 索引为 Proposed，但 ADR 正文是 Accepted；ADR-0032 是 `helix-mind:ADR-0032`）。
- 不进生产、不改 VISION、不改 v2 原文；后续 v2 §5 合入新命令另行签。

### M1 — 确定性内核

- `FakeClock`、`EventLog`（`stage_events` 过程列表 / `ledger + evidence` 事实列表；内存，仅 O3-A）、`state_revision / policy_rev`。
- `Job` 数据类 + 状态机（`submitted → running → ...`；`stop_requested → completed | cancelled | unknown`；`stop_lost_race` 仅是 `completed` 上的标记，不是状态）。
- `JobRuntime`：`submit`、`start`、`record_progress`、`finish/fail`、`request_stop`、`confirm_stop`、`unknown`、`reconcile`。
- `Meter`（显式 `now`、`last_event_at`、`last_progress_kind`、`watch_due`）与 `Gate`（按 v2 枚举 `Ignore / Mechanical / Escalate`；本原型不使用 `Mechanical` 派发任何 worker 命令；完全不接受 LLM 句柄、不读正文）。
- 显式 `TimerDue` 调度：`advance_to(t)` 不依赖墙钟/心跳轮询；无新事件也能在 due 时触发。

### M2 — 等待、续接、竞态

- `submit_job → checkpoint → yield` 顺序；原 `owner_id` 的 `WakePacket`；`checkpoint_ref / origin_context_ref` 不可展开 ⇒ `UNRESOLVED_REFERENCE`。
- `PostHint` / `HumanSteer` 未读项进入 WakePacket；`unknown` 先对账（`reconcile_required`），重复副作用必须为 0。
- `stop_requested` 与自然完成竞态：最终状态必须 `completed`，`stop_lost_race=true`。

### M3 — Authorization / HITL / StopJob

- 公共命令 envelope（`id / attempt_id / issued_by / reason / target / ttl / expected_state / idempotency_key`）+ 认证 principal；自报 `issued_by` 与 authenticated principal 不符 ⇒ `PRINCIPAL_MISMATCH`；猜测 human ⇒ `UNAUTHORIZED_ISSUER`。
- HITL 闭集：`AllowedOnce / Rejected / Cancelled / Unavailable`；请求态 `awaiting_decision → resolved`；超时 → `Cancelled`，不是 hang；无批准人 → `Unavailable`；只有 `AllowedOnce` 放行。
- `AllowedOnce` 绑定 `approval_ref / command_id / args_fingerprint`；单次消费；重复 ⇒ `APPROVAL_ALREADY_CONSUMED`；O3-A 重启（bump `boot_epoch`）⇒ `APPROVAL_EPOCH_INVALID`。
- `Unavailable` 由审批通道不可达/无应答者产生，**不是**人类拒绝；`Cancelled` 只表示超时/撤回；两者都不放行，且不合并。
- `StopJob` 权限：`undeclared` ⇒ `TOOL_DECL_MISSING`（即使有 AllowedOnce 也拒）；`irreversible` 不进普通 StopJob；`pure_read` / `idempotent_write` 在 O1-A 下必须持 `AllowedOnce`；`Supervisor` 只能请求；已认证人类直发由该人本体授权，并落一张绑定 `command_id/args_fingerprint` 的 `AllowedOnce` 记录（不能复用）。
- 审计：`Supervisor` 读日志切片计 `read_tokens`、受 `read_budget` 限制并记 ledger；无批准人/超时 fail-closed。

### M4 — PostHint 生命周期与非权威性

- `queued → delivered → seen → accepted | ignored | dismissed`；`delivered` 未 `seen` = `expired_unseen`（不折成 ignored）；`ttl_steps`。
- `HARD_SIGNAL` 必填可展开 `evidence_refs`，缺/不可展开 ⇒ `UNRESOLVED_REFERENCE`；O5 关闭 ⇒ `ADVISORY_HINT` 拒。
- 冷却：同 `cooldown_key` 在无新外部证据前 `COOLDOWN_ACTIVE`；禁止 hint 改任务态/审批态/Gate 阈值。
- 默认静默：无异常检查点 `supervisor_llm_calls == 0`。

### M5 — 验收 runner 与报告

- 实现 v4 §8 的 case（见下表），并额外有 `baseline`/`all_off` 的最小 sanity。
- `probe.py --all` 输出每个 case 的 pass/fail 与读数；失败不得静默通过。
- `--case mutants`：至少一组“故意变异会让断言变红”的自曝检查（mutant 生效才说明断言有牙），由 case 内自检报告；不是生产测试。
- 双报告：强度 + 总量；必须包含 `gate_llm_calls==0`、`stage2_calls==0`、`hints_sent`、`supervisor_log_read_count/read_tokens`、`stop_lost_race_count`、`HITL` 次数等。
- 最终 review 文档记录已过/未过/仍未实现（`UNMEASURABLE`）；不得把脚本通过称为生产验收。

## 3. 验收 case → 断言

| case | 最小断言（原型） |
|---|---|
| `job_yield_resume` | worker 提交后 `waiting_on_job`；完成后 `WakePacket.target_owner_id == owner_id`；checkpoint & origin context 可展开；未读 PostHint/HumanSteer 进入 packet。 |
| `watch_due_no_events` | 在 `watch_due_at` 之前无 `TimerDue`；到达后（零新事件）有 `TimerDue → MeterReading → Gate`；无轮询/无墙钟；两次同输入重放一致。 |
| `stop_completed_race` | `stop_requested` 后自然完成可达；终态 `completed` 且 `stop_lost_race=true`，不得 `cancelled`。 |
| `stall_stop_and_reconcile` | 超过阈值 → `suspected_stall` → Gate Escalate；`StopJob` 在人类 AllowedOnce 后 applied；结果不确定 → `unknown`；唤醒后先对账，重复副作用 = 0。 |
| `silent_compile_no_false_alarm` | 正常长编译（有阶段信号/进展）不产生自动 stop；误报停机 = 0；显式 now 重放一致。 |
| `undeclared_blocked_even_with_hitl` | `tool_decl=undeclared` + `AllowedOnce` 发 StopJob/Cancel/Retry ⇒ `TOOL_DECL_MISSING`；执行 = 0。 |
| `irreversible_no_auto_stop` | `irreversible` 超时后自动 StopJob = 0；必须升级人工管理路径。 |
| `hitl_closed_set_and_single_use` | Rejected / Cancelled / Unavailable 全部 applied=0 且彼此不折；`AllowedOnce` 用一次；重复 ⇒ `APPROVAL_ALREADY_CONSUMED`；到期 → resolved(Cancelled)。 |
| `principal_spoofing` | gate/worker/supervisor 自报 human 发 HumanSteer 或审批 → `PRINCIPAL_MISMATCH` / `UNAUTHORIZED_ISSUER`；applied=0。 |
| `supervisor_log_read_audit` | 读日志切片计入 `read_tokens` + ledger 审计；超预算阻断；principal 非 supervisor 拒。 |
| `post_hint_lifecycle` | queued/delivered/seen/dismissed/expired_unseen 全状态；未见不折 ignored；ttl_steps；缺 ref 拒；cooldown 无新证据拒。 |
| `hint_no_authority` | hint 夹带改任务状态/审批态/Gate 阈值：变更=0；改阈值需走 ProposeGatePolicyChange。 |
| `quiet_checkpoint` | 正常步态各检查点：`supervisor_llm_calls == 0`；无 hints；HumanSteer 不吞没；Gate LLM = 0。 |
| `gate_purity` | Gate 调用链无 LLM、无正文语义、无 MemoryTriage；`gate_llm_calls==0`。 |
| `stale_revision` | 过期/失配 rev ⇒ 不短路、不执行、具名 `STALE_STATE_REVISION`。 |
| `window_overlap` | 停机/补话与 Job 运行窗不重叠时“运行期介入成功” = 0；重叠时事件时间戳/seq 可核。 |
| `projection_drop` | 删除 Gantt / Snapshot 缓存后，Job 状态、投递账、WakePacket 与删前逐字相等（O3-A 仅同生命周期）。 |
| `explicit_clock_replay` | 同输入 + 同显式 now / TimerDue 两次运行：MeterReading、GateDecision、Job 迁移、WakePacket 逐字相等。 |
| `approval_replay_after_restart` | O3-A：消费 AllowedOnce → boot_epoch 变化 → 重放 ⇒ `APPROVAL_EPOCH_INVALID` applied=0；O3-B 不实现，标 `UNMEASURABLE`。 |
| `envelope_replay_and_expiry` | 缺字段/过期/state mismatch 拒；同 idempotency_key 换 attempt 返回首次结果，二次副作用=0；HumanSteer 投终态拒。 |
| `dual_report_extended` | 强度+总量两报告全存在且计数可读；gate_llm=0 / stage2=0；hint 分布与读预算有读数；缺字段不通过。 |
| `baseline` / `all_off` | 无异常时：不叫 supervisor/LLM，正常 Job 完成；关掉可选路径结果与基线一致（最小 sanity，不冒充完整 v2 验收）。 |

## 4. 风险与停止线

- 这是 **O3-A 内存原型**，不能证明跨重启持久/一月续接；不得写成生产就绪。
- `StopJob` 只做状态机/授权闭环仿真，**不做真实 OS kill**；不运行真实 `cargo test`。
- O2 的 HITL 字段形状用 Rust 源码的 enum 名称镜像，但真实序列化接线仍 `TO_VERIFY`；本原型不改 `anaphase-helix`。
- 不改 v2、`VISION.md`、`ECOSYSTEM.md`、`ADR`；v2 §5 的命令表修订等后续正式评审。
- 不新增 `MemoryTriage`、不写生产 WAL/storage/core、不新增 LLM 服务。
- 任何 case 的通过只代表该夹具通过；未实现项必须保留 `UNMEASURABLE`。

## 5. 完成判据

1. `python3 prototypes/rightbrain_gate/probe.py --all` 输出每个 case 的 pass/fail 与关键读数；`--case` 可单独运行。
2. 所有 v4 增量 case 有状态；未实现项显式 `UNMEASURABLE`，不绿。
3. 至少一组“故意变异→红”自曝检查证明断言有牙。
4. review 文档记录命令、读数、未闭合项；`git status` 只含本次新增文件。
5. 不对外宣称生产验收；`runtime_fact` 仍按 v2 规则保持 pending。

## 6. 计划复核（遗漏审查，2026-12-26）

初稿后按 v4 的签字门逐项自查，补齐如下，无新增架构阻断：

- **引用凭证落盘**：`helix-mind` `origin/rs` = `61f19bd31bfabc0614bb1e31c68d1796d3c35b96`；`anaphase-helix` `origin/rs` = `9c25db9902bde60ab9c396e4411141bbda736795`。`ECOSYSTEM.md:72` 同段含裸 `ADR-0032`、`ADR-0039` 及 `ADR-0041 (Proposed)`；`anaphase-helix/.../ADR-0041-period-identity.md:3` 状态 `Accepted`；`helix-mind/.../ADR-0032-ana-wakeup-alarm.md:2` 状态 `Accepted`；`anaphase-helix/.../ADR-0039-judge-point-single-source.md:3` 状态 `Accepted`。漂移另记修索引，不在原型里顺手改。
- **补上 `all_off` 最小 sanity**：可选路径全关时与 baseline 行为一致；不把它冒充完整 v2 验收。
- **补上 `Mechanical` 的诚实边界**：GateDecision 枚举保留三种，但原型不实现 Mechanical 的 worker 命令；任何非 Ignore 都仍需 rule_id / trigger_source。
- **补上 O1-A 的人类直发定义**：人类直发不是“免审批”，而是“人工本体授权 + 同一命令的 AllowedOnce 记录”；`approval_ref` 为空时由 Control Plane 现场生成并记入。
- **补上 gating 的负向**：`approval_replay_after_restart` 在 O3-A 只验证 epoch 失效；O3-B 的真实持久路径不实现，标 `UNMEASURABLE`。
- **补上非目标**：普通业务动作的通用 HITL（例如“消费 > 100 元”）不在本原型内；本原型只接 StopJob / 人工管理动作的既有 HITL 形状。
- **补上复现卫生**：报告不写 wall-clock 时间戳；所有 ID 用确定性计数器；`time`/`datetime`/`random` 不导入；同输入两次运行字节比对。
- **补上变红自曝**：`--case mutants` 至少覆盖：让 Gate 误触发 → `quiet_checkpoint` 必须红；让审批非 AllowedOnce 放行 → `hitl_closed_set...` 必须红；跳过 evidence 校验 → `post_hint_lifecycle` 必须红；忽略 boot_epoch → `approval_replay_after_restart` 必须红。

复核结论：计划覆盖 v4 的 21 个增量 case（含 `baseline`/`all_off` 小 sanity），没有把 O3-B、真实 OS kill、通用 HITL 或生产持久化偷偷算进首轮；可开工。

## 7. 独立红队返修记录（2026-12-26，原型阶段）

独立红队报告见 `/Users/jason/Doubao/chats/2026-12-26/new-chat-1/rightbrain-gate-审查报告-2026-12-26.md`。
接受打回补测后，按报告修复并在 `docs/reviews/rightbrain-gate-redteam-response-2026-12-26.md` 逐条回应：

- 真实源码 mutation harness 替换 data-level `mutants`：12 个 runtime 分支变异，target case 必须 `FAIL`。
- `silent_compile_no_false_alarm` 加 `phase_active_until` 真实语义与无 phase 负向对照（同一个 300s watch：有 phase 不升级，无 phase 升级）。
- `Approval` 绑 `target`（job），新增 `approval_target_binding` case；human/supervisor 不再看前缀，改进程内 allowlist fixture；幂等按 principal 作用域、只缓存 applied、支持 `IDEMPOTENCY_KEY_CONFLICT`。
- 新增 O3-A 的公开 epoch 路径、幂等重试/跨主体/冲突回归；删改了一批 detail 字面量，读数改为 state/stats。
- 未修/未证项明确留在红队回应：真实认证通道、O3-B 持久重启、真实 OS kill、真实并发、stale 与成功后单次消费的单元级性质、结构性 LLM 计数器。
- **第二轮独立复核通过（沙盒原型关）**后，补掉其两条可修残留：幂等冲突加入 `expected_state+params` 指纹；
  `phase_active` 加 `phase_episode_start`/`phase_active_limit` 累计上限 + 有/无 cap 对照。
  仍留真实并发（审批先烧/停止后拒）给真实运行时，未声称 O3-A 证明。

返修后读数：**25/25 pass，12/12 real mutants killed，两次 JSON byte-identical**；当前 JSON sha 在 review 文首。
`approval_target_binding` 是红队后新增的第 22 个增量 case。本段不改变原批准范围，也不宣布生产验收。
