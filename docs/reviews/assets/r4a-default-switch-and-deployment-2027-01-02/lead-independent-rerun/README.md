# R4-A lead 独立复跑记录（2027-01-02）

- **执行者**：lead，独立于 db-agent 交付。
- **环境**：macOS 15.8.3；cargo/rustc 1.98.1；Tuck 先在 `gateway,access,audit_chain` 特性下重建。
- **原始输出**：本目录 `logs/`、`logs-e2e/` 与 `*.txt`；测试命令见 `run-fast-tests.sh`、`run-e2e-tests.sh`。
- **环境说明**：测试统一用短 `TMPDIR`（`/tmp/r4a-lead-*`）避免 Unix socket 路径长度干扰；真实环境中原有的 Chrome/tentacle/live-agent 长驻进程不是本轮产物，未处置。

## 复跑结果

| 检查 | 结果 |
|---|---|
| Anaphase `cargo test --lib` | **401 passed** |
| `cap_http_auth` | **9 passed** |
| `foundation_main_path` | **17 passed / 3 ignored** |
| `r3_route_binding` | **23 passed** |
| `r3_flowmodus_tuck_e2e`（重建 Tuck 后） | **3 passed**（见下方说明） |
| `up_fail_closed` | **12 passed** |
| `r4a_preflight_real_process` | **3 passed**；13 个红案例均 exit 2、无 HTTP 监听、无 state、FlowModus/route 调用 0、上游 0、无秘密泄漏；direct 告警后到 HTTP bind |
| `up_tool_catalog_e2e` 非 ignored | **2 passed / 15 ignored** |
| Tuck `strict_route_tier` | **8 passed** |
| Tuck core `config::` | **26 passed**（两个集成二进制 0 tests） |
| Cellrix PTY 5x | `p3_pty_contracts` 5×5 + `pty_child_resets_ignored_signals` 1×5 = **30 passed** |
| Cellrix cfg marker 5x | `cfg_marker_reaches_the_real_screen` 2×5 = **10 passed** |
| ignored 真实栈：default success / default tuck strict / default Chrome / explicit legacy / 3c SIGTERM | 各 **1 passed** |
| 静态 | line budget exit 0（仍有既有 8 条过期 waiver 警告）；ADR refs 537 处全部解析；新测试文件 rustfmt exit 0；三仓 `git diff --check` exit 0 |

## 靶向异常与处理

第一次 `r3_flowmodus_tuck_e2e` 调用中，测试二进制在进入 `main` 前卡住：`sample` 只见 `_dyld_start`，无子进程；**与 R4-A 代码行为无关**。该进程被终止（`results.txt` 记 `rc=143`），随后直接用同一二进制重跑为 **3 passed**（`logs/anaphase_r3_flowmodus_tuck_e2e_rerun.log`、`results-r3-rerun.txt`、`r3-e2e-evidence-rerun/`）。保留原始诊断 `r3-e2e-startup-hang-sample.txt` 供复核。

## 边界

- 未复跑 R4-B 全量门（Anaphase all-targets、guards、Cellrix 全 workspace、Tuck 全量）与旧内核归档。
- 未复跑 `foundation_real_flowmodus_tuck_e2e` 的 2 条外部环境 ignored，也未跑 `up_tool_catalog_e2e` 其余 ignored；按 R4-A 卡边界留 R4-B。
- 未改本机 live 配置、真实凭据或真实记忆；未 push。
