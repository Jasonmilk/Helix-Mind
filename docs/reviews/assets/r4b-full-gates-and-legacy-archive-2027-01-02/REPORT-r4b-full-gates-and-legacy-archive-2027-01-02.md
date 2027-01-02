# R4-B 执行报告：最终全量门与 phyt-DNA 旧内核暂留（2027-01-02）

**状态**：**卡定最终全量门与本轮文档/指针改动已由 lead 自验通过；分仓本地提交，2027-01-02 经 Accountable 明确授权 push（“同意push!”）。** 另有 1 条卡定门之外的既有旧内核手动集成红，经 Accountable 2027-01-02 裁定接受为残余并继续（不修），详见 §4.1。签收范围仅 **R4-B 最终全量门 + phyt-DNA 旧内核暂留/指针登记**；**不签**旧内核物理删除、R5、默认切换（R4-A 已签）。

**执行与验收**：lead 按 Accountable 2027-01-02 授权自行执行、留证与自验，并写验收记录；分仓本地提交，**2027-01-02 经 Accountable 明确授权 push（“同意push!”）**。

**授权口径**：
- R4-A 已由 Accountable 验收并推送；R4-B 经 Accountable “同意!” 启动，按 R4-A 后新基线执行。
- 执行中 `ci/check_guards.py` 暴露 1 个既有失效锚点；Accountable 在范围问答中明确选择 **“允许仅修该 guard 锚点，继续 R4-B”**，见 R4-B 执行卡“R4-B 范围批准记录”节及本报告第 3 节。
- R4-B push 于 2027-01-02 获 Accountable 明确授权（“同意push!”）；按授权执行，推送结果记入路线。

**开工基线（2027-01-02 15:46:28 +0800，六仓 clean、本地=`origin/rs`）**：`Tuck 150005b`、`anaphase-helix 2528404`、`helix-mind 8d475fa`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix 9c1e004`。证据：`db-evidence/repo-status-baseline.txt`。

**环境**：macOS 15.8.3（24H241，Darwin 24.6.0 arm64）；rustc/cargo 1.98.1；node v22.23.2；测试统一使用短 `TMPDIR`（`/tmp/r4b-lead-*`），`CARGO_TERM_COLOR=never`，`RUST_TEST_THREADS` 未设置（cargo 默认并行；各测试二进制按 cargo 顺序执行）。完整记录：`db-evidence/environment.txt`。本机既有长驻 Chrome/tentacle/live-agent 进程自 R4-A 前已存在，未处置；全量门未与其它全量门并发。

---

## 1. 改动范围与最终状态

| 仓 | R4-B 改动 | 本地提交 |
|---|---|---|
| `anaphase-helix` | `ci/guards.toml`（仅 `config-fields-classified` 锚点，Accountable 批准）；`docs/DEPRECATE.md`（DEP-004 暂留条目） | `53e572c`（guard 锚点）；`b928a80`（DEP-004） |
| `helix-mind` | `docs/helixECO/handoff/HANDOFF.md`（一行指针）；R4-B 验收记录与归档（lead） | `2e34777`（HANDOFF 指针）；验收记录与归档随本次本地验收提交（本轮授权 push） |
| `Tuck` | 无改动（全量门只读；开工前按卡构建 `tuck` 二进制） | 保持 `150005b` |
| `Cellrix` | 无改动（全量门只读，未改任何文件） | 保持 `9c1e004` |
| `FlowModus`、`helix-tentacle` | 无改动（只读） | 保持原基线 |
| `phyt-DNA` | 无改动（只读；其既有与本任务无关的 `ledger/hits-2026.jsonl` 本地修改未触碰） | 不提交 |

**不做的边界**：未删除/移动/重构 `src/run_cycle`、`src/pipeline`、legacy HTTP/stdio 或旧测试；未复制旧内核正文进 archive/handoff/DEPRECATE；未改 R4-A 默认/legacy opt-in/Tuck 行为；未做 R5；未调用真实外部模型/免费 API/真实 key；未改本机 live 配置与密钥；未新增第二事实源。**未签“旧内核已删除/已归档正文”。**

---

## 2. 全量门结果

| 范围 | 命令（工作目录） | rc | 耗时（起止，+0800） | 结果 | 原始日志 |
|---|---|---:|---|---|---|
| Tuck 构建 | `cargo build -p tuck --bin tuck --features gateway,access,audit_chain`（Tuck） | 0 | 与下一行合计 30s（15:46:30–15:47:00） | 构建成功 | `logs/tuck_build.log` |
| Tuck 全量 | `cargo test --workspace --all-features --no-fail-fast`（Tuck） | 0 | 合计 30s（15:46:30–15:47:00） | **524 passed / 0 failed / 8 ignored**；20 条 test-result（17 个测试二进制 + 3 个 Doc-tests） | `logs/tuck_full.log` |
| Anaphase 全量 | `cargo test --all-targets --no-fail-fast`（anaphase-helix） | 0 | **64m49s**（15:48:12–16:53:01） | **757 passed / 0 failed / 32 ignored**；73 条 test-result / 73 个测试二进制；全部 `ok` | `logs/anaphase_all_targets.log` |
| Anaphase guards | `python3 ci/check_guards.py`（anaphase-helix） | 0 | **16m00s**（16:53:01–17:09:01；CI-7 计 956.9s） | **13/13 guard verified**，0 skipped；WARN：超出 240s 预算 | `logs/anaphase_guards.log` |
| Anaphase up ignored | `cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1` | 0 | **2m18s**（17:09:01–17:11:19；测试体 38.48s） | **15 passed / 0 failed / 0 ignored**（2 filtered） | `logs/anaphase_up_ignored.log` |
| Anaphase 本地 ignored 补充 | `cargo test --test foundation_main_path -- --ignored --test-threads=1`；`cargo test --test tentacle_caller_key_e2e -- --ignored --test-threads=1` | 0 / 0 | 3m07s（17:11:23–17:12:30） + 1m17s（17:12:30–17:13:47） | **3 passed**；**1 passed** | `logs/anaphase_foundation_main_path_ignored.log`、`logs/anaphase_tentacle_caller_key_ignored.log` |
| Anaphase 本地 legacy live（**额外**，非卡定门） | `cargo test --test tentacle_live -- --ignored --test-threads=1` | **101** | 2m00s（17:13:48–17:15:48；测试体 34.75s） | **2 passed / 1 failed**（`tentacle_live_run_cycle`；单测复跑同红，见 §4.1） | `logs/anaphase_tentacle_live_local_ignored.log`、`logs/anaphase_tentacle_live_run_cycle_retry.log` |
| Cellrix 全 workspace | `cargo test --workspace --all-features --no-fail-fast` | 0 | **75m07s**（17:16:40–18:31:47；测试体耗时合计 110.56s） | **770 passed / 0 failed / 8 ignored**；103 条 test-result（99 个测试二进制 + 4 个 Doc-tests）；全部 `ok` | `logs/cellrix_full.log` |

Tuck 全量汇总（`db-evidence/summary-tuck.txt`）：20 条 test-result（17 个测试二进制 + 3 个 Doc-tests 二进制），**524 passed / 0 failed / 8 ignored**；8 条 ignored 均为 `tuck-core` 文档测试；所有 test result 状态均为 `ok`。Tuck 构建与全量门在 15:46:30–15:47:00 内完成（合计 30 秒；`results-tuck.txt` 记两个 rc=0）。Tuck 命令与日志：`logs/tuck_build.log`、`logs/tuck_full.log`。

Cellrix 全量汇总（`db-evidence/summary-cellrix.txt`）：103 条 test-result（99 个测试二进制 + 4 个 Doc-tests），**770 passed / 0 failed / 8 ignored**，全部 `ok`。PTY 相关：`p3_pty_contracts` **5 passed**、`pty_child_resets_ignored_signals` **1 passed**、`cfg_marker_reaches_the_real_screen` **2 passed**（均 0 failed / 0 ignored）；`p3_bridge_pty` 5 passed、`p3_real_tui` 2 passed。Cellrix 全 workspace 未改文件。各全量门按卡串行执行，未与其它全量门/测试套件并发；Cellrix 使用默认 cargo 并行（`RUST_TEST_THREADS` 未设置），其编译期间另行短时运行了静态检查与文档整理，非并发测试。

---

## 3. Guard 锚点既有红的批准修复与 guards 结果

- **现象**：第一次运行 `python3 ci/check_guards.py` 报 `CHECKER ERROR: 1 guard(s) could not be evaluated: config-fields-classified: the from text occurs 0 times in src/governance_tests.rs`。
- **根因与归属**：SD-09 提交 `aa00d85` 在 `src/governance_tests.rs` 的 `bind_state_path` 与 `events_log_path` 之间插入 `cap_http_bind`，旧锚点匹配 0 次。该状态在 R4-A 推送前基线 `aba390d` 已存在，**不是 R4-A 回归**。13 个 guard 中其余 12 个锚点均唯一。
- **Accountable 批准**：选择 **“允许仅修该 guard 锚点，继续 R4-B”**。留痕：`db-evidence/scope-approval-guard-anchor.txt`；R4-B 执行卡“R4-B 范围批准记录”节。
- **实际改动**（仅 `anaphase-helix/ci/guards.toml` 一条）：`from` 由 `bind_state_path` + `events_log_path` 改为相邻的 `judge_model` + `bind_state_path`；`to` 由 `events_log_path` 改为 `judge_model`；仍通过移除 `bind_state_path` 验证同一字段分类 invariant；`test`/`file`/`k_id`/`kind` 未变，附 SD-09 原因注释。**未改产品代码或测试语义，未跳过/弱化 guard。**
- **锚点复核**：修复后 13/13 个 `from` 均恰好匹配 1 次（`db-evidence/guard-anchor-audit-after-fix.txt`）。
- **完整 guards 结果**：**exit 0，13/13 guard verified，0 skipped**；CI-7 耗时 956.9s，超出 240s 预算仅打印 WARN（非失败）。日志：`logs/anaphase_guards.log`；关键输出：`OK    13 guard(s) verified...`、`CI7-SUMMARY {... "guards": 13, "skipped_slow": 0}`。运行结束后源文件已由 checker 恢复，工作树只剩本轮两处意图改动。

---

## 4. ignored / 未跑测试逐项说明

Anaphase 测试源码中共有 32 个 `#[ignore]` 用例。R4-B 卡要求的本地真实默认路径/调用者密钥门运行 **19 个**（`up_tool_catalog_e2e` 15、`foundation_main_path` 3、`tentacle_caller_key_e2e` 1）且全部通过；另**额外**运行本地 legacy 手工集成 `tentacle_live` 3 条，结果 **2 passed / 1 failed**（见 §4.1）。因此不能声称“全部本地 ignored 测试全绿”。余下 10 个未运行项如下：

| 测试（test 文件 / 用例） | 数量 | 未跑原因 |
|---|---:|---|
| `foundation_real_flowmodus_tuck_e2e` 的 2 条 | 2 | 需 `REAL_*` 真实外部模型/免费 API 环境并发出真实 free-model 请求；按 R4-B 停止线排除。 |
| `tentacle_live_web_search_p0g::p0g_web_search_three_consecutive_runs_dispatch` | 1 | 真实调用 Bing HTML 端点（外部免费网络 API）；按停止线排除。 |
| `knowledge_seed::seed_l2_three_laws` | 1 | 明确写入本机 live Helix-Mind（`:50052`）；不改真实记忆，未跑。 |
| `plugin_live` 的 3 条 | 3 | 手动旧内核集成，要求本机已生成 learned plugins（默认 `/tmp/d4-learn/stable`，当前不存在）及 node；非默认 Foundation 路径，未跑。 |
| `ci144_live::live_stdio_ci144_roundtrip` | 1 | 手动 live stdio 探针，需要真实二进制且 `send_message` 触发一个真实认知周期；非封闭本地默认路径门，未跑。 |
| `session_convergence::k15_target_one_episode_lands_in_one_file` | 1 | 既有的“先判据后实现”目标判据；实现未落地前保持 ignored，不是本轮回归，也不应为了变绿删除/放宽。 |
| `ci_guards::every_guard_is_reddened_by_its_declared_mutation` | 1 | 该测试会改动 `src/` 并重建，不可与其它测试并行；其职责由独立完整运行 `python3 ci/check_guards.py` 覆盖（见第 3 节）。 |

### 4.1 额外运行的旧内核手动测试失败（如实披露，未修复）

- **命令/结果**：`cargo test --test tentacle_live -- --ignored --test-threads=1`（anaphase-helix，TMPDIR=`/tmp/r4b-lead-anaphase-tentacle-live-2027-01-02`），exit **101**；`tentacle_live_met`、`tentacle_live_unmet` 通过，`tentacle_live_run_cycle` 失败，2 passed / 1 failed。失败位置 `tests/tentacle_live.rs:172`：期望 `out.ledger.len() == 1`，实际 `0`（`left: 0, right: 1`）。
- **复跑**：`cargo test --test tentacle_live -- --ignored --test-threads=1 --exact tentacle_live_run_cycle`（17:16:09–17:16:10）同样 exit **101**，0 passed / 1 failed，同一断言；未通过重跑掩盖。原始日志：`logs/anaphase_tentacle_live_local_ignored.log`、`logs/anaphase_tentacle_live_run_cycle_retry.log`。
- **归属**：该测试及旧内核路径不在 R4-B 卡定门内；`git diff aba390d..2528404 -- src/run_cycle src/pipeline src/contract src/ledger.rs src/reflex.rs tests/tentacle_live.rs` 为空（R4-A 未改这些路径），R4-B 也没有改任何 `src/`/`tests/`。因此至少在本轮开工基线（R4-A 后）即存在，不是 R4-B 引入，也不是 R4-A 在该路径上的改动；更早的引入点未做 bisect。
- **边界与处置**：按 R4-B 卡“旧内核暂不维护、不删除/移动/重构旧代码与测试”的停止线，本轮**未修复、未删除、未改断言、未改 ignore**；作为既有旧内核手动集成红如实移交。它不影响卡定的“最终全量门 + 暂留”命令结果，但影响“所有旧内核手动集成也全绿”的表述，单独交 Accountable 裁定。
- **Accountable 决定（2027-01-02）**：选择 **“接受为既有残余，继续完成 R4-B（不 push）”**；随后同日另行明确授权 push（“同意push!”）。即按上述边界记录、不修旧内核测试/代码，继续完成卡定门、报告、验收与本地提交；本轮按后续授权 push。该决定已写入 R4-B 执行卡“额外手动测试失败的 Accountable 决定”节。

### 4.2 其它仓的既有 ignored 项

- **Cellrix**：全 workspace 命令默认跳过 **8 个** ignored：6 个源码 `#[ignore]`（真实 Anaphase 链/模型、真实 Tuck gateway、live-agent 真实传输、真实 PTY chain geometry、真实链 selected row、per-frame cost reading）与 2 个协议文档测试。未修改 ignore、未单独补跑；全量命令仍 exit 0。
- **Tuck**：8 个 ignored 均为 `tuck-core` 文档测试（doctest）；未修改。

---

## 5. phyt-DNA 旧内核暂留与指针

### 5.1 `anaphase-helix/docs/DEPRECATE.md` 新增 DEP-004

落点：`anaphase-helix/docs/DEPRECATE.md` 末尾，已在基线 `2528404` 上追加。文案：

> ## DEP-004: legacy runtime（`run_cycle` / `pipeline` / legacy HTTP/stdio 入口）
>
> - **对象**：旧内核 `src/run_cycle`、`src/pipeline`、legacy HTTP/stdio 入口及对应旧测试，保留在原位。
> - **原因**：R4-A 已将默认 runtime 与 `up` 默认路径切换到 Foundation；legacy 仅是显式弃用的 opt-in 回退路径。按 phyt-DNA 方法暂留、不维护、不删除，待稳定试跑后再评估。
> - **替代**：Foundation Kernel/Runtime 与 R3 逐 Turn FlowModus/Tuck 路由绑定（`docs/decisions/ADR-0062-default-runtime-and-deployment-binding.md`、`docs/decisions/ADR-0061-foundation-per-turn-flowmodus-tuck-binding.md`）。
> - **状态**：⏳ **deprecated / temporarily retained**（暂留；未删除、未移动、未归档正文；R4-B 2027-01-02 登记）。
> - **复核/可清理日期**：约 **2027-03-02**（两月后；以 Accountable 稳定试跑确认为准，可顺延）。这是复核提醒，不是自动死期；实际删除/清理需 Accountable 另行明确批准，并按 phyt-DNA 流程补 DEATH-CERT/归档指针。
> - **指针**：生态 handoff 见 `helix-mind/docs/helixECO/handoff/HANDOFF.md`；本条目只登记摘要与指针，不复制旧内核正文。

### 5.2 `helix-mind/docs/helixECO/handoff/HANDOFF.md` 一行指针

落点：HANDOFF.md 第 62 行（“新对话启动”之后、“旧下一件（2026-12-03）”之前；未改既有“下一件/批次”内容）。原文：

> **旧内核暂留指针（2027-01-02，lead 按 Accountable 授权追加）**：旧内核仅暂留、不删除；退役与复核口径见 `anaphase-helix/docs/DEPRECATE.md` DEP-004 与 `anaphase-helix/docs/decisions/ADR-0062-default-runtime-and-deployment-binding.md`；约 2027-03-02 复核（可顺延，实际清理需 Accountable 另行批准）。

只放指针，不复制旧内核正文；未写成“已删除/已归档正文”。

### 5.3 指针解析检查与既有悬空

- 新增指针目标均存在：`anaphase-helix/docs/DEPRECATE.md`、`anaphase-helix/docs/decisions/ADR-0062-default-runtime-and-deployment-binding.md`、`anaphase-helix/docs/decisions/ADR-0061-foundation-per-turn-flowmodus-tuck-binding.md`、`helix-mind/docs/helixECO/handoff/HANDOFF.md`。
- 用 `helix-mind/tools/doc-pointers.py` 对两文档运行：**新增 5 处引用全部解析**，无新增缺失/越界；但该工具对修改后的 HANDOFF 与 DEPRECATE 整体 rc=1，因为历史文件本来就有 **16 处既有悬空路径**（DEPRECATE 1 处：`src/working_memory.rs`；HANDOFF 15 处：`adapters/http_reasoning.rs`、`center/SESSION-DAG-IS-THE-CENTER.md`、`center/CONVERGENCE-M0-M7.md`、`register/KNOWN_ISSUES.md`、`observations/2026-11-16/m7-gate-readings.md`、`observations/2026-12-11/tuck-in-the-gate-path.md`、`cellrix/tests/cfg_marker_reaches_the_real_screen.rs`、`ci144/mod.rs`、`session_events/types_and_stream.rs` 等）。基线副本对照（`logs/doc_pointers_baseline.txt`，73 引用/16 缺失）与修改后（`logs/doc_pointers_after.txt`，78 引用/16 缺失）缺失项相同；非本轮引入，未越范围修复历史悬空。
- 复核日期：**约 2027-03-02**；实际清理不自动发生，届时由 Accountable 再决定并另行批准。

### 5.4 未删旧代码证明

证据：`db-evidence/legacy-retention-proof.txt`（2027-01-02 18:32:20 +0800 捕获；anaphase HEAD `b928a80`）。

- 相对基线 `2528404..HEAD` 的全部改动仅 `M ci/guards.toml`、`M docs/DEPRECATE.md`；`src/`、`tests/` 的已跟踪差异为空；删除文件清单为空；`anaphase-helix` 工作树 clean。
- `src/run_cycle` 基线/当前 HEAD tree 均为 `2c6d8a093a457568c2b3ad8ff95273a4e65a3920`（13 个跟踪文件、工作树 13 个）；`src/pipeline` 基线/当前 HEAD tree 均为 `3544728b24f1c7b16730e95606e939a61f3f01fe`（1 个跟踪文件、工作树 1 个）；未改变。
- `src/run_cycle/mod.rs`、`src/pipeline/mod.rs`、`src/main.rs`、`src/foundation_entry.rs` 均存在（legacy 入口仍在代码中，仅默认不再走它）。
- **未做**：未删除、未移动、未重构旧内核，未创建旧内核副本到 `archive/`，未写 DEATH-CERT，未把暂留说成已删除。

---

## 6. 静态门与敏感扫描

| 静态门（anaphase-helix，17:22:58–17:23:00） | rc | 结果 |
|---|---:|---|
| `python3 ci/check_line_budget.py --root .` | 0 | `PASS ratchet held (no policy threshold) DATA-ONLY branches <= 10 lines <= 120 (461 long line(s), advisory)`；既有 8 个过期 waiver 仅 WARN（未新增）；日志 `logs/static_line_budget.log` |
| `python3 ci/check_adr_refs.py` | 0 | 537 处引用全部可解析（本仓直接 384 / 带仓名 153 / 裸跨仓 0 / 悬空节号 0 / 未知仓 0）；日志 `logs/static_adr_refs.log` |
| `python3 ci/check_ci144_profile.py` | 0 | declarations 8: absent=5, adopted=1, deviated=2, rejected=0, withdrawn=0；全部解析；日志 `logs/static_ci144_profile.log` |
| `git diff --check` | 0 | 无空白错误；日志 `logs/static_git_diff_check.log` |

**归档日志的空白说明**：归档时保留原始 stdout；其中 6 个日志的末尾空行会让暂存后的 `git diff --cached --check` 报 `new blank line at EOF`（`anaphase_all_targets.log`、`anaphase_foundation_main_path_ignored.log`、`anaphase_tentacle_caller_key_ignored.log`、`anaphase_up_ignored.log`、`cellrix_full.log`、`tuck_full.log`）。未改写原始日志；工作树 `git diff --check` 仍为 0，非代码/文档空白错误。

**敏感扫描**：lead 在归档前扫描外部证据/报告/执行卡/改动文档/脚本共 **46 个文本文件：0 hits**（`logs/secret_scan_prearchive.txt`）；归档生成后对归档目录 43 个文件及验收记录、报告（共 **45 个文件**）补扫：**0 hits**（`logs/secret_scan_archive.txt`）。模式：私钥 PEM 块、AWS access key、GitHub token、Slack token、Google API key、OpenAI/Anthropic `sk-` 形态、JWT；未打印命中值。扫描脚本 `lead-run/scan-secrets.py`。零命中仅表示未匹配这些模式，不等同于对所有历史/本机私密内容的全面审计。

---

## 7. 证据索引与重试历史

### 7.1 证据索引

证据根：`/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r4b-full-gates-and-legacy-archive-2027-01-02/db-evidence/`。归档镜像：`helix-mind/docs/reviews/assets/r4b-full-gates-and-legacy-archive-2027-01-02/`。

- `repo-status-baseline.txt`、`environment.txt`、`legacy-retention-proof.txt`
- `results-tuck.txt`、`results-anaphase.txt`、`results-anaphase-extra.txt`、`results-anaphase-tentacle-live.txt`、`results-static-anaphase.txt`、`results-cellrix.txt`
- `logs/`：全部原始日志（Tuck、Anaphase all-targets、guards、ignored E2E、Cellrix 全量、静态门、指针检查、基线对照等）
- `summary-*.txt`：测试计数汇总（按日志解析）
- `scope-approval-guard-anchor.txt`、`guard-anchor-audit-after-fix.txt`
- `lead-run/`：lead 实际执行脚本（`run-*.sh`）、`summarize-tests.py`、`scan-secrets.py`

### 7.2 重试历史

- **guards 预检失败后修正、完整重跑一次**：首次 `ci/check_guards.py` 在预检报 `config-fields-classified` 锚点 0 次（CHECKER ERROR，未进入变异）；按 Accountable 批准修正锚点后，完整重跑一次为 exit 0、13/13 verified。不是把失败重试刷绿，也没有 `--skip-slow`/跳过 guard。
- **卡定门无其它重试**：Tuck 构建/全量、Anaphase all-targets、Anaphase guards、up ignored 15、foundation_main_path ignored 3、tentacle_caller_key ignored 1、Cellrix 全 workspace 均为一次完整运行，无失败重试；未删除/忽略/放宽断言。
- **额外 `tentacle_live`**：第一次 2 passed / 1 failed（exit 101）；单测精确复跑同红（0 passed / 1 failed，exit 101）；未再重试、未修复，按 Accountable 决定作为既有残余记录（§4.1）。
- **观测**：`up_tool_catalog_e2e --ignored` 中两个 real-mind 场景在清理阶段 stderr 出现 `kill: <pid>: No such process`，最终 15 passed / 0 failed，属清理信息，未重试。`cargo test` 的测试体耗时与墙钟耗时不同（含编译/启动），以上均按墙钟记录起止。

---

## 8. 残余、未做与移交

- **既有旧内核手动集成红（已披露）**：`tentacle_live_run_cycle` 2 passed / 1 failed（复跑同红），不在卡定门；R4-A/R4-B 未改该路径，非本轮引入。Accountable 2027-01-02 已明确接受为既有残余、不修（§4.1）。因此不作“全部本地 ignored/全部旧内核手动集成全绿”的声明。该红及其后续是否单独立项，由 Accountable 在 R4-B 复核时掌握。
- **未运行/ignored 项**：Anaphase 10 个未运行（§4 表：真实外部 free-model 2、Bing web_search 1、live 记忆写入 1、plugin_live 3、ci144_live 1、K15 1、ci_guards 1）；Cellrix 8 个 ignored（6 源码 + 2 doctest，§4.2）；Tuck 8 个 doctest ignored。均未改 ignore。
- **R4-A 留下的补测建议未落**：`up` 在 tuck preflight 中自动启动本地 FlowModus 的分支（`start_flowmodus_for_preflight`）仍无专用直接测试；R4-B 写范围不含新增测试，本轮未补，亦未观察到既有门因此变红。留作后续。
- **旧内核提示措辞**：`src/main.rs` 中 R4-A 写入的 legacy 弃用提示仍含 `planned archive in R4-B`（另见 `--stdio` 分支同类提示）；实际 R4-B 决定是“暂时保留 + 指针 + 约 2027-03-02 复核”，该措辞已过时。因 R4-B 不改代码，本轮未改，仅登记供后续措辞校正；不影响行为或测试。
- **既有未动项**：本机 live 配置/密钥未改（当前配置仍无显式 `reasoning_route_binding`，默认启动按设计具名失败）；既有 257 个 `anaphase-up-fail-*` 目录未清理；既有长驻 Chrome/tentacle/live-agent 进程未处置；R5 未做。
- **旧内核暂留/待办**：未执行任何物理删除、移动、重构、归档正文或 DEATH-CERT。约 **2027-03-02** 为复核/可清理提醒（可顺延）；实际清理需 Accountable 届时另行明确批准，并按 phyt-DNA 流程补 DEATH-CERT/归档指针。**本 R4-B 不签删除。**
- **push**：`anaphase-helix`（`53e572c`、`b928a80`）与 `helix-mind`（`2e34777` + 本次验收/归档提交）经 Accountable 2027-01-02 明确授权（“同意push!”）；推送结果由路线记录（本报告在推送前定稿）。

---

## 9. 结论与授权状态

- **lead 自验结论**：R4-B 卡定最终全量门与本轮文档/指针改动 **GREEN**：
  - Tuck 构建成功；Tuck 全量 **524 passed / 0 failed / 8 ignored**。
  - Anaphase all-targets **757 passed / 0 failed / 32 ignored**；guards **13/13 verified（exit 0）**；up ignored **15 passed**；foundation_main_path ignored **3 passed**；tentacle_caller_key ignored **1 passed**。
  - Cellrix 全 workspace **770 passed / 0 failed / 8 ignored**；PTY 三条（5/1/2）全过。
  - 静态 4 项均 rc=0；敏感扫描见 §6；所有卡定命令均一次完整运行（guards 预检锚点修正后完整重跑一次）。
- **旧内核**：DEP-004 与 HANDOFF 一行指针已落盘；旧内核代码/测试未删除、未移动、未重构、未复制正文，未写 DEATH-CERT。复核提醒约 **2027-03-02**，实际删除待 Accountable 另行批准。
- **残余**：`tentacle_live_run_cycle` 既有旧内核手动集成红已按 Accountable 2027-01-02 决定接受为卡定门之外的既有残余并继续，不修、不改断言；本报告不声称“全部 ignored/全部本地测试全绿”。其它未跑项与既有残余见 §4、§8。
- **授权状态**：Accountable 2027-01-02 已复核并回复“同意push!”，授权 push 本次 `anaphase-helix` 与 `helix-mind` 本地提交（推送结果记入路线）。本报告与 [R4-B 验收记录](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/r4b-full-gates-and-legacy-archive-acceptance-2027-01-02.md) 已归档。**本卡只签 R4-B；不签旧内核实际删除、R5、默认切换（R4-A 已签）。**
