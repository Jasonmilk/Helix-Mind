# Foundation 第 2.5 单：主路径切换就绪 — 方案与现状（2026-12-30）

## 一句话结论

显式 Foundation 模式的真实 `POST /v1/chat` 现在支持 kernel period 连续多轮续聊（新 period + 父子 lineage + 既有 journal 确定性历史），模型系统提示恢复 legacy 等价的 L0 身份与 L1 Tentacle 工具目录，SSE/JSON 响应补齐 `Cellrix/live-agent` **直接 chat 路径**读取字段（会话列表恢复路径有已登记缺口，见下）；旧 legacy period 仍只读字节不变，默认仍是 legacy，旧 `run_cycle` / `pipeline` 未归档。改动只提交在本地 worktree 分支 `db-agent/foundation-switchover`（原提交 `fe9e636560d951c6ff47561b8ef3ce19e414203d`，2026-12-30 返修见 `REPORT-foundation-2-5-contract-rework-2026-12-30.md`），未 push、未合并，停在 lead 验收线。

## 续聊实现选择与 lineage 语义

- **选择**：不延长已完成 period，也不建第二 store；每次续聊由 `foundation_entry` 唯一解析父 period 后启动一个**新 period**，在自身 journal 写入 `ContinuationRecorded { parent_period_id }`（kernel 事件 kind `continuation_recorded`，映射既有 `context/inject` 事件类型，行顶层 `data.resume_from` = 父 period id），使既有 `session_events` 分组/lineage 读取直接工作。
- **状态与重放**：`JobState.parent_period_id: Option<String>`；旧 period 为 `None`，`DigestView` 使用 `skip_serializing_if` 保持旧摘要字节兼容。新 period 的 `Kernel::replay` 与 checkpoint 校验继续成立；重放状态包含 `parent_period_id`、终态与回复。
- **响应锚点**：本轮响应 `job_id` = 本轮新 period 的唯一 `period_id`，作为 live-agent 下一轮 `job_id` 锚点（重复相同 message 也不歧义）；原派生 digest 保留在 `replay_job_id`，`period_id` 保留不变。
- **旧 legacy period**：继续 `409 legacy_read_only`（`MissingKernelPayload`），不补写 `data.kernel`、不修改字节；空白 `job_id` 仍视为未提供、正常新开 period；找不到/歧义/读取失败/`parent_unreadable` 均具名 409。

## 历史注入边界

- 只从既有 `SessionEventStream` 的 kernel journal 沿 `parent_period_id` 祖先链 replay 读取（`runtime::period::conversation_history`），不写新 kernel state、不建第二份会话/状态/证据。
- 上限：最近 8 轮（`MAX_HISTORY_TURNS=8`），每轮用户/助手字段各最多 800 字符（`HISTORY_TURN_CHARS=800`）；祖先遍历最多 32 次；循环、非 kernel 祖先、读取/重放失败统一失败并映射 `parent_unreadable`。
- 历史块按时间正序（oldest first）拼入 plan / continue / final prompt；父 journal 已脱敏，读取不改其字节。

## 模型 identity 与工具目录来源

- 新增 `src/identity_prompt.rs`，从 legacy `main.rs` 原样抽出共享拼装：gene lock（L0 身份 + `Lineage Name` 指令）、Tentacle `list_tools` manifest 工具目录（L1）、内置工具、source discipline、runtime environment。legacy 与 Foundation 共用这一单一来源，prompt 不硬编工具列表。
- Foundation 将拼装结果传入 `HttpReasoningAdapter` 作为系统提示；同时构造 `IdentityObservation { degraded, identity_chars, tool_count, tools }` 写入 kernel `IdentityAssembled` 事件（kind `identity_assembled`，observation-only，不参与 DigestView），并把 `degraded` 作为响应 `identity_degraded` 返回。
- 探测失败沿用 legacy 降级边界（省略缺失段、回退内置工具/源纪律，不崩溃），但显式记录原因（`gene_lock_not_configured` / `gene_lock_unreadable: ...` / `gene_lock_empty: ...` / `tentacle_endpoint_not_configured` / `tentacle_endpoint_empty` / `tentacle_tools_unavailable: ...` / `tentacle_tools_empty`）。

## 真实消费端字段对照（直接 chat 路径；`Cellrix/live-agent` 只读源码，commit `31487526735cd503bc000ef7e30f3cc0f0107b57`）

> 接口契约见仓库 `docs/decisions/ADR-0057-foundation-chat-contract.md`（Proposed，待 lead 验收）。本表仅覆盖直接 chat 路径；`/v1/sessions` 列表恢复路径与缺口见下方“未覆盖项”，不能表述为完整 live-agent 兼容。

| live-agent 解析函数 | Foundation 响应字段 | 语义与实测 |
|---|---|---|
| `job_of` | 顶层 `job_id` 字符串 | 本轮新 period 的唯一 `period_id`，可直接回传下一轮；`replay_job_id` 保留派生 digest |
| `reply_of` | 顶层 `reply` 字符串 | 助手最终回复（`delta` 兼容字段仍在） |
| `model_of` | 顶层 `model` 字符串 | 路由/配置解析的模型名（测试为 `mock-model`） |
| `memory_of` | 顶层 `memory` **JSON 字符串** | 解析后含 `nodes`（整数）、`newest`（可选 ISO，无则 `-`）、`colloid`、`tools`；显示 `记忆 1 · -` |
| `tools_of` | `memory` 内 `tools` 数组 | 每项含 `tool` / `ok` / `ms` / `source`；显示 `numbers ✓ 1ms` |

`memory` 摘要由既有单一来源 `run_cycle::memory_summary(nodes, evidence)` 生成，不新增第二份摘要逻辑。SSE 保持单帧 `data: <JSON>\n\n`。

## 旧 period 只读、主入口预检限定与未覆盖项

- **主入口 Tuck TCP 预检限定**：真实主入口分流前仍先做既有 `health::gate_ok` TCP 探测；Tuck 不可达时先返回既有 `503 {"error":"tuck unreachable", ...}`，这不是 HTTP 安全门请求。父引用“零副作用”的精确范围是 Tuck TCP 可达之后：不新增/改写事件文件，不产生 LLM/HTTP 门/审计/FlowModus 请求，不执行 Tentacle 行动，不新建 period。
- **未覆盖 / 未验证**：本单未实现跨进程崩溃续跑或并发抢占；未在本机启动 `Cellrix/live-agent` 进程做两轮进程级联调。**直接 chat 路径**已用其源码解析器语义对真实二进制响应逐字段断言（三轮 + 重复输入回归）；**`/v1/sessions` 恢复路径未验证且有缺口**：`/v1/sessions` 条目的 `job_id` 仍是派生摘要、`period_id` 才是身份，`Cellrix/live-agent` 的 `fetch_session_jobs` / `resume_session` 当前取摘要 `job_id` 作锚点，Foundation 下同一输入重复执行会产生多个共享该摘要的 period，回传 `/v1/chat` 得到 `409 parent_ambiguous`；消费者恢复 Foundation 会话应优先用 `period_id` 作为锚点。本返修不改 `Cellrix`；SD-03 / SD-05 仍 OPEN；测试使用本地契约服务与合成凭据，无付费 API key、无 live 生产服务。
- **不变量**：默认仍 legacy；旧 `run_cycle` / `pipeline` 未删未归档；不修改其他仓；不 push、不合并。