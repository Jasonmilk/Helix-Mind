# Review · rightbrain_gate O3-A prototype（2026-12-26）

- **状态**：`PROTOTYPE_READINGS`；**不是生产验收，不是 runtime_fact，也不是 O3-B 证据**。
- **授权**：Accountable 2026-12-26 对话原话「正式批准! 开工!」；按 v4 终审补丁与上轮建议采用 **O3-A / O1-A / O5 关闭 / O2 对齐既有 HITL**。
- **计划与遗漏审查**：`docs/PLAN-job-runtime-v4-prototype-2026-12-26.md`（commit `fad7bd8`）。
- **实现**：`prototypes/rightbrain_gate/{runtime.py,cases.py,probe.py,README.md}`。
- **运行**：
  ```bash
  cd /Users/jason/Developer/Jasonmilk/helix-mind
  python3 prototypes/rightbrain_gate/probe.py --all
  ```
  → **`SUMMARY passed=24 failed=0 total=24`**，exit 0。
- **原始输出**：`docs/reviews/assets/rightbrain-gate-probe-2026-12-26/result.txt` /
  `result.json`（JSON sha256 `e920641b208702f45fb2286d44069406e0a55275e2915561bdca9b2c5113210c`）。
  同一 final code 连跑两次 `--all --json`，`cmp=0`。

## 通过了什么

`--list` 共 24 个 case：2 个最小 sanity（`baseline`/`all_off`）、21 个 v4 增量验收 case（含负向）、1 个 `mutants` 自曝。

- **运行与续接**：`job_yield_resume`、`watch_due_no_events`、`stop_completed_race`、
  `stall_stop_and_reconcile`、`silent_compile_no_false_alarm`、`stale_revision`、`window_overlap`。
- **权限/HITL**：`hitl_closed_set_and_single_use`、`principal_spoofing`、
  `supervisor_log_read_audit`、`undeclared_blocked_even_with_hitl`、`irreversible_no_auto_stop`。
- **边界**：`approval_replay_after_restart`（O3-A epoch）、`envelope_replay_and_expiry`、
  `hint_no_authority`、`quiet_checkpoint`、`gate_purity`、`post_hint_lifecycle`、
  `dual_report_extended`。
- **确定性与投影**：`explicit_clock_replay`、`projection_drop`。
- `mutants`：4 个 data-level 变异（false supervisor wake / missing evidence / ignored epoch /
  non-AllowedOnce approval）都必须让对应不变式转红；实际 `mutants_red` 列 4 个。
- `py_compile` 通过；三个代码文件不 import `time` / `datetime` / `random`；无网络调用。

## 红→绿过程（没有靠放宽阈值）

1. 第一次全跑 `11/24`：`_stage(kind, **fields)` 把事件字段 `kind` 撞掉 → TypeError；
   改事件形参名并禁止 payload 覆盖保留字段（`seq/kind/now/layer`）。
2. 第二次 `21/24`：`gate_decision` 的 `**asdict()` 把事件 kind 覆写成 `Ignore/Escalate`；
   改 `decision_kind` 字段。
3. 第二次修复后又 `15/24`：`meter_reading` 的 `now` 撞事件保留字；改 `observed_at`。
4. 现在 `24/24`，JSON 两次 byte 相等。**没有删除、跳过或放宽断言。**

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
- `supervisor_llm_calls == 0` 是结构性常量（原型没有 LLM 组件）；它证明脚本路径没有 LLM，
  不等于生产接线后的独立证明。
- 真实 `PostHint` 小模型/记忆分拣（MemoryTriage）从未进入本原型；Gate 0-token。

## 下一步

1. 请架构师/独立审查者复核本 review 与 probe 结果（当前为同一个实现者自跑，不能替代独立复核）。
2. 若接受，再把 v2 §5 命令表（`PostHint` / `HumanSteer` / `StopJob`）与 O3-B 的 N/D/A 另走正式修订；
   本次没有偷偷把规范改掉。
3. 真实 HITL 字段签名、真实 stop 通道、真实跨重启持久化都待后续单独审批。
4. **不宣布生产验收、不写 `runtime_fact`、不开 Gate C。**
