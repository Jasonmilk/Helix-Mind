# default-switch-3c 交付证据卡：SIGTERM/SIGINT 优雅收口 + B17 治理可达（2026-12-31）

- 状态：**代码/本地真实进程测试/证据完成，停在本地工作树等待验收**；未 commit/push/merge。仅改 `anaphase-helix`（HEAD `845e984`）；只读五仓 `helix-tentacle@7c94999`、`Tuck@b2389ce`、`helix-mind@94a64be`、`Cellrix@567e416`、`FlowModus@94d5f22` 均 clean。未改安全总账，未碰 live/真实凭据，未接 3b 真实审计/模型，未切默认 runtime。
- 范围：A）Anaphase HTTP（legacy/Foundation 共用）与 `up` 的 SIGTERM/SIGINT 优雅收口；B）B17 两条真前提、Tuck `audit_path` 单一来源、状态迁移与 `up` 注入同一配置路径。全部真实进程 E2E 与相关回归已跑绿。

## 1. 实现与关键行号

- **B17 治理可达**（`src/governance.rs`）：`:24` `PRECONDITIONS=2`，`:27` `known_preconditions()==["tuck_endpoint","tuck_audit_path"]`，`:32` `unlocated_preconditions()` 为空；`:39` `read_tuck_audit_path()` 只从 `AnaphaseConfig::tuck_config_path` 指向的 Tuck 配置 TOML 的 `[gateway].audit_path` 读取，不复制默认；`:110` `audit_path_writable()` 只做打开/权限探测、不写文件；`:146` `status()` 状态机 `ungoverned`（任一 unmet）> `indeterminate`（未知：缺配置源）> `governed`；`:207` `warning()` 按 `status(cfg,false)`。输出含 `preconditions_total/preconditions_readable/preconditions_unlocated/unmet/unknown/detail`。`src/config.rs:102` 新增非 secret 路径指针 `tuck_config_path`，`:500` 接 `ANAPHASE_TUCK_CONFIG`。`src/bin/up.rs:944-947` 在 Anaphase 启动前若未显式设置且 Tuck 配置存在，注入同一份 Tuck 配置的绝对路径（只传路径，不传 secret/audit_path 值）。`grep -RInE 'anaphase_endpoint|undefined_names|unblock_governed' src tests` **0 命中**。
- **Anaphase 优雅退出**（新增 `src/shutdown.rs`，rustfmt clean，168 行/134 NOCL）：`:22` `unblock_shutdown_signals()` 修复继承的 signal mask 阻塞 SIGINT/SIGTERM（环境实测必需）；`:50` `wait_for_signal()` 等 SIGTERM/SIGINT；`:12` `GRACE_ENV="ANAPHASE_SHUTDOWN_GRACE_SECS"`，默认 30s；`:88` `drain_server()` 有限窗口排空 server task；`:99` 超时具名 stderr `shutdown_drain_timeout: ... exiting with code 3 (no silent ledger loss claim)`；`:105` `report_drain()` 正常 `shutdown_drained: signal=<sig>` 返回 0，超时返回 `TIMEOUT_EXIT_CODE=3`。`src/main.rs:836` HTTP server `with_graceful_shutdown`，`:876/:973` 两分支均接 `wait_for_signal()`，`:995` `finish_http_shutdown()` 排空并返回退出码；`src/lib.rs` 仅新增 `pub mod shutdown;`。
- **up 有序停机与清理**（`src/bin/up.rs`）：`:194` `install_signal_capture()`（Unix FFI 直接写 `AtomicI32`，先 unblock 再 spawn 子进程，子进程继承未阻塞 mask）；`:1059` `MenuInput` 用后台 stdin 线程 + 超时轮询，TTY 菜单/EOF/信号均可离开阻塞读；`:1103` `run_cockpit_interruptible()` 可随信号停 cockpit；`:279` `stop_anaphase_gracefully()` 先发 SIGTERM 等自排空并识别 exit code 3 具名超时；`:319` `stop_cellrix_group()` 对独立进程组的 WebUI 及其 `--exec` stdio Anaphase 后代等待/超时组杀；`:342` `cleanup_caller_artifacts()` 严格只删 `anaphase-caller-credential` 与 `anaphase-launcher.sh`（不存在不算错）；`:363` `shutdown_stack()` 顺序 **Anaphase → Cellrix（含后代）→ Mind → FlowModus → Tuck → Tentacle → 清理凭据/启动器 → `all descendants stopped`**；退出码 0 正常、3 Anaphase 超时/未自退、4 依赖需强杀、5 清理失败；`:1008` WebUI `process_group(0)`。
- **行预算**（`ci/baseline.toml`，按实测不掩盖）：新增 `src/shutdown.rs` seed 134 NOCL；`src/governance.rs` split allowance 80（88→172 实测，含既有 fix cap 4）；`src/bin/up.rs` split allowance 197→470（960→1233 实测）；`src/` split allowance 1582→1853（direct src total 6479→6750 实测）；`src/lib.rs` fix cap 7→8；`src/config.rs` fix cap 27→31。`python3 ci/check_line_budget.py --root .` **exit 0 PASS**（仅既有 8 个过期 waiver 与长行 advisory）。
- **测试**（`tests/up_tool_catalog_e2e.rs`）：`:2325` 空闲 noninteractive SIGTERM 有序停机 + governed health；`:2367` in-flight SSE 排空 + journal 整行解析 + 凭据清理时序；`:2450` drain timeout 具名 exit 3 仍清理；`:2525` TTY 菜单 SIGINT；`:2600` standalone Anaphase SIGTERM/SIGINT。测试基建 `RealUpFixture`/`prepare_real_up`（`:2128`）、`assert_governed_health`（`:2247`）、`spawn_slow_llm`（`:2264`）、`cleanup_fixture`（`:2311`）。另修 `parse_ppid_table`（`:2178`）按 `split_whitespace` 解析 `ps` 多空格列（原 `splitn` 导致进程树恒空、清理断言空转）；原 8 个真实场景中两个实 Mind 场景的 WebUI stdio 子进程断言由“PGID==up”改为“up 后代含 `--mode stdio` Anaphase”（因 WebUI 现为独立进程组以支持整组停机）。

## 2. 最终测试读数（日志在 `evidence/default-switch-3c/`）

| 项 | 命令 | 结果 | 日志 |
|---|---|---|---|
| 库单测全量 | `cargo test --lib` | **exit 0，375 passed；0 failed**（含 governance 10、config 4、shutdown 3） | `lib-tests.log` |
| governance 单测 | `cargo test --lib governance_tests` | **exit 0，10 passed**（含端口开但不可写→ungoverned、缺配置源→indeterminate、真实 listener 迁移 governed、health 分离） | `governance-tests.log` |
| 3c 真实栈 4 场景 + standalone | `up_tool_catalog_e2e --ignored --test-threads=1 --nocapture` | **exit 0，12 passed；0 failed**（4 新增 3c + 8 既有真实场景）；standalone 单测非 ignored 1 passed | `up_tool_catalog_e2e-ignored.log`、`up-tool-catalog-nonignored.log` |
| 目标非 ignored 回归 | `up_fail_closed`/`tentacle_caller_key`/`security_gate`/`tuck_gate`/`execution_gate`/`replay_guard`/`foundation_main_path`/`up_tool_catalog_e2e` | 全部 **exit 0**：5 / 6 / 15 / 3 / 3 / 7 / 5（另 1 ignored）/ 1 passed（12 ignored） | `regression-nonignored.log` |
| 既有 real ignored | `foundation_main_path --ignored`；`tentacle_caller_key_e2e --ignored` | 各 **exit 0，1 passed** | `real-ignored.log` |
| 行预算 checker 自测 | `cargo test --test ci_line_budget` | **exit 0，19 passed** | `ci-line-budget-test.log` |
| 静态 | `git diff --check`；`rustfmt --edition 2021 --check src/shutdown.rs`；`ci/check_line_budget.py` | 均 **exit 0**；预算 **PASS** | `static-checks.txt` |

关键原始读数（`up_tool_catalog_e2e-ignored.log`）：

- 3 个 3c 真实栈 health 均为 `ok=true`、`governance.state="governed"`、`preconditions_total=2`、`preconditions_readable=["tuck_endpoint","tuck_audit_path"]`、`preconditions_unlocated=[]`、`unmet=[]`、`unknown=[]`，且 `detail` 中 `tuck_audit_path` 指向本次 Tuck 配置同目录的 `tuck-gateway-audit.chain`。
- hold：`3c hold up_exit=Some(0) tracked=[13101, 13102, 13103, 13105] listeners=[13101, 13102, 13103, 13105]`，随后 `ports_closed=true credential_absent=true launcher_absent=true state_dir_kept=true no_leftover_cmdline=true`；stdout 顺序断言通过（`begin signal=SIGTERM`→Anaphase stopped→Cellrix stopped→Tuck stopped→Tentacle stopped→cleared→all descendants stopped→`== stack down ==`）。
- in-flight SSE：`3c inflight sse_status=200 content_type=text/event-stream`，body 以完整空行结束，`runtime=foundation/done=true/success=true/reply="slow answer completed"`、`period_id` 非空；journal 逐行合法 JSON、首 `job_started` 末 `job_completed`；up exit 0；排空 700ms 时断言 up 未退出且 credential/launcher 仍在，退出后清理断言通过。
- timeout：`3c timeout up_exit=Some(3)`，stdout 顺序含 `begin signal=SIGTERM`→`cleared`→`all descendants stopped`→`== stack down ==`，stderr 含 `Anaphase drain timeout (exit code 3)`；后代/监听全死、凭据/启动器清除。
- TTY：`3c tty up_exit=Some(0)`，pty 日志顺序断言含 `begin signal=SIGINT`→Anaphase stopped→cleared→all descendants→stack down；清理断言通过。
- standalone：SIGTERM 与 SIGINT 均 `exit=Some(0)`、`logs` 含 `shutdown_drained: signal=SIGTERM/SIGINT`、端口关闭、无监听残留。
- 最终 `ps` 检查无 `anaphase-up-e2e` 残留进程。

## 3. 红队自查 / 残余风险

- **不等同于 SIGKILL 成功路径**：只有 Anaphase 自排空超时才走 exit code 3；`up` 对依赖仅在 SIGTERM 等待超时才强杀并具名落日志（退出码 4）；测试清理中的 KILL 仅用于失败/收尾，不作为通过判据。
- **不提前删凭据**：in-flight 测试在发 SIGTERM 后 700ms 明确断言 up 尚未退出且 credential/launcher 仍在；仅全部后代停止后才删除（清理日志出现在依赖停止之后）。
- **端口开放 ≠ governed**：`port_open_but_audit_cannot_persist_is_ungoverned_not_governed` 与 `empty_or_missing_or_unreadable_audit_source_is_ungoverned` 覆盖只开端口/审计不可写/配置缺失，均不得 governed；缺 Tuck 配置源为 `indeterminate` 不冒充 governed。
- **不传 secret**：`up` 注入给 Anaphase 的只有 `ANAPHASE_TUCK_CONFIG` 非 secret 路径；未传 `audit_path` 值或 Tuck gate secret。
- **测试清理空转已修**：发现并修掉 `parse_ppid_table` 多空格解析 bug 与旧断言对 PGID 的耦合；清理了调试期间失败用例留下的 `anaphase-up-e2e-*` 测试进程与临时目录，未误杀既有无关进程（如 `/tmp/sd05-manual.*`）。
- **只读仓/红线**：五仓 HEAD 与 clean 均核对通过（`readonly-repos.txt`）；未改 B17 语义、未生成新语义决定、未碰 live/真实凭据/安全总账。

## 4. 最终改动与未验证项

`git status --short`（`git-status-short.txt`）：`M ci/baseline.toml`、`M src/bin/up.rs`、`M src/config.rs`、`M src/governance.rs`、`M src/governance_tests.rs`、`M src/lib.rs`、`M src/main.rs`、`M tests/up_tool_catalog_e2e.rs`、`?? src/shutdown.rs`。`git diff --stat`（8 个已跟踪文件，**1422 insertions(+), 515 deletions(-)**，不含未跟踪 `src/shutdown.rs` 的 168 行）。

未验证项（如实声明）：
1. **全量 `cargo test --all-targets` 未跑**（已记 DEBTS 的独立工程债，本卡按要求不做测试重构）；已跑绿上表全部相关目标与真实进程 E2E。
2. **Tuck 环境变量覆盖边界**：`tuck_audit_path` 只从 `tuck_config_path` 指向的 Tuck 配置 TOML `[gateway].audit_path` 读取；若真实部署用 Tuck 自身环境覆盖 `TUCK_GATEWAY__AUDIT_PATH` 改变了有效审计路径，Anaphase 不会读取该环境值（此前已知设计边界，未验证）。
3. **`src/main.rs`、`src/bin/up.rs` 全文件 rustfmt 基线非 clean**，未整文件重排；仅保证新增 `src/shutdown.rs` rustfmt clean 与 `git diff --check` 通过。
4. 3b 真实审计/模型后端未接入；E2E 的 Mind/FlowModus/LLM/安全 audit 为本地合成替身，Tentacle/Tuck/Cellrix WebUI/Anaphase 为真实进程。
5. 菜单 cockpit 交互路径仅通过可中断 helper 代码与现有编译保证，未另用真实 TTY 驱动 cockpit；TTY 菜单退出信号路径已由 pty E2E 覆盖。
