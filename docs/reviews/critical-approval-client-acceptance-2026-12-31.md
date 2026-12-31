# Critical 审批客户端接线验收：Tentacle AllowedOnce 待批、显式续接与 up 操作者命令（2026-12-31）

- **状态**：`ACCEPTED_AND_MERGED`（lead 独立验收并合入；**仅 Foundation runtime**；未切默认 runtime，未部署、未 push）
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **合入**：`anaphase-helix rs@1a45052`（21 files，+5337 / −2245；基线 `780ca8c`；含新增 `src/runtime/approval.rs`、`src/runtime/approval_tests.rs`、`src/adapters/tentacle_approval_tests.rs`）。只读五仓未改且 clean：`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind a58b5b7`（本记录提交前）、`Cellrix 567e416`、`FlowModus 94d5f22`。
- **审查范围**：Tentacle gRPC 具名分类与严格 challenge 解析、handle 仅内存与显式 metadata、`/v1/chat` 428 pending、`POST /v1/approvals/resume` 单条工具续接、kernel pending/resumed 记录、`up` 的 0700 security-state 目录与 operator 命令、策略透传与 fail-closed 负例。

## 独立验收（lead 复跑）

1. **库单测**：`cargo test --lib` → **exit 0，398 passed（27.49s）**。[日志](assets/critical-approval-client-2026-12-31/lead-independent-rerun/lead-crit2-lib.log)
2. **`up` 单测**：`cargo test --bin up` → **exit 0，15 passed（0.11s）**（含 operator 绝对路径/引号、策略透传、停机退出码等）。[日志](assets/critical-approval-client-2026-12-31/lead-independent-rerun/lead-crit2-up-bin.log)
3. **真实进程 E2E**：`cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1 --nocapture` → **exit 0，13 passed（31.59s）**（真实 Anaphase/Tentacle/Tuck/真实 PTY operator；Critical 批准、拒绝、freeze、TTL、Anaphase/Tentacle 重启、重复续接与普通工具回归）。[日志](assets/critical-approval-client-2026-12-31/lead-independent-rerun/lead-crit2-e2e-ignored.log)
4. **非 ignored 进程测试**：`cargo test --test up_tool_catalog_e2e` → **exit 0，2 passed / 13 ignored（1.16s）**。[日志](assets/critical-approval-client-2026-12-31/lead-independent-rerun/lead-crit2-e2e-nonignored.log)
5. **失败关闭负例**：`cargo test --test up_fail_closed` → **exit 0，6 passed**；新增缺失 operator binary 的 `tentacle_operator_missing` / fail-closed 负例。[日志](assets/critical-approval-client-2026-12-31/lead-independent-rerun/lead-crit2-up-fail-closed.log)
6. **相关回归**：`tentacle_caller_key` 6、`security_gate` 15、`tuck_gate` 3、`execution_gate` 3、`replay_guard` 7、`approval_outcome` 8、`foundation_main_path` non-ignored 5 passed / 1 ignored、real 1、`tentacle_caller_key_e2e` real 1，全部 exit 0。[日志目录](assets/critical-approval-client-2026-12-31/lead-independent-rerun/)
7. **编译与静态门**：`cargo check --all-targets` exit 0（仅既有 warnings）；`python3 ci/check_line_budget.py --root .` PASS；`git diff --check` exit 0；三个新增源码/测试文件 `rustfmt --check` exit 0。[行预算日志](assets/critical-approval-client-2026-12-31/lead-independent-rerun/lead-crit2-line-budget.log)
8. **handle 扫描**：lead 独立 E2E 日志中 `apv_` = 0、`x-tentacle-approval-handle` = 0；E2E 自身还扫描 HTTP 响应、journal、session events 与运行目录树，均无 handle。helper 字段已不含 handle。
9. **Guard**：db-agent 在最终工作树运行 `python3 ci/check_guards.py` → exit 0，13 guards verified（906s；仅 240s 预算 WARN），日志见 [db-evidence/check_guards_rework_final.log](assets/critical-approval-client-2026-12-31/db-evidence/check_guards_rework_final.log)。lead 未重复 906s 全量运行，但独立核对 13 个 mutation anchor 仍全部唯一（[核对日志](assets/critical-approval-client-2026-12-31/lead-independent-rerun/lead-crit2-guards-anchors.log)），相关测试全部通过。

## 关键实现核对

1. **阻断返修 1：operator 命令可直接执行**：`operator_command` 现在同时 shell-quote 可执行文件与 security-state 目录；`up` 按 `HELIX_TENTACLE_OPERATOR` > `tentacle_bin` 同目录 `tentacle-operator` 解析，转绝对路径、校验 regular file 与可执行位，缺失/不可执行分别 `tentacle_operator_missing` / `tentacle_operator_not_executable` fail-closed；完整命令写入 Anaphase 的 operator hint。真实 PTY helper 已移除 PATH 注入，实际执行 `up` 输出的绝对路径命令（lead E2E 日志确认）。缺失 binary 真实 up 负例通过。
2. **阻断返修 2：执行后 journal 失败不再伪装成功**：`approval_resume_response` 在 `ResumeOutcome::Executed` 且 `journal_error` 存在时返回 **HTTP 500**、`success=false`、`ok=false`、`status/error="approval_resume_journal_failed"`，保留 `executed=true`、工具结果与 `journal_error`；无 journal_error 的已执行结果仍为 200/success。新增真实只读 journal 收尾失败测试 + HTTP 映射单测。
3. **协议/安全边界**：adapter 将 `APPROVAL_PENDING/DENIED/FROZEN/UNAVAILABLE/SECURITY_STATE_UNAVAILABLE` 及坏 challenge 分为具名结果；`ApprovalHandle` 不序列化且 Debug/Display 脱敏，只在显式续接 metadata 传递；registry 仅进程内存、按 request_id 单飞、consume 后不可重放；`/v1/chat` 428 payload 仅含公开 challenge 字段与 operator hint；`/v1/approvals/resume` 只接受 request_id，重发原 tool/原参数/原身份/原 handle，不调用 LLM/FlowModus/Mind、不重规划；本地 HITL/Tuck gate 仍按原路径在首次 Tentacle 调用前执行。重启后的旧续接为 404/403 fail-closed。
4. **`up` 集成**：security-state 目录 0700 持久，socket 路径 ≥104 字节 fail-closed，`HELIX_CRITICAL_POLICY` 非空原样透传，停机不删除审批/freeze 状态；真实 PTY 操作者可连接并由人工 `approve`/`deny`/`freeze`，不新增自动批准或网络审批入口。
5. **范围核对**：未改 `helix-tentacle`/`Tuck`/`Cellrix`/`FlowModus`/`helix-mind`；只读五仓 clean；未修改安全总账（本轮验收后由 lead 更新）；未切默认 runtime。

## 非阻断边界 / 后续项

- **仅 Foundation**：本卡只在 `--runtime foundation` 暴露 428 pending 与 `/v1/approvals/resume`；默认 legacy 与 `up` 默认启动不会出现 428。证据卡已明确写明。最终默认切换前需确认是否/何时切到 Foundation。
- **单条工具续接**：续接只执行那一条待批工具调用；原周期仍停在 `ApprovalPending`，续接创建的新周期没有最终回答/整计划恢复，`done=false`。这是本卡明确范围；若要整任务自动继续，需另立短单。
- **Cellrix 用户面**：Cellrix 当前没有 428/approval 处理，真实用户仍需要 operator TTY + 显式调用 resume API；若要在 WebUI 完成操作，需另开 Cellrix 展示/续接卡（本轮未改只读 Cellrix）。
- **`ApprovalRegistry`**：pending/consumed 仅内存、无 TTL 清理/上限；重启即失效是安全设计，但长期运行多次 Critical 请求可能积累内存，后续可按 `expires_at_ms` 清理。
- **ADR/合同文档**：新增公开 HTTP 契约（428 / `/v1/approvals/resume`）未新增/更新 ADR；按仓库“改接口先写/改 ADR”的约束，建议在最终默认切换前补 ADR 或更新 `ADR-0057` 的 approval 段。
- **其他历史边界**：`/v1/health` 每次触发 Tuck 探针并写审计且无缓存/限流（3c 小债，未在本卡处理）；`ci/check_guards.py` 906s 超 240s 预算仅告警；本轮包含大范围 rustfmt 重排，diff 审查面较大；全量 `cargo test --all-targets` 未跑（既存工程债，最终切默认前必补）；3b 真实模型/审计仍未接入。

**结论**：Critical 审批客户端的核心安全不变量（handle 不落盘、显式续接、TTY 操作者唯一批准、本地有效门、失败关闭）和两个返修阻断项均通过独立验收并合入 `anaphase-helix rs@1a45052`。未发现新的认证绕过、handle 泄露或自动批准路径。当前只在 Foundation 模式可用，整计划恢复与 Cellrix 用户面为后续工作；3b 仍待真实后端/凭据。

## 证据归档

- [db-agent 交付报告](assets/critical-approval-client-2026-12-31/REPORT-critical-approval-client-2026-12-31.md)、[计划](assets/critical-approval-client-2026-12-31/PLAN-critical-approval-client-2026-12-31.md)
- [db-agent 关键日志](assets/critical-approval-client-2026-12-31/db-evidence/)（真实 E2E、最终 guard）
- [lead 独立复跑日志](assets/critical-approval-client-2026-12-31/lead-independent-rerun/)

## 后续补记（2026-12-31，up 审批用户面验收时）

- 全量 `cargo test --all-targets` 发现：本提交把 `ActionPort` 改为 `execute_tool_classified` 后，`tests/foundation_ownership_guard.rs` 仍断言旧方法名 `execute_tool_with_labels`，导致该 guard 测试失败。该失败在本验收时因未跑全量 all-targets 而未被发现。lead 已按新调用名更新断言（保留“必须经 Tentacle 分类调用携带 trace/identity/bloom”的语义）并在 `anaphase-helix cbc7d2b` 验证 `foundation_ownership_guard` 3 passed；该修复尚未 push。详见 [up 审批用户面验收](up-approval-ui-acceptance-2026-12-31.md)。
