# Foundation 2.5 主路径切换就绪 — 证明报告（2026-12-30）

> **返修更正（2026-12-30 后续，见 `REPORT-foundation-2-5-contract-rework-2026-12-30.md`）**：本报告结论中“live-agent 字段兼容”仅指**直接 chat 路径**；未覆盖 `/v1/sessions` 列表恢复路径。该路径的 `job_id` 仍是派生摘要、`period_id` 才是身份；`Cellrix/live-agent` 的 `fetch_session_jobs` / `resume_session` 取 `/v1/sessions.job_id`，Foundation 重复输入下可能得到 `parent_ambiguous`；消费者恢复应优先用 `period_id`。本单未改 `Cellrix`，未做进程级联调；接口契约以仓库 ADR-0057（Proposed）为准。

结论：**显式 Foundation 模式的真实 `/v1/chat` 已支持 kernel period 连续多轮续聊、identity/工具目录提示与直接 chat 路径的 live-agent 字段读取，旧 legacy period 仍只读字节不变，默认仍 legacy**。已在本地 worktree 分支提交并停在 lead 验收线；未 push、未合并、未改其他仓、未归档旧 `run_cycle` / `pipeline`。

## 基线、计划与提交

| 项 | 值 |
|---|---|
| Handoff | `/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-foundation-2-5-switchover-2026-12-30.md` |
| 工程哲学 | `/Users/jason/Developer/Jasonmilk/临时资料存放/JW-Zen 工程哲学-v4.md` |
| 计划 | `/Users/jason/Doubao/chats/2026-12-30/new-chat/PLAN-foundation-main-path-switchover-2026-12-30.md` |
| 方案/现状 | `/Users/jason/Doubao/chats/2026-12-30/new-chat/FOUNDATION-main-path-switchover-2026-12-30.md` |
| 工作树 / 分支 | `/Users/jason/Developer/Jasonmilk/.foundation-main-path/anaphase-helix` · `db-agent/foundation-switchover` |
| 基线（父提交） | `76477673d36ea54ca53b933ae63f6a403e16508c`（`anaphase-helix rs@7647767`） |
| 本次提交 | `fe9e636560d951c6ff47561b8ef3ce19e414203d` |
| 最终状态 | worktree 干净；主区 `anaphase-helix rs@7647767`、`helix-mind rs@9099468`、`helix-tentacle rs@afc3ebd`、`Tuck rs@b2389ce`、只读参考 `Cellrix/live-agent rs@3148752` 均干净未触碰 |

## 代码改动摘要（16 个文件）

- **续聊（新 period + lineage）**：`src/runtime/mod.rs` 增加 `Continuation` 与 `run_task_with_continuation`；`src/runtime/main_path.rs` 在 `kernel.start` 后写 `ContinuationRecorded { parent_period_id }`、`IdentityAssembled { observation }` 再打 `job_started` checkpoint，并用历史块调用 plan/continue prompt；`src/kernel/state.rs` 增加 `parent_period_id`、`ContinuationRecorded` / `IdentityAssembled` 事件与 `IdentityObservation`，`DigestView` 条件字段保持旧 checkpoint 摘要字节不变；`src/kernel/engine.rs` 增加 `record_continuation` / `record_identity_assembled`；`src/kernel/journal.rs` 把 continuation 映射为 `context/inject` 且行顶层 `data.resume_from` 写父 period id，把 identity observation 写入事件行。
- **历史抽取**：`src/runtime/period.rs` 增加 `conversation_history`：仅从既有 kernel journal 祖先链 replay 读取，最多最近 8 轮、每字段 800 字符、祖先遍历上限 32；循环/非 kernel 祖先/坏链报错，由入口映射 `parent_unreadable`。`src/runtime/prompt.rs` 增加可选历史块与 `*_with_history` 变体（无历史输出与原函数一致；删除未使用的 `continue_prompt` wrapper）。
- **入口与字段兼容**：`src/foundation_entry.rs` 把唯一解析的 kernel period 转为新 period 续聊（不再返回 `resume_not_supported`），旧 legacy 仍 `legacy_read_only`，`inspect_period` / 历史抽取错误均 `parent_unreadable`；调用共享 identity 拼装并传 `IdentityObservation`；响应 `job_id` 为唯一 `period_id` 锚点，新增 `replay_job_id`、`parent_period_id`、`memory`（JSON 字符串，来自 `run_cycle::memory_summary` 单一来源）、`identity_degraded`。
- **identity/工具共享模块**：新增 `src/identity_prompt.rs`，从 `src/main.rs` 抽出 `build_identity_block`、`append_builtin_tools`、`push_tools_block`、`SOURCE_DISCIPLINE`、`lineage_name_of` 及单测，返回 `IdentityAssembly { text, degraded, tools }`；legacy `main.rs` 改为消费共享模块 `.text` 保持既有行为。
- **测试与文档**：`tests/common/mod.rs` 的 `MockTentacle` 支持注册 manifest（`with_manifest`）与 `manifest_calls()` 计数；`tests/foundation_main_path.rs` 新增 live-agent 源码语义解析辅助、三轮续聊契约测试、`parent_unreadable` 独立零副作用测试，并更新既有续聊边界测试（原 kernel `409 resume_not_supported` 断言改为成功续聊）；仓库 `docs/design/FOUNDATION-main-path-2026-12-30.md` 更新续聊/lineage/历史边界/identity 来源/live-agent 字段表/`parent_unreadable`/Tuck TCP 预检限定/旧 period 只读/未覆盖项；`ci/baseline.toml` 按实测登记预算（未手改 `ci/ratchet.gen.toml`）。

## 真实二进制 `/v1/chat` 实测读数

测试均启动真实 `anaphase` 二进制（`--runtime foundation`、临时 config/events 目录、合成 `ANAPHASE_SECURITY_GATE_TOKEN`、本地 Mind/Tentacle/LLM/FlowModus/Tuck/Audit 契约兼容替身，无付费 API key）。

### 1. 三轮 kernel 续聊 + identity/工具 + live-agent 契约（SSE）

用例：`http_chat_foundation_three_turn_continuation_identity_tools_and_live_agent_contract`（`tests/foundation_main_path.rs`）

- **环境**：临时 `gene_lock.md` 含 `Lineage Name: Kestrel`；MockTentacle 注册 `numbers` manifest（签名 `numbers(expression)`，描述 `test arithmetic`，tags `fixture`）。
- **首轮** `{"message":"What is 7 + 7?"}` → HTTP 200，SSE 单帧 `data:`，`done:true`、`success:true`；`job_id == period_id`、`parent_period_id:null`、`identity_degraded:[]`；按 `Cellrix/live-agent` 解析函数语义读取：`job_of == period_id`、`reply_of == "The answer is 14."`、`model_of == "mock-model"`、`memory_of == "记忆 1 · -"`、`tools_of == "numbers ✓ 1ms"`；`memory` JSON 解析出 `nodes=1`、`tools[0]={tool:"numbers", ok:true, ms:1}`。模型请求含 `[identity — gene lock, immutable]`、`Lineage Name: Kestrel`、`[identity directive — you are Kestrel`、`[tools available`、`tool numbers(expression) — test arithmetic`、`builtin: memory_search`；不含前序对话块。Journal 所有行 `data.kernel.schema == 1`，含 `identity_assembled` 行（`degraded:[]`、`tools:["numbers"]`、`tool_count:1`）与 `job_completed`。
- **第二轮** `{"message":"Now add one more to that","job_id": period1}` → HTTP 200，`done:true`；新 `period_id` != 第一轮，`job_id == 新 period_id`，`parent_period_id == period1`；live-agent 五项解析同首轮成功。模型请求新增 `[previous conversation — from session event journal, oldest first]`，含 `User: What is 7 + 7?` 与 `Assistant: The answer is 14.`，不含本轮当前消息重复。Journal 含 `continuation_recorded` 行且 `data.resume_from == period1`、事件 `parent_period_id == period1`；`Kernel::replay` 成功：`status=Completed`、`parent_period_id=Some(period1)`、`reply=Some("The answer is 14.")`，checkpoint 含 `job_started`。
- **第三轮** `{"message":"And one more after that","job_id": period2}` → HTTP 200，`done:true`；新 `period_id`、`job_id == period_id`、`parent_period_id == period2`；live-agent 解析成功。模型请求历史同时含前两轮用户文本（`User: What is 7 + 7?` 位于 `User: Now add one more to that` 之前，oldest-first）与助手回复。`Kernel::replay` 成功且 `parent_period_id == period2`。
- **会话分组**：`session_events::list_periods` + `group_into_conversations` 把三个 period 归到以第一轮 period 为 root 的同一会话。Mind 查询覆盖三轮消息。
- **旧 legacy period（同测试）**：构造仅 `TurnStart/TurnEnd` 无 `data.kernel` 的旧 period，POST 带其 `job_id` → **409**、`error:"legacy_read_only"`、`legacy_read_only:true`、detail 含 `MissingKernelPayload`；旧文件字节前后完全一致；LLM 请求数与 Tentacle 执行 trace 数不变。

### 2. `parent_unreadable` 独立测试

用例：`http_chat_parent_unreadable_is_named_409_with_zero_side_effects`

- 构造唯一可解析但 kernel schema=999 的 period（`data.kernel.schema` 损坏）→ POST 带其 `job_id` → **409**；`runtime:"foundation"`、`done:false`、`success:false`、`legacy_read_only:false`、`error:"parent_unreadable"`、`period_id == <bad period>`；`detail` 含 `UnsupportedSchema`（`inspect referenced period <pid>: UnsupportedSchema { seq: 0, schema: 999 }`）。
- 请求前后 7 项快照完全一致：events 文件数、LLM 请求数、Tuck HTTP 安全门请求数、安全审计请求数、FlowModus 请求数、Tentacle `list_manifests` 调用数、Tentacle 执行 trace 数。该用例的 Tuck mock 可达（真实主入口先做既有 TCP 预检），证明拒绝发生在 foundation 内所有副作用之前。

### 3. 既有控制链与探针回归

- `http_chat_foundation_main_entry_controls_fail_closed_and_legacy_read_only`：成功链 + Tuck 401/403/503/reject + 审计 reject/HTTP 500 + 高风险 HITL + A→B→A 早停 + 旧 legacy period `409 legacy_read_only` 与字节不变全部保持；新增 identity 探测降级断言：未配 gene lock 且 Tentacle manifest 为空时响应 `identity_degraded` 含 `gene_lock_not_configured` 与 `tentacle_tools_empty`，journal `identity_assembled` 的 `degraded` 与响应一致，LLM 请求仍含 `builtin: memory_search` 与 `[source discipline — no silent guessing]`，响应 `job_id == period_id`。
- `http_chat_rejects_unresolvable_parent_job_ids_and_kernel_resume`：歧义 `parent_ambiguous`、不存在 `parent_not_found`、读取失败 `parent_resolution_failed` 均具名 409 且零副作用；空白 `job_id` 仍正常新开 period；原 kernel period 409 断言已改为成功续聊（`done:true`、`parent_period_id` 指向父、新 `period_id`、新 `job_id`、事件文件 +1）。
- `runtime_hitl_outcomes_keep_closed_set_and_only_allow_executes`：HITL 四值闭集保持通过。
- 原有 `src/identity_prompt.rs` 单测（内置工具、source discipline、Lineage Name 解析）与全量原有测试保持通过。

## 真实消费端字段对照（仅直接 chat 路径；只读参考 `Cellrix/live-agent/src/main.rs`）

> 本表只证明直接 chat 路径（`/v1/chat` 响应字段解析）。`/v1/sessions` + `resume_session` 恢复路径未验证且有已知缺口，见下方“未验证项”与 ADR-0057。

| live-agent 解析语义 | Foundation 响应 | 实测/状态 |
|---|---|---|
| `job_of`: 顶层 `job_id` 字符串，下一轮回传 | `job_id` = 唯一 `period_id`；`replay_job_id` = 派生 digest | ✅ 三轮均解析成功且用返回 `job_id` 续聊成功 |
| `reply_of`: 顶层 `reply` 字符串 | 顶层 `reply`（同时保留 `delta`） | ✅ `"The answer is 14."` |
| `model_of`: 顶层 `model` 字符串 | 顶层 `model` | ✅ `"mock-model"` |
| `memory_of`: `memory` 为 **JSON 字符串**，取 `nodes`（u64）与 `newest`（ISO 取 `T` 后前 5 字符，无则 `-`），显示 `记忆 {nodes} · {clock}` | `memory` = `run_cycle::memory_summary` 生成的 JSON 字符串（含 `nodes`/`newest`/`colloid`/`tools`） | ✅ 解析出 `记忆 1 · -`；`nodes=1` |
| `tools_of`: 解析 `memory.tools[]` 的 `tool`/`ok`/`ms`，输出 `<tool> ✓/✗ <ms>ms` | `memory.tools[]` 含 `tool`/`ok`/`ms`/`source` | ✅ 解析出 `numbers ✓ 1ms` |
| SSE 读取：只认 `data:` 行 | `Accept: text/event-stream` 返回单帧 `data: <JSON>\n\n` | ✅ `single_data_frame` + 五个解析函数成功 |

**未验证项**：本单未在本机启动 `Cellrix/live-agent` 进程做两轮进程级联调（也未修改 `Cellrix`）；上表为真实二进制 `/v1/chat` 响应按其源码解析器/字段契约逐项断言的结果，**仅覆盖直接 chat 路径**。`/v1/sessions` 恢复路径未验证：`/v1/sessions` 的 `job_id` 仍是派生摘要、`period_id` 才是唯一身份；`Cellrix/live-agent` 的 `fetch_session_jobs` / `resume_session` 当前把 `/v1/sessions.job_id` 设为锚点，Foundation 下同一输入重复执行会产生多个共享该摘要的 period，回传 `/v1/chat` 得到 `409 parent_ambiguous`；消费者恢复 Foundation 会话应优先用 `period_id` 作锚点。不得把上述直接 chat 结论表述为完整 live-agent 兼容。

## 命令与原始日志

日志目录：`/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/`

| 项 | 命令 | 结果 | 原始日志 |
|---|---|---|---|
| 全量测试 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH CARGO_NET_OFFLINE=true cargo test --all-targets` | **exit 0；61 套件；634 passed / 0 failed / 11 ignored**（上单 631 passed；+2 真实二进制集成测试，+1 自 `main.rs` 迁入 `identity_prompt.rs` 的 identity 单测） | `foundation_switchover_cargo_test_all_targets.txt` |
| 主入口专项 | `cargo test --test foundation_main_path -- --nocapture` | **exit 0；5 passed / 0 failed** | `foundation_switchover_foundation_main_path.txt` |
| 行预算 | `python3 ci/check_line_budget.py --root .` | **exit 0；PASS ratchet held**；DATA-ONLY branches <= 10；342 long lines 仅 advisory；8 个过期 waiver 为既有项；ratchet 检查后 RESTORED（未修改） | `foundation_switchover_line_budget.txt` |
| 最终提交/仓库状态 | `git status --short`、`git rev-parse HEAD`、各仓 `git status --short` | worktree 干净；各仓干净未触碰 | `foundation_switchover_git_status.txt`、`foundation_switchover_commit.txt` |

## 行预算登记（实测，同一 pit `FOUNDATION-MAINPATH-02`）

更新 `ci/baseline.toml`；未新增 pit；**未手改 `ci/ratchet.gen.toml`**（diff 为空）：

| 目标 | 变更 |
|---|---|
| `src/identity_prompt.rs` | 新增 seed：ncloc 221 |
| `src/foundation_entry.rs` | seed 318 → 337（+19） |
| `src/runtime/main_path.rs` | seed 253 → 276（+23） |
| `src/runtime/mod.rs` | seed 320 → 351（+31） |
| `src/runtime/period.rs` | seed 57 → 123（+66） |
| `src/runtime/prompt.rs` | seed 94 → 109（+15） |
| `src/kernel/engine.rs` | seed 185 → 204（+19） |
| `src/kernel/journal.rs` | seed 296 → 311（+15） |
| `src/kernel/state.rs` | seed 546 → 584（+38） |
| `src/lib.rs` | fix_window cap 6 → 7（新增 `pub mod identity_prompt;`，44 → 45） |
| `src/`（顶层） | split_window allowance 1530 → 1582（direct `src/` 实测 6403 → 6455） |

`src/main.rs` 因 identity 拼装迁出而下降（当前 1020 NOCL，未触碰其 waiver；旧窗口仍在范围内）。`ci/ratchet.gen.toml` 未修改。

## 改动范围（提交 `fe9e636560d951c6ff47561b8ef3ce19e414203d`，16 files）

- 修改：`ci/baseline.toml`、`docs/design/FOUNDATION-main-path-2026-12-30.md`、`src/foundation_entry.rs`、`src/kernel/{engine,journal,mod,state}.rs`、`src/lib.rs`、`src/main.rs`、`src/runtime/{main_path,mod,period,prompt}.rs`、`tests/common/mod.rs`、`tests/foundation_main_path.rs`。
- 新增：`src/identity_prompt.rs`。
- **未触碰**：其他仓（`anaphase-helix` 主区、`helix-mind`、`helix-tentacle`、`Tuck`、只读参考 `Cellrix/live-agent`）、旧 `run_cycle` / `pipeline`、`ci/ratchet.gen.toml`、默认 runtime（仍 legacy）。

## 不变量与停止线核对

1. **控制链不退化**：Mind、FlowModus/单凭据路由、Tuck 安全门（401/403/503/200 拆分）、D2=A 审计 fail-closed、HITL 四值闭集、A→B→A 早停、身份标签、证据/账本/session 语义全部保持；未删弱既有断言。
2. **单源与只读**：历史只来自既有 kernel journal；不建第二 store；旧 legacy period 只读字节不变；新 period replay/checkpoint 成立。
3. **不切默认、不归档**：默认仍 legacy；旧 `run_cycle` / `pipeline` 未删未归档。
4. **范围**：未实现 SD-03/SD-05 策略本体，不新增权限承诺；未改其他仓；无真实凭据/付费 API key/live 生产访问。
5. **停止线**：未 push、未合并；停在本地分支 `db-agent/foundation-switchover` 等 lead 验收。