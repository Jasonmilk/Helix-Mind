# 计划：default-switch-3c SIGTERM 优雅收口 + B17 治理可达（2026-12-31）

依据：`db-agent-handoff-default-switch-3c-sigterm-and-governance-2026-12-31.md`、JW-Zen 工程哲学 v4、CI-144 决策索引 B17（2026-09-18 修订：两条前提 = `tuck_endpoint` + Tuck `audit_path`，闸门测能力而非端口）。
基线核对（已核）：`anaphase-helix rs@845e984` 唯一可写且 clean；只读五仓 `helix-tentacle@7c94999`、`Tuck@b2389ce`、`helix-mind@ff55274`、`Cellrix@567e416`、`FlowModus@94d5f22` 均 clean。不碰 live/真实凭据/安全总账，不 commit/push/merge。

## P0 基线与红线冻结（判据 / 命令 / 阈值）
- 判据：开工前确认 6 仓 HEAD 与 clean；`python3 ci/check_line_budget.py --root .` PASS；记录当前 `git status --short` 为空。
- 测量：`for r in ... git rev-parse --short HEAD; git status --short`；行预算 checker。
- 处置：任何 HEAD 不符或只读仓 dirty → 停，报告；零改动。
- 停止线：需要改只读仓 / B17 语义 / 真实凭据 → 停。

## P1 B17 治理：单一真实来源 + 状态机（先于 shutdown 动工）
- 设计（不复制默认）：`AnaphaseConfig` 新增 `tuck_config_path: Option<String>`（env `ANAPHASE_TUCK_CONFIG`，非 secret 路径指针）；`governance.rs` 从该 Tuck 配置 TOML 的 `[gateway].audit_path` 读取原值，不硬编码、不复制 Tuck 的空值默认路径。
  - `tuck_audit_path` 成为可读前提（`known_preconditions = ["tuck_endpoint","tuck_audit_path"]`，`PRECONDITIONS = 2`），删除 `anaphase_endpoint` 幽灵及 `undefined_preconditions`/`undefined_names`/`unblock_governed` 守卫（governed 变为可达）。
  - 状态机：任一已知前提不满足 → `ungoverned`（含 `tuck_endpoint` 缺失/不可达；`tuck_config_path` 已给但文件缺失/不可解析；Tuck 配置 `audit_path` 空；audit_path 是目录或不能落盘/不可写）；`tuck_endpoint` 满足但缺 `tuck_config_path`（无来源可知）→ `indeterminate`；两条都可读且满足 → `governed`。`probes=false` 只跳过 TCP 探测，仍做本地配置/落盘能力读取。
  - 落盘能力只读探测：现有文件尝试 `append` 打开（不写入）；不存在的路径检查最近存在祖先目录的 W_OK|X_OK（Unix `access` FFI，无副作用）；目录直接判不可写。
- `up`：拉起 Tuck 时若 `ANAPHASE_TUCK_CONFIG` 未显式给出且选定的 `tuck_cfg` 存在，则把同一份配置的绝对路径注入环境给 Anaphase（及 cockpit stdio child）；不传审计路径值、不传 secret。
- 判据/测试（`governance_tests.rs` + `config.rs`）：
  - 无幽灵：`grep -R "anaphase_endpoint" src tests` 0 命中；输出无 `undefined_names`/`unblock_governed`。
  - 负例：端口不存在/不可达 → ungoverned；端口可达但无配置源 → indeterminate；端口可达 + Tuck 配置 audit_path 空/文件缺失/不可写/是目录 → ungoverned（“只开端口不落盘”不得 governed）。
  - 正例：端口可达（真实 TCP listener）+ Tuck 配置 `audit_path` 指向可写目标 → governed；`warning()` 此时返回 None；`health.checks` 的 `ok` 与 `governance.state` 分离且如实迁移。
  - 分类守卫：新增 Option 字段 `tuck_config_path` 归 NOT_A_PRECONDITION（指向真实来源的指针，不是前提本身）；`tuck_audit_path` 经 Tuck 配置读取的例外显式声明；删掉幽灵守卫测试。
- 阈值：`cargo test --lib governance_tests` 全绿；`cargo test --lib config::tests` 全绿。
- 处置：状态判定与测试不符 → 修实现，不弱化负例；若 B17 需新增第三前提/新语义 → 停报告。

## P2 Anaphase HTTP 优雅退出（SIGTERM + SIGINT，共用入口）
- 新增 `src/shutdown.rs`（单一关闭控制器）：
  - `wait_for_signal() -> &'static str`：Unix 同时监听 SIGINT/SIGTERM（tokio signal），非 Unix 退回 ctrl_c；返回信号名。
  - `GRACE` 默认 30s，可由 `ANAPHASE_SHUTDOWN_GRACE_SECS` 覆盖（仅测试/ops，解析失败回默认）；`drain_server(server_handle, signal, grace)` 用 `tokio::time::timeout` 包裹 graceful server task，返回 `Drained` 或 `TimedOut`。
  - 超时具名：stderr 输出 `shutdown_drain_timeout: signal=<sig> grace_s=<n> — in-flight request(s) did not finish; exiting with code 3 (no silent ledger loss claim)`，主进程以 **exit code 3** 退出；正常排空输出 `shutdown_drained: signal=<sig>` 并 exit 0。
- `main.rs`：HTTP server 改为 `axum::serve(listener, app).with_graceful_shutdown(shutdown_rx)` 并保存 `JoinHandle`；主流程（无 demo 输入分支与 demo 分支）统一等待 `shutdown::wait_for_signal()` → 发送停止信号 → `shutdown::drain_server` 等 server task 完成（优雅排空进行中的 `/v1/chat`/SSE、停止接新连接）→ 正常返回 / 超时 exit 3；demo 分支的 dehydrate 仍按原逻辑在排空前/后保持持久化（不丢会话摘要）。
- 判据/测试（真实进程 + 本地替身依赖，配置 `ANAPHASE_SHUTDOWN_GRACE_SECS` 测试可短）：
  1. 空闲 SIGTERM：退出 0，日志 `shutdown_drained: signal=SIGTERM`，端口关闭。
  2. in-flight `/v1/chat`（Foundation runtime，慢本地 LLM 替身延迟返回）：请求已到达 LLM 后发 SIGTERM → 请求仍返回 200 完整 JSON/SSE 行，响应 `period_id` 完整；`<period>.events.jsonl` 每行合法 JSON、含 `job_started` 与终态事件（无截断行）；随后进程退出 0、端口关闭。
  3. 超时负例：LLM 替身挂住 + grace=1s → 日志含 `shutdown_drain_timeout`，exit code 3（不以 SIGKILL 充当成功）。
  4. 信号单元测试：SIGINT 也触发同一路径（或进程级 SIGINT 空闲退出覆盖）。
- 阈值：上述 E2E 与 `cargo test --lib shutdown` 全绿；`journal` 解析零错误；端口 2s 内释放。
- 处置：超时日志/退出码缺失 → 修 shutdown；失败时只清理本次测试进程组，不误杀既有进程。

## P3 up 有序停机 + 凭据清理（TTY 与非交互 hold 都捕获 SIGTERM/SIGINT）
- 信号捕获：`up` 用 Unix 信号处理器（async-signal-safe `AtomicI32` + `sigaction`/`signal` FFI，无新 crate）同时捕获 SIGINT/SIGTERM；非交互 hold 100ms 轮询标志；TTY 菜单把阻塞 `read_line` 改为后台 stdin 线程 + `mpsc::recv_timeout`，信号或 EOF 即退出菜单（保留 1-5 原有菜单语义）。
- 统一停机函数（菜单 Exit/EOF、信号、非交互 hold 共用，含所有 child handles：`cellrix web`、cockpit 若在跑、Anaphase、Mind、FlowModus、Tuck、Tentacle；把目前不可变 `mind` 改为可停止持有）：
  1. 收到信号先记录具名日志 `[shutdown] signal=SIGTERM|SIGINT`
  2. 先向 Anaphase 发 SIGTERM，等待其自行退出（等待上限 ≥ Anaphase grace + 余量，默认 35s，支持 `HELIX_UP_ANAPHASE_WAIT_SECS` 测试覆盖）；只有超时才 SIGKILL 并打印具名 `[shutdown] timeout: Anaphase ... force kill`
  3. Anaphase 退出后按序停止依赖：Cellrix web（含其 `--exec` stdio Anaphase 子进程；先 SIGTERM 等退出，超时 SIGKILL）→ Mind → FlowModus → Tuck → Tentacle，每个都 SIGTERM 等待退出，超时才强杀并具名记录
  4. 全部后代停止后，删除 `anaphase-caller-credential` 与 `anaphase-launcher.sh`（strict：不存在不算错；不删其他文件），打印 `[shutdown] cleared caller credential and launcher`；若清理失败具名 warn 且不谎称成功
  5. 日志记录每个组件已停，最终 `== stack down ==`；正常信号退出码 0（超时强杀返回非 0 具名）
- 判据/测试（真实 `up` + 真实 Anaphase/Cellrix + 本地替身/真实依赖，SIGTERM 只发给 up 进程本身，不得 SIGKILL 当成功路径）：
  1. 非交互 hold：`stack up` 就绪 → `kill -TERM <up_pid>` → exit 0；日志显示 signal→Anaphase 停止→Cellrix/Mind/FlowModus/Tuck/Tentacle 停止→cleared→stack down；`ps` 该进程组无残留、Tentacle/Tuck/Mind/Anaphase/Web 端口全关闭；credential/launcher 文件不存在（state 目录保留）。
  2. TTY 菜单：用 Python `pty` 包装真实 `up`（stdin 为真 tty 且停在菜单）→ `kill -INT <up_pid>` → 同样 exit 0、完整有序停机、无残留、凭据/启动器已清理（验证不再卡在阻塞 `read_line`）。
  3. 凭据清理时序：in-flight `/v1/chat` 测试中在 Anaphase 尚未退出前断言 launcher/credential 仍存在（Anaphase 排空期间可读），Anaphase 退出后且依赖停止后才消失。
- 阈值：E2E 全绿；无残留 process/port；日志顺序断言通过。
- 处置：残留子进程 → 扩停机等待/修信号发送，不用 killall 误杀其他进程；若必须改只读仓子进程行为 → 停报告（只用本地进程树/信号处理）。

## P4 回归、预算、证据
- 命令与阈值：
  - `cargo fmt --check`（仅本任务新增/改动文件；若既有基线不 clean 如实记录，新增 `src/shutdown.rs` 必须 rustfmt clean）
  - `cargo test --lib governance_tests`、`config::tests`、`shutdown` 单测
  - `cargo test --test up_tool_catalog_e2e -- --ignored --nocapture --test-threads=1`（新增 shutdown 场景后全绿）
  - 既有回归：`up_fail_closed`、`tentacle_caller_key`、`security_gate`、`tuck_gate`、`execution_gate`、`replay_guard`、`tentacle_caller_key_e2e --ignored`、`foundation_main_path` mock+real
  - `python3 ci/check_line_budget.py --root .`（PASS；若新增文件/增行触发 ratchet，按实测更新 `ci/baseline.toml`：新文件 seed 或 split allowance 有 measured 数字与 reason，不掩盖）
  - `git diff --check`；`git status --short`
- 证据：`/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/default-switch-3c/` 存全部 log/exit codes/status/diff stat；一页证据卡 `REPORT-default-switch-3c-sigterm-and-governance-2026-12-31.md`；最终 present_files 交付并如实列未验证项。
- 停止线：只读仓被改/需要 B17 以外语义决定/真实凭据或 live 受影响/出现无法归属的残留进程 → 立刻停下报告。

## P5 允许的本地文件
- 唯一生产改动：`anaphase-helix`（`src/governance.rs`、`src/governance_tests.rs`、`src/config.rs`、`src/main.rs`、`src/lib.rs`、新增 `src/shutdown.rs`、`src/bin/up.rs`、必要时 `ci/baseline.toml`、测试文件 `tests/up_tool_catalog_e2e.rs` 或新增测试）。
- 交付/证据目录：`/Users/jason/Doubao/chats/2026-12-30/new-chat/`。
