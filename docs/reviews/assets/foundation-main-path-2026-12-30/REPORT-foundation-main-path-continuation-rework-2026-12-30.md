# Foundation 2 返修证明报告：续聊 parent `job_id` 不再静默降级（2026-12-30）

结论：**已修复并完成真实二进制回归证明，停在 lead 复核线**。非空 `job_id` 现在在 Tuck 探测、adapter 构造、模型调用、门检查、Tentacle 行动与新 period 创建之前被唯一解析；找不到、歧义、读取失败分别返回具名 409，不再静默开新会话；既有 `legacy_read_only` / `resume_not_supported` 语义保留。未 push、未合并、未删旧路径。

## 基线、计划与提交

| 项 | 值 |
|---|---|
| 返修 handoff | `/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-rework-foundation-2-continuation-2026-12-30.md` |
| 返修计划 | `/Users/jason/Doubao/chats/2026-12-30/new-chat/PLAN-foundation-main-path-continuation-rework-2026-12-30.md` |
| 工作树 / 分支 | `/Users/jason/Developer/Jasonmilk/.foundation-main-path/anaphase-helix` · `db-agent/foundation-main-path` |
| 上单提交（基线） | `27361fab42afbb0b2bb686f6707dd7fa364db19c` |
| 本次返修提交 | `76477673d36ea54ca53b933ae63f6a403e16508c` |
| 最终状态 | 工作树干净；四个基线仓（主区 anaphase-helix / helix-mind / helix-tentacle / Tuck）均干净未触碰 |

## 代码修复内容（`src/foundation_entry.rs`）

1. 新增 `resolve_parent_period(events_dir, key)`，直接消费既有单点解析器 `session_events::resolve_period(Path::new(events_dir), &PeriodRef::parse(key))`：
   - `Resolved::One(period_id)` → 进入原有 `inspect_period`：旧 period 仍是 `409 legacy_read_only`（detail 来自 `MissingKernelPayload`，文件不动）；kernel period 仍是 `409 resume_not_supported`；`inspect_period` 失败改为具名 `409 parent_unreadable`（不再落到通用 500）。
   - `Resolved::Ambiguous(candidates)` → `409 parent_ambiguous`，detail 复用 `session_events::ambiguous_error`（含 key 与全部候选 period id）。
   - `Resolved::None` → `409 parent_not_found`，detail 复用 `session_events::not_found_error`（含 key）。
   - `resolve_period` 读取/解析 `Err` → `409 parent_resolution_failed`，detail 含原始错误。
2. 调整执行顺序：父引用判定在必填配置检查之后、`health::gate_ok(acfg)` 与所有 adapter 构造之前执行；任何失败都在此直接返回，**不进入模型调用、Tuck `/v1/security/gate`、安全审计、Tentacle 行动、`try_allocate_period_id` 新 period 创建**。
3. 所有新拒绝沿用 `ChatError::Conflict` 响应体：`runtime:"foundation"`、`done:false`、`success:false`、`error` 具名、`detail` 可读；`legacy_read_only:false`，不冒充旧 period 错误。
4. 空白 `job_id`（`None`、空串或纯空白）仍按未提供处理（`map(str::trim).filter(|s| !s.is_empty())` 保持原逻辑）。

## 新增回归测试与实测读数

在 `tests/foundation_main_path.rs` 新增真实二进制测试：
`http_chat_rejects_unresolvable_parent_job_ids_and_kernel_resume`

测试启动真实 `anaphase` 二进制（`--runtime foundation`、临时 config/events 目录、合成 `ANAPHASE_SECURITY_GATE_TOKEN` 与本地审计/FlowModus/Tuck/Mind/Tentacle/脚本化模型替身），所有错误请求都同时对以下六项做前后快照比对：**events 目录常规 `.events.jsonl` 文件数、LLM 请求数、Tuck `/v1/security/gate` 请求数、Tentacle 执行数、安全审计请求数、FlowModus 请求数**。

| 场景 | 实测读数 |
|---|---|
| 两个 legacy period 共用合法派生 `job_id` = `run-1e6a0c` | 目录中恰有 2 个旧 period 文件；POST `/v1/chat` 带 `job_id:"run-1e6a0c"` → **409**；body `runtime:"foundation"`、`done:false`、`success:false`、`legacy_read_only:false`、`error:"parent_ambiguous"`；detail 同时包含两个候选 `period_id`；`period_id` 字段不存在；六项快照完全不变（0 模型调用、0 Tuck/审计/Tentacle/FlowModus 请求、无新文件） |
| 不存在的 `job_id:"run-deadbeef"` | **409**；`done:false`、`success:false`、`legacy_read_only:false`、`error:"parent_not_found"`；detail 含 `run-deadbeef`；无 `period_id`；六项快照完全不变 |
| 读取失败（在 events 目录创建 `broken.events.jsonl` 目录使 Job 解析读文件失败） | **409**；`done:false`、`success:false`、`legacy_read_only:false`、`error:"parent_resolution_failed"`；detail 含 `resolve parent job_id`；无 `period_id`；六项快照完全不变；随后移除故障目录 |
| 成功请求创建 kernel period 后，用其 `period_id` 续聊 | 成功请求 200 / `done:true` 并新增恰好 1 个 period 文件；续聊 → **409**、`done:false`、`success:false`、`legacy_read_only:false`、`error:"resume_not_supported"`、`period_id` 回显该 period、detail 含 `in-place kernel resume`；六项快照与成功请求后完全一致 |
| 空白 `job_id:"   "` | 视为未提供：**200**、`done:true`、`success:true`，正常新增 1 个 period 文件，不报 parent 错误 |
| 既有单个旧 period 测试（原 `http_chat_foundation_main_entry_controls_fail_closed_and_legacy_read_only`） | 保持通过：`409 legacy_read_only`、detail 含 `MissingKernelPayload`、旧文件字节完全不变、不新增 period；新代码未改写原测试断言 |

## 验证命令与读数

| 项 | 命令 | 结果 | 原始日志（项目目录 `evidence/`） |
|---|---|---|---|
| 全量测试 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH CARGO_NET_OFFLINE=true cargo test --all-targets` | **exit 0；61 套件全 ok；631 passed / 0 failed / 11 ignored**（上单 630 passed，本单新增 1 个真实二进制集成测试） | `rework_foundation2_cargo_test_all_targets.txt` |
| 主入口专项 | `cargo test --test foundation_main_path -- --nocapture` | **exit 0；3 passed / 0 failed**（新回归测试 + 既有成功/失败链测试 + 合成 HITL 四值测试） | `rework_foundation2_main_path.txt` |
| 行预算 | `python3 ci/check_line_budget.py --root .` | **exit 0；PASS ratchet held**（DATA-ONLY branches <= 10；334 long lines 仅 advisory；既有 8 个过期 waiver 非本单新增） | `rework_foundation2_line_budget.txt` |
| 最终状态 | `git rev-parse HEAD` / `git status --short` + 基线仓核对 | `76477673d36ea54ca53b933ae63f6a403e16508c`；工作树干净；其他仓干净 | `rework_foundation2_git_status.txt` |

## 仓库内文档

新增并提交 `docs/design/FOUNDATION-main-path-2026-12-30.md`，包含：

- 显式 `--runtime foundation` / `ANAPHASE_RUNTIME=foundation` 开关、默认 legacy、未知值启动 `exit 2`；
- foundation 模式必填配置（`session_events_path`、`mind_endpoint`、`tentacle_endpoint`、`reasoning_endpoint`、`tuck_endpoint`，缺失 503）及 FlowModus 路由输入；
- 部署层环境变量契约：`ANAPHASE_SAFETY_AUDIT_URL`（未配置/不可达/非 2xx/坏响应一律 Block，D2=A fail-closed）、可选 `ANAPHASE_SECURITY_GATE_TOKEN` 与 `ANAPHASE_SECURITY_GATE_URL` 覆盖；
- 续聊 `job_id` 解析边界与全部 409 错误码表（`parent_not_found` / `parent_ambiguous` / `parent_resolution_failed` / `parent_unreadable` / `legacy_read_only` / `resume_not_supported`）；
- 当前 opt-in 状态、旧 `run_cycle`/`pipeline` 未归档、旧 period 只读、kernel 续聊未实现的已知限制、安全边界（SD-03/SD-05 仍 OPEN）。

## 行预算登记（实测）

同一 pit `FOUNDATION-MAINPATH-02` 内按实测更新 `ci/baseline.toml`，未新增 pit，未手改 `ci/ratchet.gen.toml`（checker 按自身规则 RESTORE）：

- `src/foundation_entry.rs` seed **292 → 318 NOCL（+26）**，reason 写明父 `job_id` 解析三态 + 读取错误 + inspect 失败的 409 映射；
- `src/` 顶层 `[[split_window]]` allowance **1504 → 1530**，reason 写明 direct `src/` 实测 6377 → 6403（`4792 基线 + 1530 窗口 + 81 fix`）；
- 其余 seeds / fix_window / split_window 未变；`ci/ratchet.gen.toml` diff 为空。

## 改动范围（本次提交 `7647767`，4 files）

- 修改：`src/foundation_entry.rs`（父引用显式解析与 409 映射、顺序前移）、`tests/foundation_main_path.rs`（新真实二进制回归测试 + events 文件计数 helper）、`ci/baseline.toml`（实测 seed/allowance 更新）。
- 新增：`docs/design/FOUNDATION-main-path-2026-12-30.md`（设计/运维一页说明）。
- 未触碰：其他仓（主区 `anaphase-helix`、`helix-mind`、`helix-tentacle`、`Tuck`）、旧 `run_cycle`/`pipeline`、`ci/ratchet.gen.toml`、`docs/design/FOUNDATION-kernel-runtime-2026-12-30.md`。

## 不变量与边界核对

1. **不静默开新会话**：歧义、找不到、读取失败三种情况都在任何 LLM/Tuck/审计/Tentacle/FlowModus 请求和新文件创建之前返回 409；测试用六项前后快照证明零副作用。
2. **不冒充**：错误响应 `legacy_read_only:false`，`error` 分别为 `parent_ambiguous` / `parent_not_found` / `parent_resolution_failed`，不返回 `legacy_read_only` 或 `resume_not_supported`；`period_id` 不错误指向某个候选。
3. **保留既有拒绝语义**：唯一解析到旧 period 仍 `409 legacy_read_only`（`MissingKernelPayload`），文件字节不变；唯一解析到 kernel period 仍 `409 resume_not_supported`（带 `period_id`）；空白 `job_id` 仍按未提供处理（测试验证成功新 period）。
4. **单一解析来源**：没有另写一套匹配逻辑；直接复用既有 `session_events::resolve_period`、`ambiguous_error`、`not_found_error`，不改变 `resolve_one` 和 `jobs` 语义。
5. **控制点不绕**：父引用错误发生在 `health::gate_ok`、adapter 构造与模型调用之前；没有跳过安全门/HITL/审计/Tentacle 的成功路径改动。
6. **未验证/已知边界**：
   - `inspect_period` 失败映射到 `409 parent_unreadable` 已实现，但本次未单独构造“唯一解析成功但内核重放损坏”的集成用例（已有 `parent_resolution_failed` 真实读取失败用例覆盖解析层；该分支是防御映射）。
   - kernel period 续聊仍未实现（明确 `409 resume_not_supported`，非本单范围）；旧 period 只读；旧路径未删；SD-03/SD-05 仍 OPEN。
   - 仍使用本地契约兼容服务与合成凭据，无 live 生产服务、无付费 API key；`HttpSafetyAudit` 仍是部署层 env 契约。
7. **停止线**：未 push、未合并、未删旧路径；停在 lead 复核线，等验收指令。

## 原始证据索引

目录：`/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/`

- `rework_foundation2_cargo_test_all_targets.txt`（全量，631 passed，EXIT_CODE=0）
- `rework_foundation2_main_path.txt`（主入口专项，3 passed，EXIT_CODE=0）
- `rework_foundation2_line_budget.txt`（行预算 PASS，EXIT_CODE=0）
- `rework_foundation2_git_status.txt`（最终 HEAD/工作树/基线仓状态）