# Default-switch-3a 交付证据卡：凭据暴露收边、空表早期 503、ADR 指针与非空真实 Mind 记忆（2026-12-30）

- 状态：**代码/本地测试/证据完成，停在本地工作树等待验收**；未 commit/push/merge。仅改 `anaphase-helix`（HEAD `90677c0`，6 个已跟踪文件 dirty，无新增未跟踪文件）；只读五仓 `helix-tentacle@7c94999`、`Tuck@b2389ce`、`helix-mind@ff55274`、`Cellrix@567e416`、`FlowModus@94d5f22` 均 clean。未改安全总账，未碰 live/真实凭据。
- 范围：完成 handoff A1（caller-key 只给实际 Anaphase，其他子进程不继承）、A2（Tentacle 空密钥表 `GATE_AUTH_UNAVAILABLE` 归入认证失败并早期 503 零副作用）、A3（ADR-0011/0012 顶部 superseding 说明）、B（真实 Helix-Mind 非空记忆经真实 Anaphase `/v1/chat` 进入响应、journal 与模型提示上下文）。未做 3b 真实审计/模型，未做默认 runtime 切换、governance/SIGTERM、Critical 审批。

## 1. 实现与关键行号

- **A1 凭据收边**（`src/bin/up.rs`）：`:69-70` 新增受保护文件名 `anaphase-caller-credential` / `anaphase-launcher.sh`；`:273` `write_protected_file()`（成功后校验 group/other 不可访问）；`:330` `write_anaphase_launcher()`（`ensure_protected_dir` 要求状态目录 0700，凭据 0600、启动器 0700；启动器自己 `cat` 凭据导出 `ANAPHASE_TENTACLE_CALLER_KEY` 并 `unset ANAPHASE_TENTACLE_CALLER_KEY_FILE` 后 `exec` Anaphase）；`:355` `without_caller_key_env()`；`:371` `provision_tentacle_caller_auth()` 返回不透明 `CallerAuthProvision`（仅 `table_path` 与内存 `raw`，无 Debug），并在任何子进程启动前 `remove_var` 清掉 `up` 自身的两个 caller-key 变量；`:391` `probe_tool_catalog()` 改用 `from_value(raw)` 探测。Tentacle `:558`、Tuck `:596`、Mind `:657`、FlowModus `:692`、Anaphase 直接路径 `:740`、Cellrix WebUI `--exec` `:772`、菜单 cockpit `:852` 均显式清除两变量；Anaphase 三条路径（直接/`cellrix-cli serve --exec`/菜单 `run --exec`）改经启动器。`:629` 启动器/明文凭据只在 Tentacle `ListManifests` 与 Tuck gate 两个预检都通过后（5a-bis）才写，失败预检不留明文凭据。`:463` 新增 `HELIX_CELLRIX_CLI` 路径覆盖（与既有 `HELIX_MIND_BIN` 等一致，供 ops/测试包装器审计 Cellrix 子进程环境）。
- **A2 空表分类**（`src/identity_prompt.rs:45-49`）：`is_tentacle_auth_rejection()` 精确匹配 `Unauthenticated:`、`PermissionDenied:` 或 `Unavailable: GATE_AUTH_UNAVAILABLE` 前缀；`:99` 使用点保持 `IdentityAssembly.tentacle_auth_failure` 既有语义，`src/foundation_entry.rs:267` 原有 parent 校验后、Tuck/Mind/LLM/audit/tool 前返回 503 `tentacle_unavailable: tentacle_caller_key_rejected: ...` 的路径未改。普通 `Unavailable: transport error` 和小写前缀不误伤。
- **A3 ADR**：`docs/decisions/ADR-0011-bootstrap-up.md`、`docs/decisions/ADR-0012-up-usability-guide.md` 顶部各加一段“历史/已被取代说明（2026-12-30）”并标注状态为历史正文；正文未改写（各 `+3/-1` 行）。
- **行预算**：`ci/baseline.toml` 更新 `src/identity_prompt.rs` seed `232 → 245`、`src/bin/up.rs` split allowance `127 → 197`（实测 960 NOCL = base 545 + fix cap 218 + bounded 197）；`python3 ci/check_line_budget.py --root .` exit 0 `PASS ratchet held`。
- **测试**（`tests/up_tool_catalog_e2e.rs`，现 2078 行）：`:1458` 新增真实空表 503 零副作用 E2E；`:1643` `write_env_audit_wrapper()` 环境审计包装器；`:1662` `write_real_mind_config()` 真实 Mind 最小配置；`:1702/:1708/:1712` 两个 ignored 真实 Mind + env 审计 E2E（direct env 与 `_FILE` 两种来源）；`:1061` 生成 key 测试改名并强化为只允许受保护凭据文件含明文；新增 `impl Drop for UpRun` 兜底杀进程组。

## 2. 最终测试读数（命令与 exit code 见 `evidence/default-switch-3a/commands-and-exit-codes.txt`）

| 项 | 命令 | 结果（最终工作树） | 日志 |
|---|---|---|---|
| 全部真实 `up_tool_catalog_e2e` | `cargo test --test up_tool_catalog_e2e -- --ignored --nocapture --test-threads=1` | **exit 0，8 passed，0 failed，10.98s** | `up-tool-catalog-e2e.log` |
| 新 fail-closed 回归 | `cargo test --test up_fail_closed` | **exit 0，5 passed** | `up-fail-closed.log` |
| identity 分类器单测 | `cargo test --lib identity_prompt::tests` | **exit 0，4 passed**（含空表正例与普通 Unavailable 负例） | `identity-prompt-unit.log` |
| 既有相关回归 | `tentacle_caller_key` / `security_gate` / `tuck_gate` / `execution_gate` / `replay_guard` / `tentacle_caller_key_e2e --ignored` | 全部 **exit 0**：6 / 15 / 3 / 3 / 7 / 1 passed | `regression-*.log` |
| 既有主路径 | `foundation_main_path`（mock） / `--ignored`（real） | mock **exit 0，5 passed / 1 ignored（47.57s）**；real **exit 0，1 passed / 5 filtered（0.98s）** | `regression-foundation-*.log` |
| 空白/行预算/格式 | `git diff --check`；`python3 ci/check_line_budget.py --root .`；`rustfmt --check tests/up_tool_catalog_e2e.rs` | 均 **exit 0**；`PASS ratchet held`（仅既有 343 长行/过期 waiver advisory） | `git-diff-check.log`、`line-budget.log`、`rustfmt-check-e2e.log` |

`src/bin/up.rs` 与 `src/identity_prompt.rs` 全文件 `rustfmt --check` 在基线 HEAD 本身即 exit 1（既有样式漂移，基线日志 `rustfmt-check-up-baseline.log` / `rustfmt-check-identity-baseline.log`）；本次未整体重排无关历史行，新增测试文件改动所在 `tests/up_tool_catalog_e2e.rs` 的 rustfmt 检查 exit 0。

## 3. A/B 四项验收证据

### A1：caller-key 只给实际 Anaphase，其他子进程不继承

- 真实综合 E2E（direct env 与 `_FILE` 两种来源，均真实 `up` + 真实 Tentacle/Tuck/Mind/FlowModus/Cellrix/Anaphase）用包装器围绕真实 Tuck/Mind/FlowModus/Cellrix 记录 `ANAPHASE_TENTACLE_CALLER_KEY` / `_FILE` 是否出现，不记录值；两轮都断言四个子进程均为 `key_unset` + `file_unset`，日志输出：`child_env_captures=tuck,mind,flowmodus,cellrix:key_unset,file_unset cellrix_web_state=connected`（`up-tool-catalog-e2e.log`）。
- 反证 Anaphase 路径没有被破坏：直接 Anaphase 经启动器拿到 key，真实调用真实 Tentacle/Tuck 工具返回 `The answer is 14.`；Cellrix WebUI `/state` 非 `UNREACHABLE`，且 `ps` 观察到同一进程组内 `target/debug/anaphase --mode stdio` 子进程仍存活（`tests/up_tool_catalog_e2e.rs:1998-2023`）。
- 明文边界：生成 key 场景断言只有 0600 `anaphase-caller-credential` 允许明文；状态目录 0700、凭据 0600、启动器 0700；启动器不含 secret；hash 表仅 SHA-256；临时目录、日志、事件、输出与 `Bearer ` 扫描均无 secret 泄漏（生成 key 测试 `up_real_stack_generated_caller_key_success_only_protected_credential_on_disk` 通过）。`_FILE` 场景允许的明文仅受保护凭据与测试自己创建在 0700 目录下的 0600 运营商输入 key。
- 说明（设计变化，非弱化）：为满足“其他子进程不继承明文 + 不把 secret 放命令行”，默认临时 key 由“仅内存”改为“内存 + 0600 受保护凭据文件（仅 Anaphase 启动器读取）”，这是 handoff 明确允许的受保护文件方案；旧测试断言改为只允许该受保护凭据文件，其他位置仍必须零明文，并追加权限与 hash 断言。

### A2：空密钥表早期 503 且零副作用

- `foundation_chat_empty_tentacle_caller_table_returns_503_without_side_effects`（真实 Tentacle 空表、真实 Tuck/Anaphase，本地合成 Mind/LLM/FlowModus/audit）：`/v1/chat` **503**，`error=foundation_unavailable`，detail 同时含 `tentacle_caller_key_rejected` 与 `GATE_AUTH_UNAVAILABLE`；事件目录 0 文件；LLM 请求数不变；安全 audit 请求数不变；Tuck audit 链条数不变；Tentacle 日志无 `execute tool=`；secret/`Bearer ` 扫描干净（断言见 `tests/up_tool_catalog_e2e.rs:1577-1635`）。
- 分类器单测 4 passed：空表前缀为真，`Unavailable: transport error` 与小写前缀为假（`src/identity_prompt.rs:286-295`）。

### A3：ADR superseding 指针

- 两份 ADR 顶部均新增明确历史说明并指向 default-switch-2 fail-closed 与 default-switch-3a 凭据收边；历史正文未改。

### B：真实 Helix-Mind 非空记忆进入真实 Anaphase 主路径

- 两轮（direct env / `_FILE`）均启动真实 `helix-mind-cli`（临时配置、独立数据目录与随机端口），由真实 `GrpcMindAdapter::remember_node(content, 2, &[])` 写入唯一 `switch3amemory<uuid>` 标记节点，再用真实 `query(marker, false)` 断言返回该 node id 与含 marker 的 content（`tests/up_tool_catalog_e2e.rs:1916-1935`）。
- 随后向真实 Anaphase `/v1/chat` 发含 marker 的消息；断言响应 `success=true`、`memory_node_ids` 含真实 node id、`memory.nodes >= 1`、真实 journal 中 `memory_observed` 行的 `data.kernel.event.observation.node_ids` 含同一 node id，且本地合成 LLM 收到的请求 body 同时含 marker 与 node id（`tests/up_tool_catalog_e2e.rs:1940-1992`）。
- 最终日志原始 evidence：
  - direct：`node_id=f4804353-9c4e-42b5-a7e9-b8c3ff263e4c`，`memory_node_ids=[String("f4804353-9c4e-42b5-a7e9-b8c3ff263e4c")]`，`journal_observed_node_ids=[String("f4804353-9c4e-42b5-a7e9-b8c3ff263e4c")]`。
  - file：`node_id=a3eed89f-cb0a-4712-9705-55acb9d1e7de`，`memory_node_ids=[String("a3eed89f-cb0a-4712-9705-55acb9d1e7de")]`，`journal_observed_node_ids=[String("a3eed89f-cb0a-4712-9705-55acb9d1e7de")]`。
  - 注：direct 轮两次重跑 node id 不同（每次新建随机数据目录/uuid），以上为本卡引用的最终 `up-tool-catalog-e2e.log` 读数。
- 全程未改 `helix-mind` 或任何只读仓；LLM/安全 audit 仅为本地合成契约替身（handoff 允许，3b 不在本卡）。

## 4. 红队自查 / 残余风险

- **secret 不进命令行/日志/仓库**：启动器路径与 `--caller-keys` 参数均非 secret；secret 仅在 0600 凭据文件、Anaphase 进程环境与运行期内存；E2E 对临时目录全树、up 输出、Tentacle 日志、hash 表、启动器做 secret 与 `Bearer ` 扫描均 0 命中。
- **失败不留明文凭据**：错误 caller key、Tuck gate 认证失败两个既有 fail-closed E2E 仍通过，凭据/启动器只在两项预检成功后写；写失败会杀已起子进程并具名退出。
- **文件残留边界**：受保护的 0600 凭据文件与 0700 启动器在 `up` 退出后仍留在状态目录（下次运行覆盖）；同用户/root 可读属于平台权限边界，与 handoff 允许的“受保护文件”口径一致，未加入退出清理。
- **不误伤普通 Unavailable**：分类器只认精确前缀，单测覆盖负例；早期 503 只在认证失败集合中触发，普通不可达仍走具名 degraded。
- **未触碰**：只读五仓、安全总账、live/真实凭据、默认 runtime、SIGTERM/governance、Critical 审批均未动。

## 5. 最终改动与未验证项

`git diff --stat`（6 个已跟踪文件，**908 insertions(+), 96 deletions(-)**）：`ci/baseline.toml`、`docs/decisions/ADR-0011-bootstrap-up.md`、`docs/decisions/ADR-0012-up-usability-guide.md`、`src/bin/up.rs`、`src/identity_prompt.rs`、`tests/up_tool_catalog_e2e.rs`。最终 `git status --short` 仅这 6 个 `M`（原样见 `evidence/default-switch-3a/git-status-short.txt`），无未跟踪文件。

未验证项（如实声明）：
1. 全量 `cargo test --all-targets` 未跑（已知本机约 50 分钟工程债，本卡不做测试重构）；已跑绿上表 11 类相关目标（含 8 个真实 E2E 与 `foundation_main_path` mock/real）。
2. 3b 真实审计/真实模型后端未接入也未宣称完成；本次 LLM/安全 audit 是本地合成契约替身。
3. 默认 `legacy` runtime 的 `/v1/chat` 未单独重测；E2E 显式走 `foundation` runtime（默认切换不在本卡）。
4. 菜单 cockpit 的 `run --mode stdio --exec` 交互路径未用真实 TTY 手动驱动；其启动器/环境清理与 WebUI `serve --mode stdio --exec` 共用 `without_caller_key_env` 与同一 launcher 代码，WebUI 路径已由真实 E2E 验证。
5. `src/bin/up.rs`、`src/identity_prompt.rs` 全文件 rustfmt 在基线即不通过；本卡只保证新增/改动测试文件 `tests/up_tool_catalog_e2e.rs` 的 rustfmt 检查通过，未重排历史无关代码。
6. 调试过程中曾因测试固定占位 Tentacle 端口 9 与残留进程组冲突导致假失败；已改为随机空闲端口、给 `UpRun` 加 `Drop` 杀进程组，并清理本次测试自己启动的残留组（未误杀用户既有进程）；最终无 `target/debug/up` / `anaphase-up-e2e` 残留进程。
