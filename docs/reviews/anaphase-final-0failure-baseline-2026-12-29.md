# Anaphase 最终基线 · 全量 all-targets 0-failure（2026-12-29 深夜）

> **后续状态（2026-12-30）**：**SD-01 已按 C 案实现并合入**（`anaphase-helix rs@325246f`、`Tuck rs@427e0a1`）关闭为 `FIXED（代码与回归已合入；未部署验证）`；**SD-02** 已按 Tuck README 纯文档校正关闭为 `FIXED（仅文档；规划中 crate 仍未建）`；**SD-03 仍 OPEN**。验收见 [SD-01 实现验收报告](sd01-implementation-acceptance-2026-12-30.md)，状态以[独立安全债务登记](../helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md)为准。以下保留 2026-12-29 基线与当时状态原文；本次测试全量本身没有修 SD-01 / SD-03。

- **状态**：`FINAL_BASELINE_GREEN_0_FAILURE`；这是**构建/测试基线收据**，不是重构授权，不是生产验收，不是新架构批准。**本测试基线未改安全债务；后续纯文档小单（2026-12-30）把 SD-02 关闭为 FIXED（仅文档；规划中 crate 仍未建），SD-01 / SD-03 仍 OPEN**，以 [独立安全债务登记](../helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md) 为准。
- **事实底座**：`/Users/jason/Developer/Jasonmilk/anaphase-helix`，分支 `rs`，测试时 HEAD **`a0a8953`**，工作区干净；
  `helix-mind` 的 `tools/install-hooks.sh`（`14cef22`）也在本次测试前的状态。**没有拆 `main`、没有解 `ci144 ↔ run_cycle`、没有进 P3、Gate 2 状态不变。**
- **覆盖的独立提交**（均在本次全量之前）：

| 提交（仓） | 内容 |
|---|---|
| `76677d8`（anaphase-helix） | **D1=A**：PASS 时显式显示过期 CI-6 waiver（警告不改变退出码/阈值/waiver 表） |
| `16266ef`（anaphase-helix） | **D2=A**：删除 `OnAuditError` 参数与 `ReportSuccess` 分支；两条 Execution 路径统一 fail-closed；同步测试/guard/pit |
| `5ef901f`（anaphase-helix） | 内层 **A→B→A** 早停守卫：成功工具轮后按 `(calls, 本轮 evidence)` 识别**非连续重复**，置 impasse、清挂起 calls、停止；连续相同轮仍走原有路径（ContinueOnce 流程不破坏） |
| `84d0786`（anaphase-helix） | 只更新 6 个失配测试的 stub/流程期望，保留全部安全/账本/verdict 断言；`full_chain_met` 的 `context.calls` 断言等价迁到 `job.calls` + 最终 calls-empty 检查 |
| `a0a8953`（anaphase-helix） | 确认 `cb1eabe` 的 `assistant/attempt.say` 为有意新增后更新 snapshot golden |
| `14cef22`（helix-mind） | `lumtract-v14` 是 `lumtract` 的 linked worktree（共享 `core.hooksPath`），加入 `REPOS` 并把 hooks 循环改为接受 `.git` 文件；未加入 EXCLUDE |

**只读不变量复核**（更新测试前）：[19db334 invariant audit](anaphase-19db334-invariant-audit-2026-12-29.md)
（调用 `git show` 与源码行；`6697d75`）。

## 最终全量运行

```text
cd /Users/jason/Developer/Jasonmilk/anaphase-helix
CARGO_INCREMENTAL=0 cargo test --all-targets --no-fail-fast -j 4
```

- **开始**：2026-12-29 **22:53:48**（本地）；**结束**：**23:44:24**。**总窗口 50m36s**（构建 4m24s；测试阶段约 46m12s）。
- 构建：`Finished \`test\` profile [unoptimized + debuginfo] target(s) in 4m 24s`。复用已有 `target/debug` 缓存，未 `cargo clean`；仅重新编译变更后的 lib/测试目标。
- **耗时构成备注**：56 个测试目标自报测试耗时合计仅 **60.16s**（最长 `pipeline_e2e` 27.22s、lib 26.32s）；测试阶段其余时间主要是本机逐个启动/加载 56 个测试二进制的开销，不是测试用例执行耗时。
- **`EXIT_CODE=0`**。
- **56 个测试目标**（4 个 `unittests`：lib、agui、main、up + **52 个集成测试文件**）：
  - **599 passed**
  - **0 failed**
  - **11 ignored**（均非失败，不计入 passed）：9 个 live/手动项（`ci144_live` 1、`plugin_live` 3、`tentacle_live` 3、`tentacle_live_web_search_p0g` 1、`knowledge_seed` 1）+ 1 个需变异/重建的手动 guard（`ci_guards`）+ 1 个 K15 待实现判据（`session_convergence`）
  - 日志中 **0 条 `FAILED`**。
- 原始完整日志：[cargo-test-all-targets-final-0failure.txt](assets/anaphase-baseline-readonly-2026-12-29/cargo-test-all-targets-final-0failure.txt)
  （1212 行，约 63 KB；扫描 `api_key/secret/bearer/password/authorization/sk-...` 唯一命中是测试名
  `route_error_is_named_without_response_secrets`，未见凭据值）。

### 关键目标读数（同一最终全量日志）

| 测试目标 | 结果 |
|---|---|
| `unittests src/lib.rs` | 356 passed / 0 failed |
| `tests/ci_line_budget.rs` | **19 passed / 0 failed**（含 D1 新增 expired-on-PASS 与 active-quiet 断言） |
| `tests/run_cycle_pipeline.rs` | **24 passed / 0 failed**（含 4 个 finalize/full-chain、A-B-A 早停、ContinueOnce、重复轮） |
| `tests/run_cycle_snapshot.rs` | 3 passed / 0 failed（含更新后的 golden） |
| `tests/stage_events.rs` | 4 passed / 0 failed（含 stage6 与 ledger 一致） |
| `tests/security_gate.rs` | 13 passed / 0 failed（含 I5 hooks 声明覆盖） |

## 9 个既有失败 → 0 的闭环

- 起始状态（修复前）记录在 [Anaphase 只读基线](anaphase-baseline-readonly-2026-12-29.md) 与
  [只读诊断](anaphase-run-cycle-pipeline-failures-diagnosis-2026-12-29.md)：全部 56 个测试目标分段覆盖时
  591 passed / **9 failed** / 11 ignored。
- 9 个失败分别是：`run_cycle_pipeline` 5 个、`stage_events` 2 个、`run_cycle_snapshot` 1 个、
  `security_gate`（I5 hooks）1 个。
- **修复方式没有删弱或移除安全/账本不变量断言**：
  - A→B→A 用恢复代码守卫解决（不改大期望值）；现在原测试的 `n == 3` 与 impasse 断言通过。
  - 6 个 ReAct 失配测试只在 stub 中补上“工具计划 → no-tool Step → finalize”的序列，并更新必要的
    ReAct prompt 计数/索引（`2→3`、`3→4`、`p[2]→p[3]`）；plan 不泄漏为回复、finalize 证据回显、
    ledger Unmet、full_chain verdict 非空、verdict/ledger 一致等断言全部保留。
  - 唯一的结构断言迁移：`run_cycle_full_chain_met` 在周期结束后读取的 `context.calls` 已被新 ReAct 的
    最终 no-tool Step 清空（见只读复核 §3），故将“计划被解析并进入 job”的断言迁到 `job.calls`
    （含 `tool == "numbers"`），并新增“最终 `context.calls` 为空”的明确断言。
  - snapshot 只更新了 `cb1eabe` 有意新增的 `say` 字段所在行；I5 是声明面修复（worktree 已在
    `REPOS`，不是 EXCLUDE）。
- 目前没有任何已知 `failed` 测试；`11 ignored` 为既有忽略项，未被当作通过。

## 仍然成立/未变

- **SD-01 与 SD-03 仍 OPEN**；**SD-02 已由后续纯文档提交（2026-12-30，Tuck `6a9fadd`）关闭为 `FIXED（仅文档；规划中 crate 仍未建）`**，见 [独立安全债务登记](</Users/jason/Developer/Jasonmilk/helix-mind/docs/helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md>)。**SD-01 与 SD-03** 仍是未来 CallerVerify / 外部边界提案的 OPEN 硬前置；SD-02 的关闭证据（Tuck `6a9fadd`）仍须按登记引用；规划中的 `tuck-policy` / `tuck-credential` / `tuck-proxy` 仍未建。
  本次测试全量本身没有修 SD-01 / SD-03，也没有改 Tuck / Tentacle / FlowModus 源码；SD-02 的关闭是之后另一笔纯文档小单。
- **没有**拆 `main`、解 `ci144 ↔ run_cycle`、进 P3、改右脑 Gate 2 范围；测试变绿不是对这些事项的批准。
- D1/D2 的裁决与实施记录：[waiver/K-033 options](anaphase-waiver-k033-options-2026-12-29.md)。
