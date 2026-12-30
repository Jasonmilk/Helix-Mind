# 默认切换封口 2 验收：Anaphase `up` 一键拉起与真实工具目录（2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（2026-12-30；仅 **Anaphase 侧 `up` / 工具目录**；默认 runtime 仍为 legacy，旧内核未归档；未部署、未 push）
- **Accountable 确认（2026-12-30）**：Accountable 明确回复“同意验收!”；本验收获得确认，工程验收依据仍为 lead 独立复测与证据。
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **合入**：`anaphase-helix rs@90677c0`（6 files，+2026 / −33；4 个已跟踪文件 + 2 个新测试），基线 `48e3e0b`。只读五仓未改且 clean：`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind a47402b`（本验收记录提交前）、`Cellrix 567e416`、`FlowModus 94d5f22`。
- **范围核对**：仅 `anaphase-helix`；只改 `src/bin/up.rs`、`src/identity_prompt.rs`、`src/foundation_entry.rs`、`ci/baseline.toml` 与两个新测试；未改 Tuck/Tentacle/Cellrix；未做默认 runtime 切换、Critical 审批/续接、真实 LLM/审计、非空 Mind 记忆、governance/SIGTERM；未碰 live/真实凭据。目标卡见 [default-switch-2 目标卡](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-default-switch-2-up-tool-catalog-2026-12-30.md)。

## 独立验收

1. **全量回归（lead 独立复跑）**：`cargo test --all-targets` → **exit 0，65 套件，646 passed / 0 failed / 18 ignored**。[日志](assets/default-switch-2-2026-12-30/lead-independent-rerun/lead-ds2-all-targets.log)
2. **新 fail-closed 专项**：`cargo test --test up_fail_closed -- --nocapture` → **exit 0，5 passed（0.38s）**：显式空 key、非法格式、双源冲突、operator key 文件 0644、状态目录 0755 均 exit 2，无 `stack up`、无 secret 输出/状态写入。[日志](assets/default-switch-2-2026-12-30/lead-independent-rerun/lead-ds2-up-fail-closed.log)
3. **新真实 E2E**：`cargo test --test up_tool_catalog_e2e -- --ignored --nocapture --test-threads=1` → **exit 0，5 passed（5.96s）**。测试使用真实 `up`、真实 Tentacle（`--caller-keys`）、真实 Tuck gate、真实 Anaphase `/v1/chat`；仅 Mind/LLM/FlowModus/安全审计为本地合成契约替身。覆盖：operator key 成功且模型 identity 含真实 `tool numbers`、执行 `numbers` 回复 `The answer is 14.`；无 operator key 时每轮临时 key 成功且磁盘/输出无 `anaphase-up.` 明文；错 key 在 Tentacle 目录探测处 exit 2，未启动 Tuck/Anaphase、无 LLM/audit/Tuck/工具副作用；Tuck 错 token 在认证预检处 exit 2，无 `stack up`/就绪声明，Tentacle/Tuck 被杀且端口关闭；真实栈 `/v1/chat` 错 key 返回 503 `foundation_unavailable`，detail 含 `tentacle_caller_key_rejected` + `Unauthenticated`，事件/LLM/audit/Tuck audit 行数不增、Tentacle 无 `execute tool=`、secret/`Bearer ` 扫描干净。[日志](assets/default-switch-2-2026-12-30/lead-independent-rerun/lead-ds2-up-e2e.log)
4. **既有真实 E2E 回归**：`tentacle_caller_key_e2e --ignored` → **1 passed（0.20s）**；`foundation_main_path foundation_http_chat_real_tentacle_caller_key_and_real_tuck_gate --ignored` → **1 passed（1.12s）**。[日志 1](assets/default-switch-2-2026-12-30/lead-independent-rerun/lead-ds2-real-caller-key-e2e.log)、[日志 2](assets/default-switch-2-2026-12-30/lead-independent-rerun/lead-ds2-real-chat-e2e.log)
5. **静态门**：`git diff --check` exit 0；新测试 `rustfmt --check` exit 0；`python3 ci/check_line_budget.py --root .` exit 0（ratchet held；8 条既有 past-due waiver 警告，非本 slice 引入，`up.rs` 原有 CI-6 waiver 仍列出）。[行预算日志](assets/default-switch-2-2026-12-30/lead-independent-rerun/lead-ds2-line-budget.log)

## 代码抽验

1. **启动先验证、后宣称就绪**：`up` 在启动子进程前先解析/生成 caller key并写 0600 hash 表；启动 Tentacle 时传 `--caller-keys <hash表>`，用生产 `GrpcTentacleAdapter` + 同一凭据调真实 `ListManifests`，0 工具或错误即杀 Tentacle 并 exit 2；配置 Tuck 时启动/探测 Tuck，经真实 `HttpSecurityGate` + `GateCheck` 做认证预检，`AuthFailure`/`GateUnavailable` 即杀已启子进程并 exit 2；只有 Tentacle 鉴权成功、非空真实工具目录与 Tuck 认证都通过、Anaphase snapshot 就绪后才打印 `启动前检查通过` / `stack up`（`src/bin/up.rs:241` 起、`:318` 起、`:336` 起、`:353` 起、`:471` 起、`:506` 起、`:555` 起、`:682`、`:712`）。Tentacle 二进制缺失不再走 Noop，直接具名 fail-closed。
2. **凭据与状态保护**：无 operator key 来源时每轮 `getrandom` 32 字节生成 `anaphase-up.<64hex>`，仅在 up 进程内存/env；状态目录要求 0700（既有过宽不静默修复），hash 表 `tentacle-caller-keys.json` 重建为 0600，仅写入 `key_id`/`principal`/`key_sha256`/`allowed_scopes`，无明文 key。operator env/file 先经默认 `TentacleCallerCredential::from_env()` 校验，显式空值、非法格式、双源冲突、文件 0644 均 fail-closed，不 echo key。生成的 key 未以命令行参数传递、未写入文件（`src/bin/up.rs:181` 起、`:200` 起、`:241` 起、`:271` 起、`:318` 起）。
3. **`/v1/chat` 提前拒绝与顺序**：`identity_prompt` 仅把 `Unauthenticated:` / `PermissionDenied:` 记录为 `tentacle_auth_failure`；`foundation_entry` 在 **parent 校验之后、Tuck/Mind/LLM/audit/tool 之前** 返回 503 `tentacle_unavailable: tentacle_caller_key_rejected: ...`，并保留原有的非法 parent 零副作用顺序（`src/identity_prompt.rs:22`、`:93`；`src/foundation_entry.rs:229` 起、`:265` 起）。真实 E2E 证明错 key 无 period/LLM/audit/Tuck/工具副作用。
4. **Tuck gate 预检的口径**：预检只判认证：只要不是 `AuthFailure` / `GateUnavailable` 即接受，策略上的 `Reject` 也会接受为“认证通过”（报告中如实写明“预检判定: reject”）；实际工具调用仍由 Tuck gate 的完整策略判定。这是认证预检而非授权放行，未放宽任何 SD-01 门。
5. **测试迁移与边界**：新增测试未删弱既有断言；原 `up` 单元测试继续通过；全量回归和两个既有真实 E2E 独立通过。未改 `config` 的 DATA-ONLY、未新增依赖（`getrandom`/`sha2` 已是既有依赖）。

## 非阻断边界 / 后续注记

- **报告措辞需纠正**：交付卡写“缺 / 空 / 错 key……全部 fail-closed退出 2”，但按目标卡允许的设计，**完全没有 operator key 来源时 `up` 会生成每轮临时 key 并成功启动**，不是失败；真正 fail-closed 的是显式空值、非法格式、双源冲突、文件权限过宽、错 key、Tuck 认证失败、目录探测失败。验收以代码与测试为准。
- **服务端空 caller-key 表的早期拒绝边界**：Tentacle 空表返回 `Unavailable: GATE_AUTH_UNAVAILABLE`（`helix-tentacle` 的 gRPC auth guard），当前 `/v1/chat` 的 auth-failure 分类只识别 `Unauthenticated:` / `PermissionDenied:`。`up` 路径会在 Anaphase 启动前直接拒绝空表；但若 Anaphase **直接**连接到空表 Tentacle，identity 会把它当普通 degraded，可能在工具执行失败前仍进入 LLM/Tuck 流程。未发现工具执行或认证绕过（工具执行仍被 Tentacle 拒绝）；建议后续把 `Unavailable: GATE_AUTH_UNAVAILABLE` 纳入早期 503 分类并补一个有真实空表 Tentacle 的测试。
- **临时 key 的进程暴露面**：临时 key 放在 `up` 进程 env 中，被其所有子进程（Tuck/Mind/FlowModus/Cellrix CLI 等）继承，而不只是 Anaphase；这是本机同账户边界（见 SD-05 威胁模型）。后续可将 secret 仅注入 Anaphase 子进程以进一步最小化暴露。
- **文档与 ADR 同步**：`up` 从旧 ADR-0011/ADR-0012 的“Tentacle 缺失 fail-open/Noop”改为本 slice 的 fail-closed；旧 ADR 仍保留当时表述，建议补一条 superseding ADR 或更新说明。当前代码注释与交付证据已写明新语义。
- **测试覆盖边缘**：真实 E2E 覆盖 operator env 与无来源自动生成；operator `_FILE` 成功路径仅由代码/既有凭据单测覆盖，未单独做真实 E2E；未单独 E2E 覆盖“Tentacle 二进制缺失”路径（实现直接 exit 2）。`up` 在 Mind/FlowModus 启动后若 Anaphase 启动失败，清理只覆盖 Tentacle/Tuck（无 SIGTERM 治理）；属既有生命周期/后续治理范围。
- **行预算**：`src/bin/up.rs` 实测 890 NOCL（base 545 + fix cap 218 + bounded split window 127）；新增 `[[split_window]]` due `2027-06-30`，`src/` cap 92→105、`identity_prompt` 224→232、`foundation_entry` 339→344，均已登记在 `ci/baseline.toml`；既有 past-due waiver 警告不因本 slice 消失。作为可跟踪技术债，不阻塞本 slice。
- **未做**：Critical 审批/续接客户端集成（另单）；真实 LLM/安全审计后端；非空 Mind 记忆；governance/SIGTERM；默认 runtime 切换与旧内核归档；生产部署验证。真实 E2E 使用本地回环与合成凭据/Mind/LLM/FlowModus/audit 替身，未触碰 live/真实凭据。

**结论**：`up` 一键启动路径在真实 Tentacle/Tuck gate/Anaphase 下验收通过：先以真实 caller key 验证真实工具目录和 Tuck 认证，缺/空（显式）/错/非法 key、Tuck 401、目录探测失败均具名 fail-closed；`/v1/chat` 错 key 在 parent 校验后提前 503 且无副作用；未发现 secret 泄露或认证绕过。该结论不等于默认 runtime 已切换或生产已部署。

## 证据归档

- [db-agent 交付报告](assets/default-switch-2-2026-12-30/REPORT-default-switch-2-up-tool-catalog-2026-12-30.md)、[计划](assets/default-switch-2-2026-12-30/PLAN-default-switch-2-up-tool-catalog-2026-12-30.md)
- [db-agent 原始证据](assets/default-switch-2-2026-12-30/evidence/)（命令/exit code、红队、回归与真实 E2E 日志、git/行预算记录）
- [lead 独立复跑日志](assets/default-switch-2-2026-12-30/lead-independent-rerun/)
