# 独立红队报告 · 回应与修复（2026-12-26）

- **红队报告**：`/Users/jason/Doubao/chats/2026-12-26/new-chat-1/rightbrain-gate-审查报告-2026-12-26.md`
- **处置**：**接受打回补测**。原报告中的假 mutants、假 `silent_compile`、三处真实安全洞按报告修复；
  没有修成/不该由 O3-A 证明的部分继续明说，不写通过。
- **复核结果**：第二轮独立复核 **通过（沙盒原型这一关）**；其上轮双计误报已撤回。
  随后按复核残留又补了 2 条（幂等参数指纹、phase 累计上限），当前 `--all` → **25/25 pass**；
  **12** 个真实源码变异全部 killed；两次 JSON 逐字节一致
  （sha256 `469e0d04b15bf4be8c52c687bc17a967bd5efdca850d2677ed7bb97e4f07cbad`）。
- **未改**：生产 WAL/storage/core、`anaphase-helix`、v2、VISION、O3-B、任何实际进程。

## 逐条处置

| 红队指出 | 处置 | 结果 |
|---|---|---|
| 4 个 `mutants` 是 data-level、删真实安全分支仍绿 | **接受，已重写** | `mutants` 现在在 `/tmp` 副本里**真正改 `runtime.py` 分支**，起子进程跑指定 case；必须 `FAIL target`（不能是语法/导入错也算）。10 个真实变异全部 killed：必列于 §1。 |
| `silent_compile` 只测 80<100 算术，`phase_change` 与 `output` 同结果 | **接受，已修** | 新增显式 `phase_active_until`；`record_progress('phase_change')` 设置它，`MeterReading.phase_active` 与 `stall_suspected` 真实区分。用例：watch=300>阈值100，有 phase（t=200）→ 0 escalate；无 phase 的负向对照 → 1 escalate。 |
| `Approval` 不绑目标作业，可跨 job 兑换 | **接受，已修** | `Approval` 加 `target`；`request_approval` 必须给合法 target；`_consume_approval` 比对 target。新增 `approval_target_binding`：job1 的 AllowedOnce 打 job2 ⇒ `APPROVAL_BINDING_MISMATCH`、未 applied、未消费。 |
| 任意 `human:*` 前缀被放行 | **接受，已修** | 不再用前缀当身份：`trusted_humans` / `trusted_supervisors` allowlist；未列 `human:not-the-owner`、`supervisor:999`、worker 直发 StopJob 全 `UNAUTHORIZED_ISSUER`。**真实认证通道仍不是本原型**，见余留。 |
| 跨主体幂等键互吞（human 与 supervisor 同 key） | **接受，已修** | 幂等 scope = `authenticated_principal + "|" + key`；同主体同 key 换 kind/target ⇒ `IDEMPOTENCY_KEY_CONFLICT`。新增用例断言两类主体同 key 都各自一次。 |
| 拒绝结果也缓存、修正后同 key 回放旧错 | **接受，已修** | 只有 `result.ok and result.applied` 才写幂等；`STATE_MISMATCH` 不污染 key。新增正确重试断言。 |
| `_consume_approval` 私有路径拿绿 | **部分接受，已补公开路径；余留明说** | epoch：新增**未消费** AllowedOnce 经 `dispatch → StopJob` 的公开路径，bump epoch ⇒ `APPROVAL_EPOCH_INVALID`。另：成功停机后公开 `dispatch` 会被 `STATE_MISMATCH` 拦下，`APPROVAL_ALREADY_CONSUMED` 只能在 `_consume_approval` 单元级可达——我们保留并**标为单元级**，不假装公开端到端。 |
| `stale_revision` 直接调纯函数、真实 `_timer_due` 走不到 | **部分接受，未扩造公开路径** | 保留为 Gate 纯函数单测；单线程 `advance_to` 里当前不可能产出 stale rev。标为 `gate_unit_only`，不作为端到端证明。 |
| `apply_stop` 只有一处调用、`can_auto_stop` 死代码、没有自动停路径 | **接受为范围说明** | O3-A/O1-A 不实现自动停；“没自动停”是**结构性缺席**，不是能变红的行为证明。review 不再把它写成被测试证明。 |
| `gate_llm_calls` / `supervisor_llm_calls` / `stage2_calls` 恒 0 | **接受** | 它们仍是**结构性常量**（原型没有 LLM 客户端/功能）；不拿 `==0` 当行为证明，只宣布代码存在面的事实，见余留。 |
| `dual_report.total_tokens` 等硬编码；多处 detail 字面量 | **接受，已改一批** | `due`、`timeout`、`allowed_once`、`overlap_applied`、`signature_equal`、`bytes_equal`、`gate_llm_calls`、`human_steer_in_wake`、`cross_principal` 等改为读 state/stats/实际回执。仍有 `UNMEASURABLE`、检查名等说明性常量，不冒充实测。 |
| `explicit_clock_replay` 两次纯内存相同是构造必然 | **接受为限定** | 只当回归保险（防以后引入 time/random/IO 漂移），不声称“验证了现实确定性”。 |
| 无系统时钟/无网络/无 LLM 的导入面检查 | **接受** | runtime/cases 仍无 time/datetime/random；`mutants` 是测试工具，例外地使用 stdlib `subprocess/tempfile`，只操作临时副本。 |
| `confirm_stopped('completed')` 双计 `stop_lost_race_count` | **未复现** | 状态机里 `finish_job` 与 `confirm_stopped` 都只从 `stop_requested` 出发，先走其一则另一个必 `JOB_STATE_MISMATCH`；未发现合法双计路径。若红队有额外序列，请附复现。 |

## 1. 真实源码变异（全部 killed）

`--case mutants` 在临时副本中逐个替换 `runtime.py` 的单点分支，再子进程运行 target case；只有
`returncode != 0` **且**输出 `FAIL <target>` 才算 killed（语法/导入失败不算）。

1. 删 `AllowedOnce` 检查 → `hitl_closed_set_and_single_use` 红
2. 删 `boot_epoch` 检查 → `approval_replay_after_restart` 红
3. 删 `undeclared` 拦截 → `undeclared_blocked_even_with_hitl` 红
4. 删 `irreversible` 拦截 → `irreversible_no_auto_stop` 红
5. 删 `issued_by == authenticated_principal` 一致性检查 → `principal_spoofing` 红
6. 删 `ap.consumed` 单次消费检查 → `hitl_closed_set_and_single_use` 红
7. 删 approval `target` 绑定检查 → `approval_target_binding` 红
8. `human` allowlist 改回前缀放行 → `principal_spoofing` 红
9. 幂等 scope 改回全局 key → `envelope_replay_and_expiry` 红
10. 幂等缓存改回“拒绝也缓存” → `envelope_replay_and_expiry` 红
11. 删幂等的 `payload_fp` 比较 → `envelope_replay_and_expiry` 红
12. 删 phase 累计上限（改回 `now + grace`）→ `silent_compile_no_false_alarm` 红

**局限**：这仍是 data-level? 不——它改源码并跑独立进程。但它只覆盖这 12 个分支，不是完整 mutation testing；
`gate_purity` 的纯 LLM 缺席、真实并发、真实 O3-B 都不在这些 mutant 里。

## 2. 仍然不宣称 / 不在 O3-A

- **真实身份认证**不存在：`trusted_humans`/`trusted_supervisors` 是进程内 fixture；正式系统仍需真实通道/allowlist。
- **真实重启/持久化**：仍只是 `boot_epoch` 模拟；没有 WAL reload、没有 O3-B、没有一个月续接。
- **真实 OS 停机**：仍只状态机；没有真实进程/信号/退出与副作用核查。
- **真实并发**：单线程顺序模拟；没有锁/事务；`stop` 与 `completed` 的真正交错仍待后续。
- **stale revision** 只测 Gate 纯函数；**单次消费**公开路径不可达，保留单元级。
- `gate_llm_calls` 等仍是结构性 0；`MemoryTriage`、通用 HITL（>100 元类）、v2 全套验收、生产验收都未做。
- 这次是对**原型测试真实度**的返修，不是对生产验收的宣布。

## 3. 当前验证命令

```bash
cd /Users/jason/Developer/Jasonmilk/helix-mind
python3 prototypes/rightbrain_gate/probe.py --all
# SUMMARY passed=25 failed=0 total=25
python3 prototypes/rightbrain_gate/probe.py --case mutants
```

证据：`docs/reviews/assets/rightbrain-gate-probe-2026-12-26/result.{json,txt}`（sha256 见上）。
文件改动仅：`prototypes/rightbrain_gate/runtime.py`、`cases.py`、`README.md`、本回应与 review 读数。

## 第二轮复核后的残留补修（2026-12-26）

第二轮复核报告：`/Users/jason/Doubao/chats/2026-12-26/new-chat-1/rightbrain-gate-复核报告-2026-12-26.md`
→ **通过（沙盒原型这一关）**，并撤回上轮双计误报。其第 3 节两条可修的残留已补：

1. 幂等冲突加入 `expected_state + 规范化 params` 指纹：同主体/key/kind/target 只改
   `params.message` ⇒ `IDEMPOTENCY_KEY_CONFLICT`，不创建第二条 notice；相同命令仍 `IDEMPOTENT_REPLAY`。
2. `phase_active` 增加累计上限：新增 `phase_episode_start` / `phase_active_limit`；
   连续 `phase_change`/`heartbeat` 只能到 episode 上限，真实 `output` 才能开启新 episode。
   用例加入有 cap / 无 cap 对照（阈值 50、grace 100、limit 200）。

新增两个真实源码 mutant：`idempotency_payload_guard_removed`、`phase_active_cap_removed`；
当前 **12/12 killed**，JSON sha `469e0d04b15bf4be8c52c687bc17a967bd5efdca850d2677ed7bb97e4f07cbad`。

**仍未修**：真实并发下审批/停止原子性（`_stop_job` 仍是单线程顺序 twin）——属真实运行时，需事务/锁/版本 CAS/回滚。
