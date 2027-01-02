# R4-A 执行报告：默认切换与部署收口（2027-01-02）

**状态**：R4-A 实现与专项验证完成，**待 lead 独立验收**；不签 R4 最终完成（R4-B 的全量门、旧内核归档/phyt-DNA 指针与最终验收未做）。三仓工作树均**未 commit / 未 push / 未 merge**，只读仓（helix-mind、FlowModus、helix-tentacle）clean。

**授权口径说明**：目标卡抬头仍写“Draft，待 Accountable 审查；未派发、未开工”，但 R4 预研记录 Accountable 已同意 Q1–Q6，且用户本轮直接下发预研 + R4-A 目标卡并指示“先制定计划，然后推进”。据此按 R4-A 开工批准执行；本报告如实记录该口径差异，最终验收仍归 lead/Accountable。

**基线**（均 clean 且 `HEAD == origin/rs`）：`Tuck e0ee673`、`anaphase-helix aba390d`、`helix-mind bfd1476`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`。

---

## 1. 改动范围与工作树

| 仓 | 改动 | 状态 |
|---|---|---|
| anaphase-helix | 默认 runtime/up/部署 preflight/测试/文档/ADR-0062 Draft/行预算登记/测试夹具 RAII | 20 个已跟踪文件修改 + 3 组新增（ADR-0062、`docs/deploy/`、`tests/r4a_preflight_real_process.rs`），未提交 |
| Cellrix | 仅 PTY 根因与 3 条测试：`transport/src/pty.rs`、`transport/tests/p3_pty_contracts.rs`、`cli/tests/cfg_marker_reaches_the_real_screen.rs` | 3 个文件修改，未提交；`pty_child_resets_ignored_signals.rs` 测试本身未改 |
| Tuck | 仅 `StrictRoute` redacted Debug、`strict_route_tier` 断言、README/README.zh-CN strict/access 说明、ADR-0010 补记 | 5 个文件修改，未提交；未改行为/配置/API/安全 gate |
| helix-mind / FlowModus / helix-tentacle | 只读，无改动 | clean |

证据中的 `repo-status.txt` 与 `diff-summary.txt` 为最终工作树快照。

---

## 2. anaphase-helix 实现结果

### 2.1 默认 runtime 与 legacy 显式 opt-in
- `src/foundation_entry.rs` / `src/main.rs`：`ANAPHASE_RUNTIME` / `--runtime` 缺省、空、`foundation`、`kernel` → **Foundation**；`legacy`/`old` → Legacy；未知值仍 exit 2。`runtime_info()` 声明 foundation 默认与 legacy 弃用/显式。显式 legacy、`--stdio`/`--mode stdio` 打印弃用提示并保留既有 legacy 行为；未归档旧内核。
- 显式 legacy 语义未加固；默认路径不会静默落入 legacy。

### 2.2 显式 binding 与共享 preflight
- `src/route_binding.rs`：代码层 `binding_plan` 默认 direct **保持不变**（R3 约定）。新增 `local_preflight` 供 Anaphase 启动与 `up` 共用：
  - 缺/空 `reasoning_route_binding` → 具名 `reasoning_route_binding_required`；
  - 显式 `direct` → `DirectCompat`，启动/部署打印开发/兼容告警后放行；
  - 显式 `tuck` → 本地非密钥校验（strict / upstreams / access 表 / gate auth）+ FlowModus contract 对账；
  - 未知值 → `route_binding_config_invalid`。
- Tuck 配置读取保持 secretless：逐行跳过含 `upstream_key` 的行；新增 access 表校验（`access_rules_path` 必填可读、非空 JSON 数组、`id`/`scope`/`capability` 非空且 `id` 唯一、`effect` 为 allow/deny；对象形态或 `default_action` 非 deny 拒绝；`access_observe_only == Some(false)`；数组编译默认 deny）与 `gate_auth_keys` 非空/结构/重复校验；错误信息不回显 key/hash/secret。
- `validate_tuck_local` 顺序：binding_plan → tuck_config → strict → upstreams → access → gate auth；FlowModus `/api/contract` 对账在 `preflight_inner`。

### 2.3 `up` 默认 Foundation WebUI/live-agent
- `src/bin/up.rs`：默认 WebUI 传输改为 Foundation（live-agent HTTP）；仅显式 `ANAPHASE_RUNTIME=legacy`/`old` 走 legacy stdio。默认先校验 live-agent 可执行（缺失/不可执行 exit 2，未写 state）。
- 新增 `FlowModusSpec` / `flowmodus_spec` / `start_flowmodus_for_preflight`；部署 preflight 在 state/凭据/子进程之前执行；tuck 绑定需要时按 chain 启动只读本地 FlowModus 做 contract 对账并清理；成功打印 `[ok] Foundation 部署 preflight 通过（tuck 绑定）`，direct 告警放行，显式 legacy 跳过 Foundation binding preflight 并打印弃用提示。多处分叉清理 FlowModus。
- 启动输出改为默认 Foundation/live-agent 文案，不再出现“opt-in”或“legacy 默认”。

### 2.4 文档、模板、ADR
- 新增 `docs/decisions/ADR-0062-default-runtime-and-deployment-binding.md`（**Draft**），并在 `docs/decisions/README.md` 索引登记为 Draft。
- 新增 `docs/deploy/tuck-production.toml.example`（仅 `REPLACE_WITH_*` 占位，无真实密钥/hash）、`docs/deploy/tuck-access-rules.example.json`（结构示例）、`docs/deploy/FOUNDATION-deployment.md`（默认行为、显式 binding、模板、preflight 时序与具名错误、验证顺序；注明 key/策略由操作者/Helix 提供，up/Anaphase 不生成不修改 live 配置）。
- 更新 `config.toml.example`（显式 `reasoning_route_binding = "direct"` 与注释化 tuck 生产示例）、`README.md` 快速开始/默认 runtime 说明、`docs/design/FOUNDATION-main-path-2026-12-30.md` 旧默认 legacy/opt-in 口径。
- 未修改本机 live 配置（`anaphase-helix/config.toml`、`Tuck/config.toml`、`~/.helix/*`）。

### 2.5 测试与行预算登记
- 既有默认启动配置夹具改为显式 binding（`cap_http_auth.rs`、`foundation_main_path.rs`、`foundation_real_flowmodus_tuck_e2e.rs`、`r3_route_binding.rs`、`r3_flowmodus_tuck_e2e.rs`、`up_fail_closed.rs`、`up_tool_catalog_e2e.rs` 多处）。
- `src/governance_tests.rs` 将 R3 新字段 `reasoning_route_binding`/`reasoning_allowed_supplier_ids` 加入 `NOT_A_PRECONDITION` 分类；`cargo test --lib` **401 passed, 0 failed**。
- 新增 `tests/r4a_preflight_real_process.rs`（真实编译二进制）：3 个测试通过，覆盖 13 个红案例 + explicit direct 警告到达 HTTP bind + `up` 默认 tuck strict=false 红。红案例全部 exit 2、HTTP 端口未开、bind-state 未写、FlowModus contract/route 调用增量 0、上游请求增量 0、无秘密/哈希泄漏（`db-evidence/red/*/summary.json`）。
- `tests/up_tool_catalog_e2e.rs`：默认成功场景改为断言默认 Foundation 且不再调用已移除的本地 safety audit（ADR-0060）；Chrome 测试改名/断言默认 Foundation WebUI/live-agent；显式 legacy 场景加 `ANAPHASE_RUNTIME=legacy` 与弃用断言；新增 `up_default_tuck_strict_production_real_stack_e2e`（不设 runtime，显式 tuck strict，真实 Tuck/Tentacle + live-agent，校验 FlowModus `/api/route`、journal `route_binding=tuck`、Tuck audit `route_tier=local` 与 `--verify-chain`）。
- 行预算（`ci/baseline.toml`，实测登记、不伪造）：`src/route_binding.rs` 375→776；`src/foundation_entry.rs` 871→875；`src/bin/up.rs` split_window 744→889（实测 1652，allowance = 1652−545−218）；`src/` split_window 3884→4300（实测 9197，= 9197−4792−105）。

---

## 3. Cellrix PTY 测试稳定化（仅授权最小范围）

- **根因**：`transport/src/pty.rs` 的 `forkpty` 子进程只重置信号 handler，未清空继承的 signal mask；当前执行环境父进程屏蔽 SIGINT/SIGQUIT/SIGTERM，导致子 shell 收不到 SIGINT。修复：handler 重置后增加 `sigemptyset` + `sigprocmask(SIG_SETMASK, empty, null)`，不改其他 PTY 语义。
- **时序**：`transport/tests/p3_pty_contracts.rs` 的 c1 shell 命令改为先 `trap ...; echo READY; sleep 30`，测试等待 READY（10s 有界）后再发 SIGINT，消除固定 100ms 竞态；control pane 也等待 READY 后做无信号负样本。
- `transport/tests/pty_child_resets_ignored_signals.rs` 测试本身未改，清 mask 后父进程屏蔽信号也能通过。
- **TUI 测试**：`cli/tests/cfg_marker_reaches_the_real_screen.rs` 改为等待坏配置标记/正常 footer 出现（有界 20s），成功用例等稳定帧后断言无 `[cfg:`；trace 文件唯一命名并清理；发信号后用持续 drain + `WNOHANG` 自声明 `waitpid` 的 `stop_and_reap` 收尸，避免 `Pane::wait_timeout` 在 TUI 输出缓冲满时卡在阻塞 `waitpid`。仅改测试，不改生产 TUI 行为。
- **重复结果（最终 5x 干净日志）**：
  - `cellrix_pty_5x.log`：`p3_pty_contracts` 5 tests 全过 ×5（共 25）+ `pty_child_resets_ignored_signals` 1 test 全过 ×5（共 5），合计 **30 passed, 0 failed**；
  - `cellrix_cfg_marker_5x.log`：`cfg_marker_reaches_the_real_screen` 2 tests 全过 ×5（约 1s/次），合计 **10 passed, 0 failed**。
  - 早期 3x 日志 `cellrix_pty.log` / `cellrix_cfg_marker.log` 保留作过程记录；完整 Cellrix workspace 全量留 R4-B。

---

## 4. Tuck 卫生（仅授权范围）

- `crates/tuck-gateway/src/state.rs`：`StrictRoute` 去掉 `Debug` derive，手写 `Debug` 将 `upstream_key` 输出为 `<redacted>`（保留 tier/base_url）。
- `crates/tuck-gateway/tests/strict_route_tier.rs`：Debug 断言含 `StrictRoute`、`<redacted>`、`tier: "a"`、不含 `key-a`；`cargo test -p tuck-gateway --features policy,redact,access,audit --test strict_route_tier` **8 passed**。
- `Tuck/README.md`、`Tuck/README.zh-CN.md` 补 strict route/access/gate_auth 部署说明（strict 空默认 upstream 放宽、`X-Route-Tier` 拒绝语义、access 数组/observe_only=false、gate_auth_keys 仅哈希、operators/Helix 不自动生成）；`docs/decisions/ADR-0010-strict-route-tier-upstream-binding.md` 追加 `## 6. 补记（2027-01-02，R4-A 文档对齐，不改决策）`，状态仍 Active；`config.example.toml` 未改。
- `cargo test -p tuck-core config::`：lib **26 passed, 0 failed**（301 filtered），两个集成测试二进制过滤后 0 tests。

---

## 5. R3 卫生 / 临时夹具与 `$TMPDIR` 清理

- **夹具 RAII**：
  - `tests/r3_support/mod.rs` 新增 `TempDir` drop guard 与 `temp_dir_guard`；`tests/r3_route_binding.rs`、`tests/r3_flowmodus_tuck_e2e.rs` 工作目录改用 guard；
  - `tests/up_tool_catalog_e2e.rs` 的 `temp_dir` 改为 `TempDir`（Deref/AsRef/Drop），`RealUpFixture` 持有 guard；
  - `tests/foundation_main_path.rs` 已为 `TempDir` RAII；
  - `tests/up_fail_closed.rs` 改为 `TempDir` guard（含 `/tmp/au-op-*` 与 `/tmp/au-leg-*` 直写路径）；
  - `tests/common/mod.rs`：`write_test_caller_keys_file` 返回 `TestCallerKeysFile` RAII guard，`spawn_real_tentacle` 返回 `TentacleChild`（Drop kill/wait 并删 key 文件）；`tests/plugin_live.rs` 本地 spawn 同步用 guard 包装；
  - `tests/r3_flowmodus_tuck_e2e.rs` 在复制 `anaphase-events` 前清理旧目录，避免持久 `R3_EVIDENCE_DIR` 重跑时合并旧事件导致 6 条 observation 的误失败。
- **`$TMPDIR` 清理前后计数**（`tmpdir-cleanup-before.txt` / `tmpdir-cleanup-after.txt`）：

| 前缀 | 清理前 | 删除 | 清理后 |
|---|---:|---:|---:|
| `tuck-d1-*`（卡面授权两类之一） | 2 | 2 | 0 |
| `anaphase-mainpath-*`（卡面授权两类之一） | 452 | 452 | 0 |
| `anaphase-r3-*`（R3/R4 测试夹具产物） | 195 | 195 | 0 |
| `/tmp/au-*`（up 测试夹具产物，均匹配 `au-<tag>-<10hex>`） | 64 | 64 | 0 |
| `anaphase-test-tentacle-keys-*`（common 测试 key 文件产物） | 32 | 32 | 0 |

- **残余观察**：`$TMPDIR/anaphase-up-fail-*` 有 257 个既有历史目录，**未删除**（不属于目标卡明确授权的两类历史清理对象）；`up_fail_closed` 夹具已改 RAII，复跑后不再新增（本次复跑后 `/tmp/au-*` 为 0）。见 `tmpdir-residual-observation.txt`。
- **R3 E2E 运行顺序**：`tests/r3_flowmodus_tuck_e2e.rs` **非 ignored**；运行前须构建带 `gateway,access,audit_chain` 的 Tuck（`cargo build -p tuck --features gateway,access,audit_chain`，本次已成功，产物 `Tuck/target/debug/tuck`）或设置 `R3_TUCK_BIN`；R4-B 全量门按此顺序执行。

---

## 6. 测试与验证读数

所有日志位于 `assets/r4a-default-switch-and-deployment-2027-01-02/db-evidence/logs/`。

| 范围 | 命令（摘要） | 结果 | 日志 |
|---|---|---|---|
| Anaphase lib | `cargo test --lib` | **401 passed, 0 failed** | `anaphase_lib.log` |
| CAP HTTP auth | `cargo test --test cap_http_auth` | **9 passed** | `anaphase_cap_http_auth.log` |
| Foundation main path | `cargo test --test foundation_main_path` | **17 passed, 3 ignored** | `anaphase_foundation_main_path.log` |
| R3 route binding | `cargo test --test r3_route_binding` | **23 passed** | `r3_route_binding.log` |
| R3 FlowModus/Tuck E2E | 先构建 Tuck；`R3_EVIDENCE_DIR=... cargo test --test r3_flowmodus_tuck_e2e` | **3 passed** | `anaphase_r3_flowmodus_tuck_e2e.log` |
| Foundation real E2E | `cargo test --test foundation_real_flowmodus_tuck_e2e` | **0 passed, 2 ignored**（REAL_* 外部环境未启用） | `anaphase_foundation_real_flowmodus_tuck_e2e.log` |
| R4-A 真实进程 preflight 矩阵 | `R4A_EVIDENCE_DIR=... cargo test --test r4a_preflight_real_process -- --nocapture` | **3 passed**；13 个红案例全部 exit 2 / 未绑 HTTP / 无 state / FlowModus 0 / 上游 0 / 无秘密泄漏；direct `exit_not_2=true port_open=true warning=true`；up 默认 tuck strict=false `exit=2 state_exists=false contract_delta=0 upstream_delta=0` | `anaphase_r4a_preflight_real_process.log`、`red/*/summary.json` |
| up 非 ignored | `cargo test --test up_tool_catalog_e2e` | **2 passed, 15 ignored** | `up_tool_catalog_nonignored.log` |
| up 默认成功真实栈 | `... up_real_stack_operator_caller_key_tool_catalog_and_numbers_success -- --ignored --exact` | **1 passed** | `anaphase_up_default_success_e2e.log` |
| up 默认 + tuck strict 真实栈 | `... up_default_tuck_strict_production_real_stack_e2e -- --ignored --exact` | **1 passed** | `anaphase_up_default_tuck_strict_e2e.log` |
| up 默认 WebUI + Chrome | `... up_default_webui_real_stack_and_chrome_approval_e2e -- --ignored --exact` | **1 passed** | `anaphase_up_default_chrome_e2e.log` |
| 显式 legacy 真实栈 | `ANAPHASE_RUNTIME=legacy ... up_real_stack_isolated_caller_key_env_and_real_mind_nonempty_memory -- --ignored --exact` | **1 passed** | `anaphase_up_explicit_legacy_e2e.log` |
| 3c 夹具复验 | `... up_3c_sigterm_noninteractive_hold_governed_clean_shutdown -- --ignored --exact` | **1 passed** | `up_3c_fixture_check.log` |
| up fail-closed | `cargo test --test up_fail_closed` | **12 passed** | `up_fail_closed.log` |
| Tuck strict route test | `TUCK_R3_CHAIN_DIR=... cargo test -p tuck-gateway --features policy,redact,access,audit --test strict_route_tier` | **8 passed** | `tuck_strict_route_tier.log` |
| Tuck core config | `cargo test -p tuck-core config::` | **26 passed**（lib），集成 0 filtered | `tuck_core_config.log` |
| Cellrix PTY 5x | `p3_pty_contracts` + `pty_child_resets_ignored_signals` ×5 | **30 passed, 0 failed** | `cellrix_pty_5x.log` |
| Cellrix cfg marker 5x | `cfg_marker_reaches_the_real_screen` ×5 | **10 passed, 0 failed** | `cellrix_cfg_marker_5x.log` |

**未跑/未签**：`foundation_real_flowmodus_tuck_e2e` 的 2 条 ignored 未跑；`up_tool_catalog_e2e` 的其余 ignored 未全量跑（仅上述 5 条目标 ignored 显式运行）；不跑全量门、不做旧内核归档、不做 R4 最终验收（留 R4-B）。

---

## 7. 静态门与敏感扫描

- `python3 ci/check_line_budget.py`：**exit 0**（`static_line_budget.log`；更新实测 seed/allowance 如上；含 461 条 >120 字符 advisory，不改变退出码）。
- `python3 ci/check_adr_refs.py`：**exit 0**，537 处引用可解析（`static_adr_refs.log`）。
- `rustfmt --edition 2021 --check tests/r4a_preflight_real_process.rs`：**exit 0**（`static_rustfmt_new_file.log`；未对既有源码全文件 rustfmt）。
- `git diff --check`：anaphase-helix / Tuck / Cellrix 全部 **exit 0**（`static_diff_check_*.log`）。
- 敏感扫描：对三仓 diff 新增行 + 未跟踪文件 + 证据文本扫描 PEM 私钥、常见 provider key 前缀、JWT 形态、非合成 gate_token 字面量：`files_scanned=33`、`added_lines_scanned=2706`、**hits=0**（`sensitive-scan.txt`）。

---

## 8. 技术自决与偏差留痕（改了什么 / 判据 / 读数）

1. **具名错误名取 `reasoning_route_binding_required`**：计划 P0.3 写简称 `route_binding_required`；实现采用字段全名 `reasoning_route_binding_required`，与配置字段和 R3 命名一致；真实进程 13 红案例中 missing/blank 均命中该具名错误。
2. **大写非法 gate key hash 的报错层级**：secretless Tuck parser 在进入 gate_auth 校验前先拒大写 hash，报 `tuck_config_malformed`（不泄露哈希值），未冒称 `tuck_gate_auth_key_invalid`；`invalid-gate-key-hash-malformed` 证据按实际 `tuck_config_malformed` 记录，空 `allowed_scopes` 案例报 `tuck_gate_auth_key_invalid`。
3. **行预算实测登记**：不修改 `ci/check_line_budget.py` 判据；按实测更新 `ci/baseline.toml` 的 seed/split_window 并写明算式与原因；重新运行 exit 0。
4. **夹具清理超出卡面两类历史对象**：mandated 两类严格按卡面只删 `tuck-d1-*`（2）与 `anaphase-mainpath-*`（452）；另发现并清除了本次 R3/R4 测试夹具产生的 `anaphase-r3-*`（195）、`/tmp/au-*`（64）、`anaphase-test-tentacle-keys-*`（32），均仅限精确合成前缀并先记录计数；257 个既有 `anaphase-up-fail-*` 未动并已登记残余。
5. **`up_tool_catalog_e2e` 本地 safety audit 断言更新**：原 ignored 默认成功测试仍断言本地 `HttpSafetyAudit` 被调用，与 ADR-0060（Foundation 唯一 Tuck gate，已移除本地 safety audit）冲突；改为断言 `audit_requests.is_empty()` 并保留 Tuck journal/gate 证据断言。
6. **R3 E2E 证据目录重跑**：`r3_flowmodus_tuck_e2e` 在持久 `R3_EVIDENCE_DIR` 重跑时复制旧 `anaphase-events` 导致 >3 条 observation；测试在复制前清理目标子目录，保证重复运行幂等（读数 3 passed）。
7. **Tuck 测试断言风格**：顺手将 `assert!(debug.contains("key-a") == false)` 改为 `assert!(!debug.contains("key-a"))`，仅为可读性，不改行为；复跑 8 passed。
8. **未改 `legacy` 旧语义/未改 Tuck 行为/未改 R2-C2 门/direct 代码默认值**：遵守停止线；`direct` 代码层默认与部署显式 binding 的差异由 `local_preflight`/`startup_preflight` 层实现。

---

## 9. 残余与 R4-B 未覆盖项

- R4-B：全量门（Anaphase all-targets、guards、ignored E2E、Tuck 全量、Cellrix 全 workspace）、旧 `run_cycle`/`pipeline` 归档与 phyt-DNA 指针/handoff、最终默认切换验收。
- `foundation_real_flowmodus_tuck_e2e` 的 2 条 ignored 仍为 ignored（需要 `REAL_*` 外部环境；本轮未调真实外部模型/API/key）。
- `up_tool_catalog_e2e` 其余 ignored 用例未全跑；`plugin_live.rs`/`tentacle_live*.rs` 的 ignored 真实集成测试仅编译通过（`cargo test --no-run` 覆盖），未运行。
- Tuck core 集成测试二进制在 `config::` 过滤下为 0 tests；lib config 26 passed。
- 257 个既有 `$TMPDIR/anaphase-up-fail-*` 目录仍在（未越权删）；夹具已 RAII。
- `Tuck/config.toml`、`anaphase-helix/config.toml`、`~/.helix/*` 均未改；无真实 secrets 写入工作树或证据。

---

## 10. 证据索引

- 计划（含末尾执行结果/偏差）：`PLAN-r4a-default-switch-and-deployment-2027-01-02.md`
- 证据目录：`assets/r4a-default-switch-and-deployment-2027-01-02/db-evidence/`
  - `summary.json`、`repo-status.txt`、`diff-summary.txt`
  - `logs/`：全部测试、静态门与构建日志
  - `red/*/summary.json`：13 个真实进程红案例摘要
  - `r3_flowmodus_tuck_e2e/`：R3 green/red 脱敏证据
  - `tmpdir-cleanup-before.txt` / `tmpdir-cleanup-after.txt` / `tmpdir-residual-observation.txt`
  - `sensitive-scan.txt`
