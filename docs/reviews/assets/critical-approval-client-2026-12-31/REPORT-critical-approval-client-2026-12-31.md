# 证据卡：Anaphase Tentacle Critical 审批客户端接线（2026-12-31，返修版）

## 结论

已按 `db-agent-handoff-critical-approval-client-2026-12-31.md` 完成客户端接线，并按 2026-12-31 复核意见完成两项阻断返修，留下未提交工作树；未 commit/push。真实 `anaphase` + 真实 `tentacle` + 真实 `Tuck` + 真实 PTY `tentacle-operator` 的 Critical 审批闭环通过；`up` 打印的 operator 命令现为可复制直接执行的 shell-quoted 绝对路径；工具执行后 journal 写失败返回 HTTP 500 且保留 `executed=true` / 工具结果 / `journal_error`。五个只读仓均 clean 且在基线；`git status --short` 仅 `anaphase-helix` 预期文件。

本轮返修复核通过后，剩余路线仍是 `3b` 真实审计/模型后端与最终默认切换；当前未替用户选择 Cellrix 下一短单。

## 接口与契约

- `POST /v1/chat` 遇到 Tentacle Critical pending：SSE 与普通请求均返回 HTTP **428** JSON；`status="approval_pending"`、`pending=true`、`done=false`、`success=false`、`error/reason="approval_pending"`；`approval` 对象与顶层字段含 `request_id/tool/expires_at_ms/action_fingerprint/critical_reason/operator_hint/resume`，不含 handle。
- `POST /v1/approvals/resume`：请求体只允许 `{"request_id": "<req_...>"}`（额外字段、空值、控制字符 → 400 `bad_request`）；用进程内存 registry 的原 tool/原参数/原身份/原 handle 重发单条工具调用，不调用 LLM/FlowModus/Mind，不重规划、不追加其他工具。
  - 200：`status=tool_completed` 或 `tool_failed`，`resumed=true,executed=true,pending=false`；工具失败带 `error="tool_failed"`。
  - 428：再次 pending（同 request_id/tool 绑定保留）。
  - 403：`tentacle_approval_denied` / `tentacle_execution_frozen`；503：`tentacle_approval_unavailable` / `tentacle_security_state_unavailable`；502：`tentacle_approval_protocol_error`；404：`approval_continuation_unknown`；409：`approval_continuation_consumed` / in-flight / not-resumable。
  - 500：`approval_resume_journal_failed`。执行前 `begin_resume_journal` 失败为 `executed=false`；**工具已执行后**收尾 journal 失败为 `executed=true`、`success=false`、`ok=false`、`error="approval_resume_journal_failed"`，保留 `result` 工具结果与 `journal_error`，绝不返回 200/success=true。
- 运行环境：`ANAPHASE_TENTACLE_SECURITY_STATE_DIR`、`ANAPHASE_TENTACLE_OPERATOR_COMMAND`、`HELIX_CRITICAL_POLICY`。`up` 创建 0700 `security-state` 并传 Tentacle `--security-state-dir`；operator 二进制按 `HELIX_TENTACLE_OPERATOR` > `tentacle_bin` 同目录 `tentacle-operator` 解析，校验存在且可执行，生成 shell-quoted 绝对路径命令，打印并注入 Anaphase 的 operator hint；缺失/不可执行分别 fail-closed 为 `tentacle_operator_missing` / `tentacle_operator_not_executable`。`HELIX_CRITICAL_POLICY` 非空时原样透传 `--critical-policy`；Unix socket 路径 ≥104 字节 fail-closed（`tentacle_security_state_socket_path_too_long`）；停机不删除 security-state。
- 覆盖边界（不得误读）：
  - 本卡只在 `--runtime foundation` 上暴露 428 pending / `/v1/approvals/resume`；默认 legacy runtime 与 `up` 默认启动不会出现 428。
  - 续接只执行 **单条**待批工具调用：原周期仍停在 `ApprovalPending`；续接创建的新周期只有该工具调用与 `approval_resumed` 记录，没有最终回答/整计划自动恢复。
  - 本地 HITL/Tuck gate 仍在 Tentacle 调用前；handle 只在进程内存与显式续接 metadata 中；不自动恢复多步计划、不自动重试/批准、不改只读五仓与安全总账。

## 关键实现位置

| 位置 | 内容 |
|---|---|
| `src/adapters/tentacle.rs:136,148,192,217,335,435` | `APPROVAL_HANDLE_METADATA`、redacted `ApprovalHandle`、`ApprovalPending`、7 类具名 `TentacleExecutionError`、严格 `map_rpc_status_typed`、仅显式 handle 的 `execute_tool_classified` |
| `src/runtime/approval.rs:44,54,277,387,488` | `operator_command`（显式可执行文件 + shell quoting）、env hint、公开 `ApprovalPresentation`、仅内存 `PendingInvocation`/`ApprovalRegistry`、单飞 `ResumeOutcome`、`resume_pending` 独立续接 journal、`finalize_resume_success` 返回 `journal_error` |
| `src/runtime/main_path.rs:229` | controlled 主路径处理 `ApprovalPending`：记录 pending 事件/ledger/checkpoint 后停住，不执行后续步骤/LLM |
| `src/foundation_entry.rs:474,549` | `http_approval_resume` 与纯响应映射 `approval_resume_response`；428 pending、500 后置 journal 失败均在此收口 |
| `src/main.rs:574` | 注册 `/v1/approvals/resume` 路由 |
| `src/bin/up.rs:74,523,558,575` | `HELIX_TENTACLE_OPERATOR` 解析、可执行校验、绝对路径命令、security-state 目录、socket 路径预算、`HELIX_CRITICAL_POLICY` 透传 |
| `src/kernel/state.rs:26,213,222,645,667,669`、`src/kernel/engine.rs:196,219`、`src/kernel/journal.rs:235,247,307,320`、`src/ledger/mod.rs:60,71` | `JobStatus::ApprovalPending`、pending/resumed 事件与 ledger/journal 记录（无 handle） |
| `tests/up_tool_catalog_e2e.rs:862,2576,2763` | 打印绝对路径命令断言、真实 Critical fixture、真实 PTY operator（不注入 PATH）、完整审批 E2E |
| `tests/up_fail_closed.rs:261` | 缺失 operator binary 的具名 fail-closed 负例 |

## 本轮返修证据

1. **operator 命令可直接执行**
   - 本机 `command -v tentacle-operator` 为空（`NOT_IN_PATH`），实际二进制在 `helix-tentacle/target/debug/tentacle-operator`。
   - `up` 成功场景日志打印完整绝对路径，例如：
     `/Users/jason/Developer/Jasonmilk/helix-tentacle/target/debug/tentacle-operator --security-state-dir /tmp/au-3ctty-ae3835695a/state/security-state`
   - `RealOperatorPty` 已移除对 PATH 的注入；真实 PTY 直接执行上述打印命令并通过 `frozen=false` / `pending=0` 检查。critical E2E 的 pending `operator_hint` 同样断言为运行稳定的完整绝对路径命令并实际启动操作者。
   - `up_fail_closed` 新增缺失 operator 负例通过：exit 2，日志含 `tentacle_operator_missing` / `fail-closed`，未打印 `stack up` / `Critical 审批终端`。
2. **执行后 journal 失败不伪装成功**
   - `src/runtime/approval_tests.rs:430`：构造续接 journal 后把 writer 换成只读 journal，执行收尾真实触发 `journal opened read-only`，断言 `finalize_resume_success` 返回 `Some(journal_error)`。
   - `src/foundation_entry.rs:672`：`ResumeOutcome::Executed { journal_error: Some(...) }` 经 `approval_resume_response` 返回 **HTTP 500**，`success=false`、`ok=false`、`status/error="approval_resume_journal_failed"`，同时保留 `executed=true`、`result.ok=true`、工具结果 data 与 `journal_error`；无 journal_error 的 Executed 仍为 HTTP 200 / `success=true`。
3. **策略透传**
   - `src/bin/up.rs` 新增 `critical_policy_env_is_passed_through_verbatim`，覆盖非空路径原样追加 `--critical-policy`（含空格路径）。

## 真实进程 E2E 与操作者 PTY 证据

命令（`PATH` 加 rust 工具链后，在 `anaphase-helix`）：

`cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1 --nocapture > /tmp/up_e2e_rework_final.log 2>&1`

结果：**exit 0，13 passed；0 failed；2 filtered**（新增真实 Critical 审批 + 既有 12 个真实启动/回归场景全绿），日志 `/tmp/up_e2e_rework_final.log`。关键输出：

```
test up_3c_sigterm_drain_timeout_is_named_exit_3_and_still_cleans_stack ... ok
critical_approval_e2e ok: alpha=req_3f27cca8969e830e beta_denied=req_c604ddbd772a425d gamma_frozen=req_ebafc27204f3536b delta_expired=req_7a14e4dcb1971721 epsilon_restart=req_617e2a80133cde2d zeta_tentacle_restart=req_30a16d7319bf62b8 side_effect="alpha\n"
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 32.99s
```

E2E 断言覆盖：首次 `/v1/chat` 428 且副作用文件不存在；真实 PTY 显示审批卡并 `approve`；非法/换参/换工具/空 request_id 续接 400 且无副作用；精确续接 200 且副作用恰为 `alpha\n` 一次，LLM 请求数不增加；重复续接 409；`deny` 403 `approval_denied_by_operator`；`freeze` 403 `tentacle_execution_frozen`（unfreeze 后恢复）；TTL 过期 403 `approval_expired`；Anaphase 重启后旧 id 404 `approval_continuation_unknown`；Tentacle 重启后旧 pending 403 `approval_invalidated_restart`；普通 `numbers` 仍返回 `The answer is 14.`；HTTP 响应/journal/events/整个运行目录树扫描无 `apv_` 与 `x-tentacle-approval-handle`。

## Handle 扫描

- `/tmp/up_e2e_rework_final.log`：`grep -c 'apv_'` = **0**，`grep -c 'x-tentacle-approval-handle'` = **0**。
- `git grep 'apv_' -- src tests`：仅 `src/adapters/tentacle.rs` 脱敏/格式校验及测试负向断言；无真实 handle 值、无日志输出。
- `git grep 'x-tentacle-approval-handle' -- src tests`：仅 `src/adapters/tentacle.rs` 常量与测试负向断言。
- 真实 E2E 额外运行时扫描：`find_needle_in_tree(&events_dir, "apv_")` 与 `find_needle_in_tree(&dir, "apv_")` 均空；所有 HTTP 响应与 journal 文本断言不含 `apv_`/header；操作者输出断言不含 `apv_`。

## 回归与门禁

| 命令 | 结果 |
|---|---|
| `cargo test --lib` | exit 0，**398 passed; 0 failed; 0 ignored** |
| `cargo test --bin up` | exit 0，**15 passed** |
| `cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1 --nocapture` | exit 0，**13 passed**；0 failed；2 filtered |
| `cargo test --test up_tool_catalog_e2e` | exit 0，2 passed；13 ignored |
| `cargo test --test up_fail_closed` | exit 0，**6 passed** |
| `cargo test --test tentacle_caller_key` | exit 0，6 passed |
| `cargo test --test security_gate` | exit 0，15 passed |
| `cargo test --test tuck_gate` | exit 0，3 passed |
| `cargo test --test execution_gate` | exit 0，3 passed |
| `cargo test --test replay_guard` | exit 0，7 passed |
| `cargo test --test approval_outcome` | exit 0，8 passed |
| `cargo test --test foundation_main_path` | exit 0，5 passed；1 ignored |
| `cargo test --test foundation_main_path -- --ignored --test-threads=1` | exit 0，1 passed |
| `cargo test --test tentacle_caller_key_e2e -- --ignored --test-threads=1` | exit 0，1 passed |
| `cargo check --all-targets` | exit 0（仅既有 warnings） |
| `python3 ci/check_line_budget.py --root .` | **PASS**，exit 0 |
| `git diff --check` | exit 0 |

行预算登记：为 `src/foundation_entry.rs` 按实测更新 signed seed 602 -> 669；`src/bin/up.rs` bounded split allowance 517 -> 593（实测 NOCL 1356 - 基线 545 - fix 218 = 593）；`src/runtime/approval.rs` 按默认 rustfmt 后实测更新 seed 530 -> 537；均在 `ci/baseline.toml` 留下本卡原因与实测值；checker PASS。

## 未验证 / 边界

- 按既有工程债，`cargo test --all-targets` 仍未全量重跑；本卡运行了 `cargo check --all-targets` 与上表相关回归。`ci/check_guards.py` 的最终树运行见下方“最终门禁补充”；未切默认 runtime，未提交/推送。
- 未做远程操作者/CIBA/TOTP/Passkey、网络审批 API、OS 沙箱/trust-layer policy 改动；未自动批准或自动续接；续接不完成原周期/整计划。
- `ApprovalRegistry` pending/consumed 内存项暂未加 TTL 清理（后续可按 `expires_at_ms` 清理或设上限）。
- 只读五仓状态：`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind a58b5b7`、`Cellrix 567e416`、`FlowModus 94d5f22`，均 0 dirty。

## 最终门禁补充

`python3 ci/check_guards.py` 最终工作树执行 **exit 0**：13 guard(s) verified，906s（over declared 240s budget 的既有 WARN，不是失败）；日志 `/tmp/check_guards_rework_final.log`。每个声明的 mutation 均能使具名测试变红，撤销 mutation 后全部测试绿。

## 最终 `git status --short`

```
 M ci/baseline.toml
 M ci/pits.toml
 M src/adapters/tentacle.rs
 M src/bin/up.rs
 M src/foundation_entry.rs
 M src/kernel/engine.rs
 M src/kernel/journal.rs
 M src/kernel/mod.rs
 M src/kernel/state.rs
 M src/ledger/mod.rs
 M src/main.rs
 M src/pipeline/mod.rs
 M src/run_cycle/reflection.rs
 M src/runtime/action.rs
 M src/runtime/main_path.rs
 M src/runtime/mod.rs
 M tests/up_fail_closed.rs
 M tests/up_tool_catalog_e2e.rs
?? src/adapters/tentacle_approval_tests.rs
?? src/runtime/approval.rs
?? src/runtime/approval_tests.rs
```
