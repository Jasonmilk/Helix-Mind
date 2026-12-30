# default-switch-3c 返修计划（2026-12-31）

- 范围：只改 `anaphase-helix`（HEAD `845e984` 本地工作树）；只读五仓与 B17 权威不动；不 commit/push/merge；不接 3b 真实后端/凭据。
- 返修依据：验收退回四项阻断 + 三条非阻断备注；总原则沿用 JW-Zen（物理事实优先、单一事实源、不硬编码、不复制默认、确定性优先、禁止补丁式修复）。

## P0 CI-7 guard 门对齐（最高优先，先清阻断）

- 动作：
  1. 退役无意义旧 B17 guard（`governed-is-dead`、`undefined-names-stay-loud`），在 `ci/guards.toml` 留退役理由。
  2. 把 `governance-states` 更新为新状态机有效 mutation + 新测试名；新增未探测/认证失败/能力探针相关 guard（按实际最终状态机选可行唯一锚点）。
  3. 给 `every_option_config_field_is_classified` 补 `guards: config-fields-classified` tag，并修正已漂移的 mutation 目标为当前多行列表里的唯一行。
- 判据/测量：`PATH=.../stable-aarch64-apple-darwin/bin:$PATH python3 ci/check_guards.py`。
- 阈值：exit 0，所有 guard 的变异体可编译且 named test 变红，无 tag 漂移/无 decoration。
- 停止线：若某 guard 需要改只读仓或伪造测试通过，停下报告。

## P1 B17 治理能力闭合（核心阻断）

- 动作：
  1. 删除 `tuck_endpoint` 的裸 TCP 判定；真实探测 Tuck gate 能力：
     - 只读能力：GET 派生 gate URL，识别 Tuck 路由形态（405 Allow: POST 或 gate JSON），`health::gate_ok` 与 `health::checks` 的 `tuck` 检查共用该能力探针，不再 TCP。
     - 治理能力：`governance::status(cfg, true)` 在只读能力基础上用现有 `HttpSecurityGate` + `ANAPHASE_SECURITY_GATE_TOKEN` 发真实 gate 探针；`AuthFailure`（含缺/错凭据）与 `GateUnavailable`（含裸端口/非 Tuck HTTP）都判 unmet→`ungoverned`；仅认证通过（含策略 reject/hitl/observed 等有效 Tuck 判定）证明 gate 能力成立。探针线程隔离 + 有界超时，不阻塞 tokio runtime。
  2. `status(cfg, false)` 不再把未探测的 `tuck_endpoint` 当满足：放入 `unknown`，有其它 unmet 时 `ungoverned`，否则 `indeterminate`，绝不 `governed`。
  3. `warning(cfg)` 使用真实探测（`probes=true`），不再在 `tuck.invalid:1` 时报告 governed/无告警；启动日志与 health 的 `governance` 判定同源。
  4. `tuck_audit_path` 读取 Tuck 有效来源：文件 `[gateway].audit_path` 之外，尊重 `TUCK_GATEWAY__AUDIT_PATH` 非空覆盖（与 Tuck 自身配置优先级一致），不复制 Tuck 默认；不可写/为空/目录/配置损坏均 unmet→`ungoverned`。
  5. `health::checks` 的 `tuck` check 与 `gate_ok` 使用同一 gate 能力探针；`governance` 仍与 `ok` 分开报告但同源探针一致。
  6. 更新 `ci/pits.toml` B17 摘要为“两条前提”。
- 测试：
  - 裸 TCP 端口 + 可写 audit_path + token → `ungoverned`（tuck_endpoint unmet），`gate_ok` Err。
  - 非 Tuck HTTP（404/非 gate JSON）→ `ungoverned`，`gate_ok` Err。
  - Mock Tuck gate：认证通过 + 可写 audit_path → `governed`（且 `gate_ok` Ok）；错误/缺失 token → 401 `ungoverned`；gate 返回 403/503 → `ungoverned`。
  - gate 可达但 audit_path 不可写/空/目录/缺失配置 → `ungoverned`/`indeterminate`，不得 governed。
  - `probes=false` → `indeterminate` 且 warning 非 None；真实探针可达且配置齐全 → warning None。
  - Tuck env 覆盖 audit_path：显式参数测试有效来源优先与不写默认。
  - 真实栈 `up_3c` health 仍 governed（真实 Tuck gate + 同一配置路径）。
- 判据/测量：`cargo test --lib governance_tests`、`cargo test --lib health`、`up_tool_catalog_e2e --ignored`、`check_guards.py`。
- 阈值：全部绿；`check_guards.py` exit 0；真实 Tuck E2E health `state=="governed"`。
- 停止线：若需新增配置字段/改 Tuck 只读仓/改变 B17 两条前提语义，停下报告。

## P2 Anaphase 信号捕获前置与活跃周期可停机

- 动作：
  1. `src/shutdown.rs` 新增 `ShutdownSignal`（安装即同步注册 SIGTERM/SIGINT 并 unblock，后台 watch 广播信号名）；`wait_for_signal` 保留兼容。
  2. `main` 在 stdio 分支之后、`build_agent`/HTTP bind/serve 之前调用 `ShutdownSignal::install()`；HTTP `with_graceful_shutdown` 同时听 watch 信号与现有 oneshot 触发，保证服务开始接请求前 handler 已存在。
  3. 启动 build 窗口用 `select!` 响应信号；显式 `--input`/`smoke_input` 活跃周期用 `select!` 竞争 `agent.run_cycle` 与信号，信号到达即进入统一 `finish_http_shutdown` 排空流程并保留后续 dehydrate/退出码逻辑。
- 测试：
  - 新增真实进程测试：`--input` 显式周期 + 慢 LLM mock，等 HTTP `/v1/runtime/info` 可服务且慢 LLM 收到请求（周期活跃）后发 SIGTERM；断言进程不是被信号直接杀死，exit 0，stderr 含 `shutdown_drained: signal=SIGTERM`，HTTP 端口关闭，无残留。
  - 既有空闲路径 SIGTERM/SIGINT standalone 测试与 3c in-flight SSE 测试保持绿。
- 判据/测量：`cargo test --test up_tool_catalog_e2e`（含 standalone 新测试）；`cargo test --lib shutdown`。
- 阈值：新真实信号测试 exit 0 且日志/端口断言全过；旧测试不红。
- 停止线：若需要改变 HTTP 排空语义/引入外部进程管理依赖，停下报告。

## P3 up 退出码传播与 Cellrix 最终确认（阻断 + 非阻断）

- 动作：
  1. 抽出纯函数 `anaphase_exit_code(own_exit, code)`：0→0；3→3；其他非零（如 server error 1）→原样传播；被信号终止/强杀→3。`shutdown_stack` 使用该映射，非零 Anaphase 退出不得被归零；deps/cleanup 失败仅在当前为 0 时升级 4/5。
  2. `stop_anaphase_gracefully` 非零退出打印具名日志（保留 `Anaphase stopped` 前缀兼容既有断言）。
  3. `stop_cellrix_group` 对进程组 SIGKILL 后再等待确认组消亡；若超时仍存活，标记后代未确认，`shutdown_stack` 不删除凭据/launcher、不打印 `all descendants stopped`，返回非零（4）。
- 测试：
  - `up.rs` 单测覆盖 0/1/3/None/强杀映射与既有行为。
  - 既有 3c 四真实栈 E2E（exit 0/3、清理、TTY）+ 全部 up ignored 场景复跑。
- 判据/测量：`cargo test --bin up`、`cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1`。
- 阈值：映射单测全绿；12 个 ignored 真实场景全绿；无残留进程/端口。
- 停止线：若需改测试以外的只读仓或放宽安全清理顺序，停下报告。

## P4 回归、预算与证据卡

- 动作：
  - 更新 `ci/baseline.toml` 按实测新增/调整 seed、fix cap、split allowance（写 measured 数字与 reason，不掩盖）。
  - 跑：`cargo test --lib`；目标非 ignored 回归（`up_fail_closed`/`tentacle_caller_key`/`security_gate`/`tuck_gate`/`execution_gate`/`replay_guard`/`foundation_main_path`/`up_tool_catalog_e2e`）；真实 ignored（`up_tool_catalog_e2e` 全 12、`foundation_main_path --ignored`、`tentacle_caller_key_e2e --ignored`）；`check_line_budget.py`；`check_guards.py`；`git diff --check`；`rustfmt --check src/shutdown.rs`。
  - 证据写 `evidence/default-switch-3c-rework/`，报告写 `REPORT-default-switch-3c-rework-2026-12-31.md` 并 `present_files` 交付；列未验证项（含全量 all-targets 债、真实 3b 后端未接等）。
- 阈值：上述命令 exit 0；checker PASS；check_guards PASS；报告如实记录读数与红队/未验证项。
- 停止线：任何阻断项失败不得宣称完成；只读仓变动或需要超出 B17 语义先停下报告。
