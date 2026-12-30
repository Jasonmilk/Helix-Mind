# Default-switch-2 交付证据卡：`up` 真实工具目录与 fail-closed 就绪（2026-12-30）

- 状态：**代码/本地测试/证据完成，停在本地工作树等待验收**；未 commit/push/merge。仅改 `anaphase-helix`（基线 HEAD `48e3e0bf83bc`，当前 dirty）；只读五仓 `helix-tentacle@7c94999f8b38`、`Tuck@b2389ce4ce64`、`helix-mind@a47402bf5150`、`Cellrix@567e416448fe`、`FlowModus@94d5f22fb3d4` 均 clean。
- 范围：`up`（含非交互/脚本模式）一键拉起真实 Tentacle/Tuck/Anaphase 前必须先用真实 caller key 探活 `ListManifests` 工具目录并认证 Tuck gate，缺/空/错 key、Tuck 401、目录探测失败全部具名 fail-closed，不再以匿名连接、静态假目录或 Tentacle 缺失 Noop 宣称就绪。未做默认 runtime 切换、Critical 审批/续接、governance/SIGTERM、真实 LLM/审计；未改 config DATA-ONLY、安全总账或只读仓。

## 1. 实现与关键行号

- `src/bin/up.rs:65` `HELIX_UP_STATE_DIR` / `CALLER_KEYS_TABLE_FILE`；`:168` `fail_closed()` 打印 `[✗] ...` 与 `fail-closed：未宣称工具链就绪。` 后退出 2；`:181` `resolve_up_state_dir()`（显式空=错；未设=`$HOME/.helix/up`）；`:200` `ensure_protected_dir()`（要求 0700，过宽直接具名失败不静默修复）。
- 凭据供给：`:241` `generate_ephemeral_caller_key()`（每轮 `anaphase-up.<64hex>`，仅内存并写入 up 进程 env 供子进程继承，不落明文文件）；`:248` `read_operator_caller_key()`（复用 `TentacleCallerCredential::from_env()` 校验缺/空/非法/双源冲突/文件权限过宽）；`:271` `write_caller_keys_table()` 仅以 0600 写 `service`、`key_id`、`principal`、`key_sha256`、`allowed_scopes=["manifest:read","execute"]` 到 `tentacle-caller-keys.json`，无明文；`:318` `provision_tentacle_caller_auth()` 统一供给两者。`:495` Tentacle 启动参数新增 `--caller-keys <hash表>`（无 secret 参数）。
- 真实预检：`:336` `probe_tool_catalog()` 用同一凭据构造生产 `GrpcTentacleAdapter` 调真实 `ListManifests`，0 工具或错误均具名失败（如 `tool_catalog_probe_failed: Unauthenticated: INVALID_TOKEN...`），成功才继续并打印真实工具目录（实测 8 个，含 `numbers`）；`:353` `probe_tuck_gate()` 走真实 `gate_url` + `HttpSecurityGate::with_token` + `GateCheck`，`AuthFailure`→`tuck_gate_auth_failed`、`GateUnavailable`→`tuck_gate_unavailable`，认证通过但策略 `reject` 接受为已认证（预检输出 `预检判定: reject`）。`:472`/`:506`/`:555` 依次接线；`:682` 只有全部通过才打印 `启动前检查通过` 与 `== stack up ... ==`。
- 身份拒绝在主路径显形：`src/identity_prompt.rs:22` `IdentityAssembly.tentacle_auth_failure`，`:94` 仅 `Unauthenticated:`/`PermissionDenied:` 置位且保留原 `degraded: tentacle_tools_unavailable: ...`；`src/foundation_entry.rs:265` 在 **parent 校验（保持零副作用）之后、Tuck/Mind/LLM/audit/tool 之前** 提前返回 503 `tentacle_unavailable: tentacle_caller_key_rejected: ...`。普通不可达仍按具名 degraded 暴露，不冒充已认证。
- 行预算（未手改生成 ratchet）：`ci/baseline.toml` 更新 seed `identity_prompt` 224→232、`foundation_entry` 339→344、`src/` cap 92→105、`up.rs` cap 40→218 并追加 `[[split_window]] src/bin/up.rs allowance=127 due=2027-06-30`（实测 890 NOCL = base 545 + fix 218 + bounded 127；`k_id` 用既有 `K16-M16,SD-01`）。

## 2. 测试读数（命令与 exit code 见 `evidence/default-switch-2/commands-and-exit-codes.txt`）

| 项 | 命令 | 结果（均为最终代码） | 日志 |
|---|---|---|---|
| 新 fail-closed 回归 | `cargo test --test up_fail_closed -- --nocapture` | **exit 0，5 passed**（空 key、非法 key、双源冲突、operator key 文件 0644、状态目录 0755 均 exit 2、无 `stack up`、无 secret 输出/状态写入） | `up-fail-closed.log` |
| 新真实 E2E（5 场景，全真实二进制） | `cargo test --test up_tool_catalog_e2e -- --ignored --nocapture --test-threads=1` | **exit 0，5 passed，4.46s**：① operator key 成功：真实 `up`+Tentacle+Tuck+Anaphase `/v1/chat`，模型请求含 `tool numbers`，执行 `numbers` 后回复 `The answer is 14.`，Tuck audit 有 `decision:"pass"`；② 临时 key 成功：整棵临时目录+up 输出无 `"anaphase-up."` 明文、hash 表无 secret；③ 错 key：Tentacle 目录探测处 exit 2 `tool_catalog_probe_failed`+`Unauthenticated`，Tuck/Anaphase 未起、LLM/audit 0；④ Tuck gate 错 token：`tuck_gate_auth_failed` exit 2、无 `stack up`/`启动前检查通过`/`Anaphase 就绪`，Tentacle/Tuck 被杀且端口关闭、LLM/audit 0；⑤ 真实栈 `/v1/chat` 错 caller key：503 `foundation_unavailable`，detail 含 `tentacle_caller_key_rejected` 与 `Unauthenticated`，事件 0、LLM/audit/Tuck audit 行数不增、Tentacle 日志无 `execute tool=`、secret 与 `Bearer ` 扫描干净 | `up-tool-catalog-e2e.log` |
| 既有相关回归 | `cargo test --test tentacle_caller_key` / `security_gate` / `tuck_gate` / `execution_gate` / `replay_guard` | 全部 **exit 0**：6 / 15 / 3 / 3 / 7 passed | `regression-*.log`、`regressions-exit-codes.txt` |
| 既有真实 E2E | `tentacle_caller_key_e2e --ignored`；`foundation_main_path foundation_http_chat_real_tentacle_caller_key_and_real_tuck_gate --ignored` | 均 **exit 0**：1 passed（0.13s）/ 1 passed（0.98s） | `regression-tentacle-caller-key-e2e.log`、`regression-foundation-real-e2e.log` |
| 既有 mock 回归 | `cargo test --test foundation_main_path -- --nocapture` | **exit 0，5 passed / 1 ignored**（27.18s） | `regression-foundation-main-path-mock.log` |
| 格式/空白/行预算 | `rustfmt --check` 新测试；`git diff --check`；`python3 ci/check_line_budget.py --root .` | **全部 exit 0**；`PASS ratchet held`，仅既有过期 waiver/长行 advisory | `rustfmt-check.log`、`git-diff-check.log`、`line-budget.log` |

过程纠正（如实记录）：最初把 identity 探针移到 parent 校验之前，导致既有 `foundation_main_path` 两个“非法 parent 零副作用”断言各多 1 次 `ListManifests` 调用而红；随后把探针放回 parent 校验之后、Tuck/Mind/LLM/audit 之前，既保持 503 早期拒绝，又恢复零副作用，全部回归复跑绿后才出本卡。另外本环境对 `up` 进程组 `SIGTERM` 不生效，新 E2E 清理改用 `SIGKILL` 进程组。

## 3. 红队自查

- **匿名/假目录/Noop**：Tentacle 仅以服务端 hash 表鉴权，`up` 无匿名开关；缺 Tentacle 二进制直接具名失败 exit 2，不走离线 Noop；工具目录每次都经真实 `ListManifests` 探测，0 工具/错误即杀 Tentacle 退出 2，不写静态假目录。
- **凭据最小暴露**：生成的临时 key 仅存在于内存与 up 进程 env；落盘仅 `tentacle-caller-keys.json`（0600、仅 SHA-256 hash、无 secret），无明文 key 文件；操作者提供 key 时双源/空/格式/文件权限（0644 拒绝）均具名失败；状态目录要求 0700（0755 拒绝），不静默修复。
- **失败关闭顺序**：错 key 在 Tentacle 探测处即退出 2；Tuck 401 在预检处退出 2 并杀掉已起 Tentacle/Tuck；`/v1/chat` 错 key 在 parent 校验后立即 503，不进入 Tuck/Mind/LLM/audit/工具执行（E2E 断言事件/LLM/audit/Tuck audit 计数不增、Tentacle 无 `execute tool=`）。
- **secret 扫描**：成功与失败 E2E 均扫描 up/Tentacle/Tuck/Anaphase 输出、临时目录、hash 表、audit 文件，secret 与 `Bearer ` 命中 0；`up` 错误输出不 echo key。
- **未触碰**：live/真实凭据、安全总账 `SECURITY-DEBTS`、只读五仓、默认 runtime 均未动。

## 4. 改动与最终状态

`git diff --stat`（已跟踪 4 文件，**399 insertions(+), 33 deletions(-)**）：`ci/baseline.toml` +19/-9；`src/bin/up.rs` +357/-19；`src/foundation_entry.rs` +10/-4；`src/identity_prompt.rs` +13/-1。未跟踪 2 文件：`tests/up_fail_closed.rs`（256 行）、`tests/up_tool_catalog_e2e.rs`（1371 行）。精确分文件读数见 `evidence/default-switch-2/git-diff-stat.txt`。

最终 `git status --short`：`M ci/baseline.toml`、`M src/bin/up.rs`、`M src/foundation_entry.rs`、`M src/identity_prompt.rs`、`?? tests/up_fail_closed.rs`、`?? tests/up_tool_catalog_e2e.rs`（原样见 `git-status-short.txt`）。

## 5. 未验证项 / 环境边界（如实声明）

1. 全量 `cargo test --all-targets` 未跑；已跑绿上表 10 个相关目标（含真实 E2E 与 `foundation_main_path` 全部 mock/real）。
2. 默认 `legacy` runtime 下 `/v1/chat` 错 key 的早期 503 未单独实测——真实 E2E 显式 `ANAPHASE_RUNTIME=foundation`，默认 runtime 切换属本单明确不做。
3. `up` 未新增 SIGTERM 优雅清理（governance/SIGTERM 属本单明确不做）；新 E2E 用进程组 SIGKILL 清理。
4. 新 E2E 成功场景会顺带拉起本机现存 `cellrix-cli` WebUI（随机 `WEB_PORT`），随进程组一并清理；未做任何外部浏览器打开。
5. 真实 E2E 使用本地临时生成合成凭据与临时二进制/目录，未触碰 live/生产凭据；只读五仓未改。
