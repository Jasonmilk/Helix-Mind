# 收口 · rightbrain_gate O3-A 原型（2026-12-27）

- **状态**：**沙盒原型这一关收口；不是生产验收、不是 O3-B、不是 `runtime_fact`。**
- **后续（2026-12-27）**：Gate 1 已签，P2 Task substrate 已实现并出 30/30 证据（Gate 2 待签）；见
  `docs/reviews/rightbrain-task-p2-2026-12-27.md`。本页的 `当前 HEAD`/25/25 读数是 **O3-A 收口时点快照**。
- **授权**：Accountable 2026-12-26 回复「正式批准! 开工!」；随后同意“先修试点前残留，再走 v2 §5 / O3-B 正式修订”。
- **当前 HEAD**：`1b3d0d0`（在 `b21eec4` 的独立复核通过版之上补了两条残留；`35ab2c3`/`fad7bd8` 是 review/plan）。
- **当前读数和证据**：`--all` → 25/25 pass；真实源码 mutant → 12/12 killed；两次 JSON 与
  `docs/reviews/assets/rightbrain-gate-probe-2026-12-26/result.json` 一致，sha256
  `469e0d04b15bf4be8c52c687bc17a967bd5efdca850d2677ed7bb97e4f07cbad`。
- **复核历史**：
  1. 第一轮红队打回（假 mutants、假 phase、三处安全洞）→ 修复（`b21eec4`）。
  2. 第二轮独立复核：**通过（沙盒原型这一关）**，并撤回其上一轮双计误报。
  3. 复核后又补两条可修残留（`1b3d0d0`）：幂等冲突加入 `expected_state+params` 指纹；
     `phase_active` 加 `phase_episode_start` / `phase_active_limit` 累计上限 + 有/无 cap 对照 + 2 个 mutant。
  4. **这最后两条补修尚未经独立轻复核**。当前 12/12 mutants 是本地（实现者）真实源码变异结果；
     第二轮红队复核的是 `b21eec4`（当时 10/10 mutants），不是 `1b3d0d0`。

## 已关（可引用）

- `prototypes/rightbrain_gate/`：O3-A 纯内存、显式时钟、无 LLM、无网络、无生产写入的脚本化 twin。
- 25 个 case：2 最小 sanity + 22 增量验收（含 `approval_target_binding`）+ 1 个 `mutants`。
- 12 个真实源码 mutant：AllowedOnce、epoch、undeclared、irreversible、issued_by、single-use、approval target、
  human allowlist、幂等 scope、拒绝缓存、payload fingerprint、phase cap。
- 计划、遗漏审查、review、红队回应、复核判词、结果文件均已落盘。

## 未关（不得被本次收口覆盖）

- **刚补的两条残留的独立轻复核**未做；在它过之前，当前 HEAD 只能称“实现者自跑通过（第二轮通过 + 2 条补修）”。
- **真实并发原子性**：`_stop_job` 仍是单线程顺序 twin；真实运行时的事务/锁/版本 CAS/回滚未做。
- **真实认证/签名通道**：`trusted_humans/trusted_supervisors` 只是进程内 allowlist fixture。
- **O3-B 持久化/WAL 重载、N→D→A 修订、生产代码**：一律未做。
- **真实 OS kill / 真实 cargo test / 真实 HITL 序列化接线 / 通用业务 HITL（>100 元类）**：未做。
- **v2 §5 命令表同步**：`PostHint` / `HumanSteer` / `StopJob` 仍只在技术指导与原型里，未合入 v2。

## 下一道门（未授权自动越过）

1. 独立红队/架构师对 `1b3d0d0` 做**轻复核**（看两处补修与 2 个新 mutant）。
2. 若通过，再把 v2 §5 命令表修订 + O3-B 的 N/D/A 单独提案、签署、实现。
3. 进入真实试点前，至少处理真实并发原子性、真实认证通道、真实 stop 通道与 HITL 接线。

**收口判词：O3-A 沙盒原型阶段结束；不宣布生产验收，不写 `runtime_fact`，不开 Gate C。**
