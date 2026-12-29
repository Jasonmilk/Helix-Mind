# Foundation 2.5 主路径切换就绪 — 实施计划（2026-12-30）

- **执行 owner**：db-agent；**验收 / 合并**：lead
- **基线**：`anaphase-helix rs@7647767`（干净 worktree：`/Users/jason/Developer/Jasonmilk/.foundation-main-path/anaphase-helix`，分支 `db-agent/foundation-switchover`）
- **依据**：`/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-foundation-2-5-switchover-2026-12-30.md`
- **工程哲学**：`JW-Zen 工程哲学-v4.md`（运行事实 > 确定性 > 事实单源 > 职责单一 > 解耦 > 复用 > 按需 > 极致节能）

## 结论先行

采取 **新 period + 父子 lineage + 从既有 journal 确定性抽取历史** 实现续聊；不延长已完成 period、不建第二 store。响应继续使用 Foundation 2 既有字段并补齐 `memory`（复用既有 `run_cycle::memory_summary` 单一拼装）；Foundation 响应的 `job_id` 作为真实消费端下一轮锚点返回**唯一 period_id**（附加 `replay_job_id` 保留派生 digest），使同文本重复轮次也不会歧义。identity/工具目录抽成库内共享模块，legacy 与 Foundation 共用同一拼装和降级边界，并把降级原因写入 journal observation 与响应报告。另修不读改 `main.rs` 预检行为，仅澄清文档并补 `parent_unreadable` 独立测试。

## 优先级与判据

| 优先级 | 工作项 | 判据 / 阈值 | 测量命令 | 处置 |
|---|---|---|---|---|
| P1 | kernel 续聊：唯一 kernel period → 新 period + `ContinuationRecorded` lineage + 历史上下文注入，支持三轮 | 真实二进制 `/v1/chat` 首轮→用返回 `job_id` 第二轮→第三轮均 200；三轮模型请求都含 identity/gene lock、工具目录、当前轮前序用户/助手摘要；journal 有 `resume_from` lineage 行且所有新行带 `data.kernel` schema 1；新 period replay 与 live state 全等；旧 legacy period 仍 409 且文件字节不变 | `cargo test --test foundation_main_path -- --nocapture`；`cargo test --all-targets` | 任一失败 → 停止，不交付；不得删弱断言 |
| P1 | 拒绝边界零副作用：歧义/不存在/读取失败/`parent_unreadable` 各自具名 409 | 错误码准确（`parent_ambiguous`/`parent_not_found`/`parent_resolution_failed`/`parent_unreadable`）；拒绝前后 events 文件数、LLM/Tuck/审计/Tentacle/FlowModus 请求数不变；`parent_unreadable` 有独立测试 | 同上 | 同上 |
| P1 | 真实消费端字段 parity：最终帧 `job_id`（唯一 period 锚点可续）、`reply`、`model`、`memory`（JSON 字符串，含 `nodes`/`newest`/`tools`） | 对 Foundation SSE 最终帧按 `Cellrix/live-agent` 源码解析语义（只读对照 `memory_of`/`tools_of`/`job_of`/`model_of`/`reply_of`）断言解析成功：`memory` 为字符串、`nodes` 为整数、`tools` 数组项含 `tool/ok/ms`；第二轮请求用首轮 `job_id` 成功续聊；`reply`/`model` 非空 | 与 P1 同一测试 + 全量测试 | 若某字段无法从既有单一来源补齐 → 停下给 lead 选项；不得静默缺字段 |
| P1 | identity + Tentacle 工具目录共享来源 | 从 `main.rs` 抽出共享模块，legacy 行为与既有单测保持；Foundation 构造 `HttpReasoningAdapter` 传入该 system prompt；工具目录来自 `GrpcTentacleAdapter::list_tools` + 既有内置工具拼装（不硬编）；gene lock 读取失败/Tentacle 清单失败沿用 legacy 降级，但原因写入 journal `identity_assembled` 观察 + 响应 `identity_degraded`；测试断言模型请求含 gene lock 身份与 mock Tentacle manifest 工具名/签名 | `cargo test --all-targets`；新增真实二进制测试 | 探测失败但正确降级并记录算通过；探测失败导致请求崩溃或静默丢失算失败 |
| P2 | 文档与行预算 | 更新 `docs/design/FOUNDATION-main-path-2026-12-30.md`：续聊语义/lineage/历史注入边界/live-agent 字段表/Tuck TCP 预检限定/旧 period 只读/未覆盖项；`ci/check_line_budget.py --root .` exit 0；按实测登记预算（`ci/ratchet.gen.toml` 不手改） | `python3 ci/check_line_budget.py --root .` | 预算 fail → 按既有规则登记实测预算后复跑；仍 fail 则停 |
| P2 | 交付证据与范围 | 原始日志存 `evidence/foundation_switchover_*.txt`；报告含一页方案/现状、live-agent 字段对照、真实二进制读数、预算、范围清单、未验证项；最终 `git status --short` 干净（提交后）且四仓状态只读核对 | `cargo test --all-targets` 等全量输出重定向保存 | 不 push、不合并、不切默认、不删旧 `run_cycle`/`pipeline`、不改其他仓 |

## 设计要点（How）

1. **续聊模型**：每次 `/v1/chat` 仍创建独立 period（新 `period_id` + 新 input 的派生 `job_id`），在 journal 写 `ContinuationRecorded { parent_period_id }`（映射既有 `EventType::ContextInject`，行 `data.resume_from` 为父 period_id，`data.kernel.schema=1`），从而 `/v1/sessions` 既有 `resume_from` 分组/lineage 读取自然工作。`JobState` 增加 `parent_period_id`（serde default），`DigestView` 末尾加 `skip_serializing_if=None` 字段：旧 period（None）摘要字节不变，旧 checkpoint 兼容；新 period 摘要包含 lineage。
2. **历史注入**：只从既有 `SessionEventStream` 的 kernel journal replay 读取祖先链（最多 8 轮，每字段最多 800 字符，按父→根收集后反转为时间正序），拼接历史块进入 plan/continue/final prompt；不把历史写入新 kernel state/第二 store；父 journal 已脱敏，复制到 prompt 不改原字节。`resolve_period` 唯一解析 + `inspect_period` 重放失败仍 `parent_unreadable` 409，零副作用。
3. **响应兼容**：`TaskReport` 增加 `memory_summary`（由 `run_cycle::memory_summary(&nodes,&evidence)` 生成）与 `identity_degraded`、`parent_period_id`；`report_payload` 输出 `memory`（顶层 JSON 字符串）、`job_id` = `period_id`（唯一续聊锚点）、`replay_job_id` = 派生 digest、`parent_period_id`、`identity_degraded`，保留既有 `period_id`/`reply`/`model`/`route` 等字段。SSE 仍单帧 `data: <payload>\n\n`，与 live-agent 只认 `data:` 行及字段解析一致。
4. **identity 共享**：新增库模块 `src/identity_prompt.rs`（从 `src/main.rs` 原样迁移拼装函数/常量和单测）；返回 `IdentityAssembly { text, degraded, tools }`；legacy 只取 `text` 保持行为，Foundation 同时把 `degraded` 写入 journal `IdentityAssembled`（observation，不影响 DigestView）并随响应报告返回。探测失败不改变 legacy 降级（省略该段/回退内置工具），但显式记录原因。
5. **Tuck TCP 预检限定**：保留 `main.rs` 分流前 `health::gate_ok` 的既有 503 行为；文档写明“父引用零副作用”从主入口 Tuck TCP 可达后起算；不新增/删减探测。

## 停止线

- 任一项 P1 判据不达标，或出现静默降级/旧 period 字节被改/控制链断言被削弱 → 停止并报告。
- 需要修改 `Cellrix` 或其他仓、需要真实凭据/付费外网、需要切默认或归档旧内核 → 停下等 lead。
- 完成后只提交本地 worktree 分支，不 push、不合并，交付后停下等验收。