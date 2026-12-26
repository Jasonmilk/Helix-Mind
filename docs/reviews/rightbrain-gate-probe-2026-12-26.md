# Review · rightbrain_gate O3-A prototype（2026-12-26）

- **状态**：`PROTOTYPE_READINGS`（**独立红队打回后已返修，第二轮复核通过；其两条可修残留也已补**）；**不是生产验收，不是 runtime_fact，也不是 O3-B 证据**。
- **红队报告与逐条回应**：`/Users/jason/Doubao/chats/2026-12-26/new-chat-1/rightbrain-gate-审查报告-2026-12-26.md`
  → `docs/reviews/rightbrain-gate-redteam-response-2026-12-26.md`。下文的 24/24 是返修前读数，
  当前最终读数是 **25/25**。
- **独立复核（第二轮）**：`/Users/jason/Doubao/chats/2026-12-26/new-chat-1/rightbrain-gate-复核报告-2026-12-26.md`
  → **通过（沙盒原型这一关）**。不是生产验收/O3-B 证据。
- **授权**：Accountable 2026-12-26 对话原话「正式批准! 开工!」；按 v4 终审补丁与上轮建议采用 **O3-A / O1-A / O5 关闭 / O2 对齐既有 HITL**。
- **计划与遗漏审查**：`docs/PLAN-job-runtime-v4-prototype-2026-12-26.md`（commit `fad7bd8`）。
- **实现**：`prototypes/rightbrain_gate/{runtime.py,cases.py,probe.py,README.md}`。
- **运行**：
  ```bash
  cd /Users/jason/Developer/Jasonmilk/helix-mind
  python3 prototypes/rightbrain_gate/probe.py --all
  ```
  → **`SUMMARY passed=25 failed=0 total=25`**，exit 0。
- **原始输出**：`docs/reviews/assets/rightbrain-gate-probe-2026-12-26/result.txt` /
  `result.json`（JSON sha256 `469e0d04b15bf4be8c52c687bc17a967bd5efdca850d2677ed7bb97e4f07cbad`）。
  同一 final code 连跑两次 `--all --json`，`cmp=0`。

## 通过了什么

`--list` 共 25 个 case：2 个最小 sanity（`baseline`/`all_off`）、22 个增量验收 case（21 个 v4 + 红队后新增的 `approval_target_binding`）、1 个 `mutants`。

- **运行与续接**：`job_yield_resume`、`watch_due_no_events`、`stop_completed_race`、
  `stall_stop_and_reconcile`、`silent_compile_no_false_alarm`、`stale_revision`、`window_overlap`。
- **权限/HITL**：`hitl_closed_set_and_single_use`、`approval_target_binding`、`principal_spoofing`、
  `supervisor_log_read_audit`、`undeclared_blocked_even_with_hitl`、`irreversible_no_auto_stop`。
- **边界**：`approval_replay_after_restart`（O3-A epoch）、`envelope_replay_and_expiry`、
  `hint_no_authority`、`quiet_checkpoint`、`gate_purity`、`post_hint_lifecycle`、
  `dual_report_extended`。
- **确定性与投影**：`explicit_clock_replay`、`projection_drop`。
- `mutants`：已换成**真实源码变异**——在 `/tmp` 副本里改 `runtime.py` 分支，起子进程跑指定 case，
  要求输出 `FAIL <target>`；12 个变异全部 killed（细节见逐条回应 §1）。
- `py_compile` 通过；三个代码文件不 import `time` / `datetime` / `random`；无网络调用。
  只有 `mutants` 这一测试工具使用 stdlib `subprocess/tempfile` 操作临时副本。

## 红→绿过程（没有靠放宽阈值）

1. 第一次全跑 `11/24`：`_stage(kind, **fields)` 把事件字段 `kind` 撞掉 → TypeError；
   改事件形参名并禁止 payload 覆盖保留字段（`seq/kind/now/layer`）。
2. 第二次 `21/24`：`gate_decision` 的 `**asdict()` 把事件 kind 覆写成 `Ignore/Escalate`；
   改 `decision_kind` 字段。
3. 第二次修复后又 `15/24`：`meter_reading` 的 `now` 撞事件保留字；改 `observed_at`。
4. 返修后 `24/24`、JSON 两次 byte 相等。**没有删除、跳过或放宽断言。**
5. DB 红队打回（假 mutants、`silent_compile` 无 phase 语义、批准未绑 target、human 前缀放行、
   跨主体幂等、拒绝缓存等）后，逐项修复并新增 `approval_target_binding` 与真实 mutation harness：
   **现在 `25/25`、`mutants` 12/12 killed**（第二轮复核后又补幂等参数指纹、phase 上限 2 个 mutant）。
   当前 JSON sha 见文首；仍不夸大未修的真实认证/O3-B/并发。
   详见 `rightbrain-gate-redteam-response-2026-12-26.md`。

## 未闭 / 不要误读

- **O3-B 未实现**：不持久化到现有 `stage events` / `ledger`；没有 N→D→A 修订；
  `approval_replay_after_restart` 只验证 O3-A `boot_epoch` 失效。`O3-B` 标 `UNMEASURABLE`。
- **不是真实 OS kill**：`StopJob` 走状态机/授权/竞态，不启动/终止真实 `cargo test`、不发送 OS signal。
- **不是真实 HITL 接线**：四值枚举按 `anaphase-helix/src/hitl.rs` 镜像；实际序列化字段/通道未改，
  仍 `TO_VERIFY_HITL_SCHEMA`。`authenticated_principal` 是模拟通道参数，不是真实认证。
- **通用动作 HITL 不在本原型**：如「消费 > 100 元须人批」的既有策略/审批层未接入；
  本原型只覆盖 StopJob/人工管理动作的 HITL 形状。
- **不是 v2 全验收**：v2 原 acceptance 的 `baseline` 等全套未都实现；这里只有最小 `baseline`/`all_off` sanity。
  `Mechanical` 枚举保留但未走任何 worker 命令。
- **不是跨重启/一个月续接**：O3-A 无持久化，不承诺。此断言属于 O3-B 之后。
- `supervisor_llm_calls` / `gate_llm_calls` / `stage2_calls` 仍是**结构性常量**（原型没有 LLM 组件）；
  代码事实是“无这些调用面”，不能把 `==0` 测试当行为证明。红队已指出，本 review 接受并降级这个说法。
- **真实身份、真实重启、真实 OS kill、真实并发**仍不在 O3-A：`trusted_humans/ trusted_supervisors`
  只是内存 fixture；`boot_epoch` 不是 WAL 重载；`StopJob` 不杀进程；单线程顺序模拟不构成锁/事务验证。
- `stale_revision` 保留为 Gate 纯函数单元检查；成功停机后的 `APPROVAL_ALREADY_CONSUMED` 是单元级
  （公开 `dispatch` 会先被 state 检查挡住）；未伪造成端到端。
- 真实 `PostHint` 小模型/记忆分拣（MemoryTriage）从未进入本原型；Gate 0-token。

## 下一步

1. 独立红队二轮复核已通过；复核后补的两条残留（幂等参数指纹、phase 上限）与 12 个真实 mutant
   请再做一次轻复核。仍不把沙盒通过当生产验收。
2. 若接受，再把 v2 §5 命令表（`PostHint` / `HumanSteer` / `StopJob`）与 O3-B 的 N/D/A 另走正式修订；
   本次没有偷偷把规范改掉。
3. 真实 HITL 字段签名、真实 stop 通道、真实跨重启持久化都待后续单独审批。
4. **不宣布生产验收、不写 `runtime_fact`、不开 Gate C。**

## 独立复核（第二轮，2026-12-26）

- 复核报告：`/Users/jason/Doubao/chats/2026-12-26/new-chat-1/rightbrain-gate-复核报告-2026-12-26.md`
- 结论：**通过（沙盒原型这一关）**；并正式撤回上一轮误报的 `confirm_stopped("completed")` 双计
  （两种合法入口都只从 `stop_requested` 出发，先走其一第二个就会被状态机挡住）。
- 复核当时实跑：`--all` → 25/25；两次 JSON 和提交的 `result.json` 一致（当时 sha
  `623f9ab…`）；独立重做 10 个源码变异，10/10 在目标断言处 FAIL（不是语法/导入红）。
- 复核时记录为**进入真实试点前必须补**的残留（处置见下）：
  1. ~~幂等冲突只比 `kind + target`，改 `params.message` 会 replay~~ → **复核后已修**：
     增加 `expected_state + 规范化 params` 指纹，新增 `IDEMPOTENCY_KEY_CONFLICT` 回归与 mutant。
  2. ~~`phase_active` 可被持续心跳无限续期~~ → **复核后已修**：
     增加 `phase_episode_start` / `phase_active_limit` 累计上限；加有/无上限对照与 mutant。
  3. **仍留待真实运行时**：`_stop_job` 仍是同步顺序单线程 twin；真实并发下“审批先烧、停止后拒”的
     事务/锁/版本 CAS 与回滚，不是这份 O3-A 原型已证明的。
- 复核后补修后当前读数：`--all` 25/25；真实源码 mutant **12/12 killed**；result JSON sha
  `469e0d04b15bf4be8c52c687bc17a967bd5efdca850d2677ed7bb97e4f07cbad`，两次 byte-identical。
- 其余未证明项不变：真实认证通道、O3-B 持久重启/N→D→A、真实 OS kill、真实 HITL 序列化接线、
  通用业务 HITL（>100 元类）、v2 全套验收、结构性 LLM 计数的行为证明。**原型通过不覆盖这些。**
