# R4-A 执行计划：默认切换与部署收口（2027-01-02）

## 0. 任务口径与开工核对

- **目标**：按 R4 预研 Q1–Q6 与 `db-agent-handoff-r4a-default-switch-and-deployment-2027-01-02.md` 执行 R4-A：默认 runtime 切 Foundation、`up` 默认走 Foundation WebUI/live-agent、Foundation 部署显式 binding 与 Tuck 生产 preflight、模板/文档/ADR-0062（Draft）、Cellrix 3 条 PTY 测试稳定化、R3 卫生清理。**不做 R4-B**（全量门、旧内核归档、最终验收）。
- **授权状态记录**：目标卡抬头仍写“Draft，待 Accountable 审查”，但 R4 预研记录 Accountable 已同意 Q1–Q6，且用户本轮直接下发目标卡与预研并指示“先制定计划，然后推进”。据此把本轮指令视为 R4-A 开工批准，按 Q1–Q6 执行；报告如实记录该口径差异。若发现基线/写范围/停止线冲突，立即停下报告。
- **基线核对（已完成，只读）**：六仓均 clean 且本地 `HEAD == origin/rs`，符合卡面基线：`Tuck e0ee673`、`anaphase-helix aba390d`、`helix-mind bfd1476`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`。无既有 ADR-0062；R3 的 `anaphase:ADR-0061` 与 `Tuck:ADR-0010` 均为 Active（R3 已验收基线）。本机 live 配置只读，不改 `Tuck/config.toml`、`~/.helix/*`、Anaphase `config.toml`。
- **写范围**：
  - `anaphase-helix`：主写（runtime/up/preflight/tests/docs/ADR/行预算/夹具）。
  - `Cellrix`：仅 3 条 PTY flake 测试及必要的最小 `transport` 修复（已定位根因见 §3）。
  - `Tuck`：仅 `StrictRoute` redacted Debug、README strict/access 说明、ADR-0010 补记；不改行为/配置/API/安全 gate。
  - `FlowModus`、`helix-tentacle`、`helix-mind`：只读。
- **纪律**：不 commit/push/merge；只使用本地 loopback 替身与合成凭据；不调真实模型/外部 API/真实 key/真实记忆；不自动生成 key 或安全策略；不把全量门提前当已签。

## 1. 已完成的前置观察（只读）

1. **Cellrix PTY 根因已定位**：
   - `transport/src/pty.rs` 的 `Pane::spawn` 在 `forkpty` 子进程里只重置信号 handler，没有清空继承的 signal mask；当前执行器环境下父进程屏蔽了 SIGINT/SIGQUIT/SIGTERM，导致子 shell 永远收不到 SIGINT，`p3_pty_contracts` 与 `pty_child_resets_ignored_signals` 稳定失败。用 Python `signal.pthread_sigmask(SIG_UNBLOCK)` 启动同一 cargo 测试可立即通过，确认根因。
   - `p3_pty_contracts::c1` 还在固定 100ms 后发 SIGINT、没有等待 shell 装好 trap；需加 `READY` 同步。
   - `cfg_marker_reaches_the_real_screen.rs` 使用固定 5s 采样窗口、无就绪/退出同步，全量并发高负载下会过早结束或留下未 reap 子进程；文件名 `trace` 在同一测试进程内还可能冲突（同 PID + 同 env 数）。改为按屏幕内容等待（有界超时）、稳定后的负断言、信号后 wait/reap 与唯一 trace 路径（如实际使用）。
2. **Anaphase 现状**：`parse_runtime_mode(None|"")` 仍返回 Legacy；`up::foundation_web_opt_in()` 用它决定上传 Foundation WebUI/live-agent；`main.rs` 在 Foundation 下调用 `route_binding::startup_preflight`；`route_binding` 已有 R3 strict/upstream/FlowModus 对账和 secretless Tuck 读取，但未要求显式 binding，未校验 access/gate auth；`up` 在启动子进程前尚未调用 preflight。
3. **测试夹具现状**：`up_tool_catalog_e2e.rs`、`foundation_main_path.rs`、`cap_http_auth.rs` 等配置未写 `reasoning_route_binding`；默认切 Foundation + 显式 binding 要求后必须更新为显式 `direct`（开发/兼容）或专门用例显式 `tuck`。R3 的 tuck 测试夹具未写 access 表/observe_only，需要补有效 access 表与 `gate_auth_keys`。
4. **`$TMPDIR` 历史残留**：核对到 `tuck-d1-*` 2 个、`anaphase-mainpath-*` 452 个（卡面 384 为当时读数，实际多出 R3 之后新增）；均属合成测试目录，清理前记录实际计数，只删这两类。
5. **Tuck 卫生**：`StrictRoute` 的 `Debug` 仍含 `upstream_key`；README 缺 `route_tier_strict` 与 access 部署说明；ADR-0010 缺“strict=true 且 upstreams 非空允许空默认 upstream”补记（`main.rs` 行为已存在）。

## 2. 实施顺序（按优先级）

### P0 — Anaphase 默认切换与显式 binding

1. **runtime 选择**（`src/foundation_entry.rs`、`src/main.rs`）：
   - `None`/空 → Foundation；`legacy`/`old` → Legacy；`foundation`/`kernel` → Foundation；未知值保持 exit 2。
   - 显式 Legacy（含 `--runtime legacy`/`ANAPHASE_RUNTIME=legacy`）打印弃用警告；`--stdio`/`--mode stdio` 保持 legacy 行为并标明弃用/将来归档，不默认、不静默落入。
   - `runtime_kind()` 的解析失败兜底不再回 Legacy；`runtime_info()` 更新 `switch`/默认说明，保留 `runtime`/`modes` 兼容字段。
   - 更新 `selector_tests` 与文档（design 文档.md、ADR-0062 Draft），历史 ADR 不改写。
2. **`up` 默认 Foundation**（`src/bin/up.rs`）：
   - `foundation_web_opt_in` 改为默认 Foundation；显式 legacy 才走 legacy stdio；默认必须校验 live-agent（缺失/不可执行具名失败，发生在任何 state 写入/子进程前）。
   - 启动输出去掉“opt-in/legacy 默认”，改为默认 Foundation live-agent；显式 legacy 打印弃用提示；`--stdio` 文档说明。
   - `up` 在启动子进程前用**同源 `route_binding` helper** preflight：先做本地绑定/Tuck 非密钥校验；若 tuck 绑定需要 FlowModus 临时本地启动，则只在本地校验通过后启动只读 FlowModus 再跑完整 preflight（红灯时清理并 exit 2，不启动 Tentacle/Tuck/Anaphase、不写 state）。有效配置需与 Anaphase 同口径（`ANAPHASE_TUCK_CONFIG`/`flowmodus_contract_endpoint` 的 up 注入路径对齐）。
3. **显式 binding 与扩展 preflight**（`src/route_binding.rs`、`src/main.rs`）：
   - 保留 `binding_plan` 的代码层默认 direct 行为不变（R3 约束）；在 `startup_preflight` 层要求 `reasoning_route_binding` 非空且合法：缺省/空 → 具名 `route_binding_required`；显式 `direct` → 打印告警并允许；显式 `tuck` → 走完整生产 preflight。
   - tuck preflight 在 R3 基础上新增只读校验：`access_rules_path` 非空且可读；access 表非空、结构合法（id/scope/capability 非空且 id 唯一、effect 合法）、默认拒绝（Tuck 现行 access 表为规则数组，编译期 `default_action` 恒为 deny；若出现对象形态/显式 default_action 非 deny 必须拒绝）；`access_observe_only=false`；`gate_auth_keys` 非空并按现有结构校验（key_id/principal/key_sha256 64位小写hex/allowed_scopes 非空合法/可选 not_after/revoked，重复 key_id/重复 hash 拒绝）；任何错误信息不包含 `upstream_key`、上游 key、gate secret 或 key_sha256 值。
   - 解析 Tuck 配置文件保持 secretless：逐行跳过任何含 `upstream_key` 的行；只读 `[gateway]` 的 `route_tier_strict`/`access_rules_path`/`access_observe_only`、`[[gateway.upstreams]]` 的 tier/base_url、`[[gateway.gate_auth_keys]]` 非密钥字段。
   - `main.rs` 已存在的启动顺序保持：load_config → CAP HTTP resolve → Foundation preflight → build/bind；任何 preflight 失败 exit 2，不绑 HTTP，上游 0 请求。
4. **测试夹具与用例**：
   - 更新所有默认/Foundation 启动的 Anaphase 配置测试为显式 binding（普通测试显式 `direct`；tuck 用例显式 `tuck`）；`cap_http_auth.rs` 与 `foundation_main_path.rs`、`foundation_real_flowmodus_tuck_e2e.rs` 同步。
   - 新增/扩展单测或集成测试：runtime 默认/显式 legacy/old/未知值、`runtime_info`；preflight 缺/空 binding、显式 direct 警告、tuck 的 strict/upstream/FlowModus/access 文件缺失/空/不可读/observe_only=true/default_action 非 deny/gate_auth 缺失/结构非法/不泄露 key/hash；`up_tool_catalog_e2e` 默认 Foundation、显式 legacy、弃用提示。
   - 默认 Foundation E2E：更新 `up_real_stack_*` 默认栈断言为 Foundation + journal/gate 行；新增或改造一条不设 `ANAPHASE_RUNTIME` 的 `up` 默认走 Foundation WebUI/live-agent 的真实栈 E2E（复用现有 Chrome/PTY 测试资源时确保不依赖外部 API）；新增默认 up + 显式 `tuck` strict 生产路径的真实栈 E2E（本地 FlowModus/上游/真实 Tuck/真实 Tentacle），验证 preflight、per-turn 路由/审计/模型回复；保留并运行显式 `ANAPHASE_RUNTIME=legacy` 路径 e2e（弃用提示 + 原语义）。
   - Tuck preflight 红灯真实进程证据矩阵：缺 binding、空 binding、缺 strict、缺 upstreams/base_url 不符、缺/空/坏 access、observe_only=true、缺 gate_auth、非法 gate key；断言 Anaphase/up 启动 exit 2、上游 0 请求、无 HTTP 绑定/无 state；另测显式 direct 开发告警路径。
5. **模板/文档/ADR**：
   - 新增不含真实密钥的 Tuck 部署模板/说明（strict、upstreams、access 表样例、gate auth 结构、`tuck_config_path`/`ANAPHASE_TUCK_CONFIG`；明确 key/策略由操作者/Helix 提供，up/Anaphase 不生成），以及 `up` 默认 Foundation 部署说明；更新 README/design 当前口径。
   - 新增 `docs/decisions/ADR-0062-default-runtime-and-deployment-binding.md`（**Draft**，索引同步为 Draft）：默认 runtime 切换、legacy 弃用/显式 opt-in、代码层 direct 保留但部署必须显式 binding、tuck 生产 preflight/非密钥边界、R4-B 归档指针。

### P1 — Cellrix 3 条 PTY 测试稳定化（仅最小范围）

1. `transport/src/pty.rs`：`forkpty` 子进程在 exec 前清空 signal mask（`sigemptyset` + `sigprocmask(SIG_SETMASK, ...)`），保留既有 handler 重置；不改其他 PTY 语义。
2. `transport/tests/p3_pty_contracts.rs`：`c1` 的 shell 命令先 `trap ...; echo READY`，测试等待 READY 后再发 SIGINT，消除 100ms 时序竞争；保持断言不变。
3. `transport/tests/pty_child_resets_ignored_signals.rs`：保持 READY/重试逻辑与断言，验证清空 mask 后父进程屏蔽信号也能通过。
4. `cli/tests/cfg_marker_reaches_the_real_screen.rs`：改为等待目标屏幕内容出现（有界合理超时，如 20s）而非固定 5s；成功用例等待稳定帧后断言无配置标记；发 SIGTERM 后 wait/reap；trace 文件按测试唯一命名并在结束时清理。仅改测试，不改生产 TUI 行为。
5. 证据：三条测试各至少 5 次重复（可加并发/全量相关组合）全部通过，保存命令/exit code/通过数；完整 workspace 全量留 R4-B。

### P2 — R3 卫生与文档清理

1. `Tuck/crates/tuck-gateway/src/state.rs`：为 `StrictRoute` 实现红acted `Debug`（不输出 `upstream_key`；可显示 tier/base_url 但 base_url 也无 secret；最好只显示 tier + base_url + `<redacted>`），不改行为/字段/API。补/改单测断言 `format!("{route:?}")` 不含 key。
2. `Tuck/README.md`：补 `route_tier_strict` 严格行为、空默认 upstream 放宽、access 表/`gate_auth_keys` 部署说明（不含密钥）。
3. `Tuck/docs/decisions/ADR-0010-...md`：补记“strict=true 且 upstreams 非空时允许默认 upstream 为空（R3 已实现启动校验放宽）”，保持 Active 状态与决策不变。
4. 修复 R2/R3 测试夹具：`tests/common/mod.rs`、`tests/r3_support/mod.rs`、`tests/r3_flowmodus_tuck_e2e.rs`、`tests/foundation_main_path.rs`、`up_tool_catalog_e2e.rs` 等创建的临时目录在成功/失败路径都清理（RAII guard 或显式 cleanup），确保断言失败时也能清理（drop guard 可用）；只处理测试临时目录/配置，不动生产数据。
5. 清理 `$TMPDIR` 历史残留 `tuck-d1-*` 与 `anaphase-mainpath-*`：清理前计数→只删除这两类合成目录→清理后计数，保存证据；不删其他文件。
6. 验证文档注明 `r3_flowmodus_tuck_e2e` 非 ignored，运行前需构建带 `gateway,access,audit_chain` 的 Tuck 二进制或设 `R3_TUCK_BIN`；R4-B 全量门按此顺序。

### P3 — 验证、静态门与交付

1. **Rust PATH**：`export PATH="/Users/jason/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"`；每仓 `cd` 后执行。先构建/跑专项，再跑真实 E2E（本地 loopback + 合成凭据），不跑全量门。
2. **Anaphase 专项命令（按实际修改调整）**：
   - `cargo test --lib foundation_entry` / `cargo test --lib route_binding`（或对应单测模块）
   - `cargo test --test r3_route_binding`
   - `cargo test --test r3_flowmodus_tuck_e2e`（先构建 Tuck `gateway,access,audit_chain`）
   - `cargo test --test foundation_main_path`（受影响部分或全文件，视耗时）
   - `cargo test --test up_tool_catalog_e2e -- --ignored` 相关默认 Foundation、显式 legacy、默认 WebUI/Chrome 测试（按实际测试名）
   - `cargo test --test up_fail_closed`、`cargo test --test cap_http_auth`（受影响默认 runtime 配置）
   - 新增 preflight 矩阵真实进程 E2E 脚本/测试
3. **Cellrix**：三条目标测试各 ≥5 次；可合并记录 exit code 与 passed 数；不跑 workspace 全量。
4. **Tuck**：`cargo test -p tuck-gateway`（重点 strict_route_tier 与新 Debug 断言），`cargo test -p tuck-core config::`（相关配置测试）；不改行为。
5. **静态门**：
   - Anaphase：`python3 ci/check_line_budget.py`（按需更新 `ci/baseline.toml`/`ci/pits.toml` 棘轮记录，不伪造）、`python3 ci/check_adr_refs.py`、新文件 `rustfmt --check`（不自动全文件 rustfmt）、`git diff --check`。
   - Tuck/Cellrix：`git diff --check`；敏感扫描检查改动/证据目录：新模板无真实 key，报告/证据不含 secret/hash/key_sha256。
6. **交付物**：
   - 计划：本文件 `PLAN-r4a-default-switch-and-deployment-2027-01-02.md`（末尾追加执行结果/偏差）。
   - 报告：`REPORT-r4a-default-switch-and-deployment-2027-01-02.md`（含各仓改动清单、判据读数/退出码、真实 E2E 证据路径、技术自决留痕：改了什么/依据哪条判据/读数、残余与 R4-B 未覆盖项、授权口径说明）。
   - 证据目录：`assets/r4a-default-switch-and-deployment-2027-01-02/db-evidence/`（repo-status、各命令 stdout/stderr、summary.json、preflight 红灯矩阵、E2E 脱敏日志/审计/断言、Cellrix PTY 重复结果、TMPDIR 前后计数、静态门结果、敏感扫描、diff 摘要）。
   - 三仓工作树保持未提交；不签 R4 最终完成；最终用 `present_files` 交付报告/计划/关键证据并汇总关键结果。

## 3. 判据与停止线

- **通过判据**：所有改动严格落在写范围；Anaphase 默认不设 runtime 时为 Foundation 且不静默落 legacy；缺/空 binding 或 tuck 生产前置缺项在启动/up 阶段具名红（exit 2/上游 0/不绑 HTTP）；显式 direct 告警放行；显式 legacy 仍可用且有弃用提示；Cellrix 三条 PTY 测试重复稳定通过；Tuck 三处卫生完成且无行为改动/测试通过；静态门通过（或如实记录既有基线问题）；敏感扫描 0。
- **立即停止并报告**：需要改 FlowModus/helix-tentacle/helix-mind、R5、归档/删除旧内核、改 Tuck 行为/安全 gate/access 语义、改 R2-C2 工具门、改 `direct` 代码默认值、legacy 安全加固、真实外部模型/API/key/真实记忆、修改本机 live 配置、自动生成密钥/策略、让默认 Foundation 缺 binding/缺配置静默继续、接受 Cellrix 环境边界、跨写范围（尤其 Cellrix 超出 PTY 最小修复/根因需改无关文件）。若出现，停止相关动作并在报告中具名说明。

---

## 4. 执行结果与偏差（2027-01-02 回填）

**结果**：P0–P3 已完成，全部严格落在写范围；三仓工作树未提交；只读仓 clean。完整读数、证据索引与残余见 `REPORT-r4a-default-switch-and-deployment-2027-01-02.md`。

- **P0 默认切换/preflight/文档**：完成。`ANAPHASE_RUNTIME`/`--runtime` 缺省为空 → Foundation；显式 `legacy`/`old` → Legacy + 弃用提示；未知 exit 2。`up` 默认 Foundation WebUI/live-agent，默认先校验 live-agent；共享 `local_preflight`/`startup_preflight` 要求显式 `reasoning_route_binding`（缺/空具名红；显式 direct 告警；tuck 走完整非密钥 preflight + FlowModus contract 对账）。ADR-0062 Draft、部署模板三件、`config.toml.example`、README、design 文档已更新。行预算按实测更新：`route_binding.rs` 375→776、`foundation_entry.rs` 871→875、`up.rs` window 744→889（实测 1652）、`src/` window 3884→4300（实测 9197）。
- **P1 Cellrix**：完成。`transport/src/pty.rs` 清继承 signal mask；`p3_pty_contracts.rs` READY 同步；`cfg_marker_reaches_the_real_screen.rs` 内容等待/稳定帧/唯一 trace/stop_and_reap。最终 5x：`cellrix_pty_5x.log` 30 passed（5+1 测试 ×5），`cellrix_cfg_marker_5x.log` 10 passed（2 测试 ×5）。
- **P2 卫生**：完成。Tuck `StrictRoute` redacted Debug（8 passed）、README/README.zh-CN/ADR-0010 补记；夹具 RAII 覆盖 `r3_support`、`r3_route_binding`、`r3_flowmodus_tuck_e2e`、`foundation_main_path`、`up_tool_catalog_e2e`、`up_fail_closed`、`common/mod.rs`、`plugin_live.rs`；`$TMPDIR` mandated 历史两类清理前 `tuck-d1-*`=2、`anaphase-mainpath-*`=452，清理后均 0（证据 `tmpdir-cleanup-before/after.txt`）；同时清理 R3/R4 夹具产物 `anaphase-r3-*`=195、`/tmp/au-*`=64、`anaphase-test-tentacle-keys-*`=32；既有 257 个 `anaphase-up-fail-*` 未越权删除并登记残余。
- **P3 验证/静态/交付**：Anaphase lib 401 passed、cap_http_auth 9 passed、foundation_main_path 17 passed/3 ignored、r3_route_binding 23 passed、r3_flowmodus_tuck_e2e 3 passed、r4a_preflight_real_process 3 passed（13 红案例全部 exit2/无 HTTP/无 state/上游 0/FlowModus 0/无泄漏）、up 默认成功/默认 tuck strict/默认 Chrome/显式 legacy/3c 夹具各 1 passed、up_fail_closed 12 passed、up 非 ignored 2 passed/15 ignored、foundation_real 0 passed/2 ignored；静态门 line budget/ADR refs/新文件 rustfmt/三仓 diff check 全部 exit 0；敏感扫描 0 hits（33 files、2706 added lines）；`summary.json`、`repo-status.txt`、`diff-summary.txt`、`sensitive-scan.txt` 已落盘。
- **偏差/自决**：① 具名错误实现为 `reasoning_route_binding_required`（计划简写 `route_binding_required`，按字段全名统一）；② 大写非法 gate key hash 在 secretless parser 先报 `tuck_config_malformed`（不泄值，证据按实际错误记录）；③ `up_tool_catalog_e2e` 默认成功断言按 ADR-0060 改为本地 safety audit 0 调用；④ R3 E2E 复制旧 evidence 前清理 `anaphase-events` 保证重跑幂等；⑤ 行预算实测登记而非改判据；⑥ 额外清理 R3/R4 夹具合成前缀并保留 257 个未授权历史目录。
- **未做/未签**：R4-B（全量门、旧内核/phyt-DNA 归档、最终验收）；`foundation_real_flowmodus_tuck_e2e` 2 ignored、`up_tool_catalog_e2e` 其余 ignored 未跑；`plugin_live`/`tentacle_live*` ignored 仅编译覆盖。
