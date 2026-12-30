# Foundation 第 2.5 单验收：主路径切换就绪（2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（**显式 opt-in 的主路径切换就绪切片；默认仍为 legacy，旧内核尚未归档**）
- **执行 owner**：db-agent；**独立验收 / 返修判定 / 归档**：lead
- **交付**：`fe9e636560d951c6ff47561b8ef3ce19e414203d`（续聊、identity/工具目录、消费端字段）+ `41a9877bf7c221dd20c674900c9a7317fd63b798`（ADR-0057、恢复口径与断言）；基线 `anaphase-helix rs@7647767`（Foundation 2 已验收）；**fast-forward 合入 `anaphase-helix rs@41a9877`**。分支 `db-agent/foundation-switchover` 保留；worktree 已移除。
- **依据**：[Foundation 2.5 交接单](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-foundation-2-5-switchover-2026-12-30.md)、[Foundation 2 验收记录](foundation-main-path-acceptance-2026-12-30.md)、Accountable 2026-12-30 的路线与“优先级你来决定”。
- **未 push**；`helix-mind`、`helix-tentacle`、`Tuck` 源码未改动。
- **ADR 状态**：`ADR-0057` 已于 2026-12-30 由 Accountable 确认转 **Active**（lead 验收通过、跨仓 consumer alignment 已完成；`anaphase-helix rs@56dad94`）。本报告其余处出现的 `Proposed` 为验收当时状态、保留为历史。

## 结论

Foundation 模式真实 `POST /v1/chat` 的**直接 chat 路径**现已支持 kernel period 连续三轮续聊、从既有 journal 确定性抽取历史、恢复 legacy 等价的 identity 与 Tentacle 工具目录，并补齐 `Cellrix/live-agent` 直接 chat 路径读取的字段；旧 legacy period 仍只读字节不变，默认仍是 legacy，旧 `run_cycle`/`pipeline` 未归档。

**本单仍不等于“默认切换就绪 / 旧内核可归档”**：真实 E2E 尚未做；`/v1/sessions` 的会话恢复路径当时仍有消费端缺口（后续已由 Cellrix 小单关闭）；ADR-0057 当时为 Proposed、现已由 Accountable 确认转 Active。默认切换与旧内核退役留待 Foundation 3 → 真实 E2E 后按 lead/Accountable 决定。

## 交付内容（实际合入）

- **续聊**：每次续聊解析唯一父 period 后启动新 period，在其 journal 写入 `ContinuationRecorded { parent_period_id }`（行顶层 `data.resume_from`），`JobState.parent_period_id` 进 replay/checkpoint；历史仅从既有 kernel journal 祖先链确定性抽取（最近 8 轮、用户/助手字段各 800 字符、祖先遍历上限 32），不建立第二 store；旧 legacy period 不改写。实现见 [`src/runtime/main_path.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/runtime/main_path.rs)、[`src/runtime/period.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/runtime/period.rs) 与 [`src/kernel/state.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/kernel/state.rs)。
- **identity / 工具目录共享**：新增 [`src/identity_prompt.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/identity_prompt.rs)，legacy 与 Foundation 共用 gene lock + Tentacle manifest + 内置工具 + source discipline 的拼装；Foundation 将结果作为 system prompt，降级原因写入 `identity_assembled` 事件并随响应 `identity_degraded` 返回。
- **响应字段**：Foundation `/v1/chat` 成功响应的 `job_id` 为唯一 `period_id`（续聊锚点），`replay_job_id` 保留 `derive_job_id(input)` 摘要；新增 `parent_period_id`、`memory`（既有 `run_cycle::memory_summary` 的 JSON 字符串）等字段；SSE 单帧与 JSON 响应同构。实现见 [`src/foundation_entry.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/foundation_entry.rs)。
- **ADR / 文档**：新增 [`docs/decisions/ADR-0057-foundation-chat-contract.md`](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0057-foundation-chat-contract.md)（Proposed）并登记索引；更新 [`docs/design/FOUNDATION-main-path-2026-12-30.md`](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/design/FOUNDATION-main-path-2026-12-30.md)，写明字段契约、legacy 差异、两条恢复路径、`/v1/runtime/period` 的 `input`/`parent_period_id` 只读契约及已知缺口。
- **测试**：真实二进制三轮续聊、重复相同输入、`replay_job_id` 断言、`/v1/sessions` 字段对照、`/v1/runtime/period` 字段、`parent_unreadable` 零副作用与原有控制链回归。

## 独立验证读数

| 判据 | 结果 | 证据 |
|---|---|---|
| `cargo test --all-targets`（最终，`41a9877`） | **exit 0；61 suites；634 passed / 0 failed / 11 ignored** | [lead final log](assets/foundation-main-path-switchover-2026-12-30/lead-independent-cargo-test-all-targets-final.txt) |
| 主入口专项（最终） | **5 passed / 0 failed**（三轮续聊 + 重复同输入 + `parent_unreadable` + 原控制链 + 合成 HITL） | [db-agent final spec](assets/foundation-main-path-switchover-2026-12-30/rework_foundation25_foundation_main_path.txt) |
| `python3 ci/check_adr_refs.py` | **exit 0；503 处引用全部可解析（裸跨仓 0 / 悬空节号 0 / 未知仓 0）** | [lead ADR refs](assets/foundation-main-path-switchover-2026-12-30/lead-independent-adr-refs.txt) |
| `python3 ci/check_line_budget.py --root .` | **exit 0；PASS ratchet held** | [lead final line budget](assets/foundation-main-path-switchover-2026-12-30/lead-independent-line-budget-final.txt) |
| 初次 2.5 交付（`fe9e636`）独立复跑 | **634 passed / 61 suites / 11 ignored**；行预算 PASS | [lead initial log](assets/foundation-main-path-switchover-2026-12-30/lead-independent-cargo-test-all-targets-initial.txt) |

- 最终 worktree 干净；主区、`helix-mind`、`helix-tentacle`、`Tuck` 与只读参考 `Cellrix/live-agent` 未被本单改动。
- 行预算：本单 `fe9e636` 按实测登记了 `identity_prompt` seed 221、`foundation_entry` seed 337 与 `src/` split window 等；`41a9877` 未改 `src/` 或 budget；`ci/ratchet.gen.toml` 未手改。lead 接受这些登记。

## 验收过程：为何先暂缓、后通过

- **`fe9e636` 首交**：功能与真实二进制证据已通过，但 lead 复核发现 `/v1/chat` 在 Foundation 模式下把 `job_id` 从“派生摘要”改为“period id”，并新增 `replay_job_id`；这与 ADR-0026 D2b、ADR-0041 §7.2/§7.6 的旧定义相反，却没有 ADR。`/v1/sessions` 的 `job_id` 仍是摘要，而 `Cellrix/live-agent` 的 `resume_session` 正是从该字段取恢复锚点；报告未说明这一未验证路径。故 lead 暂缓合入并要求补契约。
- **`41a9877` 返修**：新增 ADR-0057，明确 Foundation `/v1/chat` 字段契约、与双身份/旧 ADR 的关系、`job_id` 反转的理由和范围；把 `/v1/sessions` 仍返回摘要、live-agent `resume_session` 的缺口和建议（恢复优先用 `period_id`）写入 ADR、设计说明与报告；补 `replay_job_id`、重复同输入、`/v1/sessions` 与 `/v1/runtime/period` 字段断言；旧测试改名准确。
- **独立复核**：本轮重新从干净 worktree 跑全量、主入口专项、ADR 引用与行预算，全部通过；未发现需要进一步返修的功能问题。

## 硬边界核对

- **单源与只读**：所有新 period 行仍写 `data.kernel`（schema 1）；续聊历史只从既有 journal 祖先链读取；lineage/state 可 replay；旧 legacy period 缺 payload 仍显式 `legacy_read_only` / `MissingKernelPayload`，文件字节不变、不补写 `data.kernel`。
- **控制链**：Mind、FlowModus/模型路由与单凭据边界、Tuck 安全门（SD-01 401/403/503/拒绝语义）、安全审计（D2=A fail-closed）、HITL 四值闭集、A→B→A 早停、身份标签与证据/账本/session 语义均保持；本单未新增权限策略。
- **父引用失败**：找不到 / 歧义 / 读取失败 / `parent_unreadable` 仍具名 409，且在新 period、模型、Tuck HTTP 门、审计与 Tentacle 行动之前拒绝；主入口原有的 Tuck TCP 可达性预检限定已在设计说明与 ADR 中写清。
- **范围**：未切默认、未删除/归档旧 `run_cycle`/`pipeline`、未改其他仓；测试仍为本地契约兼容服务与合成凭据，无 live 生产、无付费外网、无真实凭据。SD-03/SD-05 仍 OPEN。

## 已知限制（切换默认/归档前须处理或明确接受）

1. **`/v1/sessions` 恢复路径缺口**：`GET /v1/sessions` 的 `job_id` 仍是派生摘要，`period_id` 是身份；`Cellrix/live-agent` 的 `fetch_session_jobs`/`resume_session` 仍取摘要。同一输入重复执行时，该路径回传摘要会让 Foundation `/v1/chat` 返回 `parent_ambiguous`。直接 chat 路径（响应 `job_id` = 唯一 period id）已验证；恢复路径未做进程级联调，未在本仓修复。**2026-12-30 GM 复核后 lead 决定：不再只登记为“可接受限制”；默认切换前必须修复，见文末“GM 复核后的 lead 决定”。**
2. **ADR-0057 仍为 Proposed**：需 Accountable 确认后转 Active；在此之前不得把它当作已冻结契约宣称。
3. **未做真实 E2E / live-agent 进程级联调**：未连接 live FlowModus/Tuck/Mind/Tentacle/真实 LLM；`Cellrix/live-agent` 仅按源码解析器语义对照，未启动进程；未验证真实模型在 identity/工具/多轮历史下的行为质量。
4. **不实现跨进程/崩溃续聊或并发抢占**；续聊按新 period + lineage 实现；历史只注入最近 8 轮 user/assistant 文本（每字段 800 字符），不含前序工具原始证据；需要更多历史时另行设计。
5. **模式差异**：legacy 的 `/v1/chat` 仍返回 `job_id = derive_job_id(input)`；Foundation 返回 `job_id = period_id`，`replay_job_id` 才是派生摘要。消费者必须按 `runtime` 区分；这一点由 ADR-0057 记录，但 ADR 尚未 Active。
6. **默认与旧内核**：默认仍 legacy，旧 `run_cycle`/`pipeline` 仍保留为可回退路径；未做默认切换、未归档、未删除。

## 旧内核归档决定（延续 Foundation 2 验收）

Accountable 已授权“新内核测试通过后旧内核可归档/删除，并留具名迁移备注”。lead 结论仍是：**授权保留，但本轮不归档**。本单关闭了 multi-turn 与 identity/工具/直接消费端字段这些主要阻塞，但仍有：

- 默认尚未切换（仍 legacy）；
- `/v1/sessions` 恢复路径的消费端缺口未修（需要 Cellrix 侧变更或明确接受）；
- ADR-0057 仍为 Proposed；
- 真实 E2E 未做。

归档前建议保持 Foundation 2 验收记录所列条件：kernel 续聊与真实消费端连续对话通过、消费端字段/恢复路径口径闭合、真实 E2E 通过、默认切换完成、旧路径具名迁移/退役说明。旧 period 永久只读保留，不假装重放成功。

## 下一步

按已确认路线继续 **Foundation 3（Tentacle runtime 统一）→ 真实 E2E → 安全加固**。在进入真实 E2E 或默认切换前，lead 需明确处理/接受 ADR-0057 的 Active 状态与 `/v1/sessions` 恢复路径的消费端缺口；二者不阻塞当前 opt-in 切片，但属于“旧内核退役”的前置条件。SD-03 / SD-05 仍 OPEN，不在本单实现。

## GM 复核后的 lead 决定（2026-12-30 追加）

GM 的复核意见已由 lead 对照本地代码吸收/校正如下；本节覆盖前文与 `/v1/sessions` 缺口相关的“可接受限制”表述（opt-in 合入 `41a9877` 不变）：

1. **`/v1/sessions` / live-agent `resume_session` 缺口：不再作为可接受限制。** 默认切换前必须另开跨仓小单，让 `Cellrix/live-agent` 的会话恢复与直接 chat 续聊都使用唯一 `period_id` 作为锚点（`/v1/chat` 入参字段名仍是 `job_id`，值传 `period_id`）；不得再从 `/v1/sessions.job_id` 的摘要取恢复锚点。已另发：[Cellrix/live-agent 以 period_id 统一锚点交接单](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-cellrix-live-agent-period-anchor-2026-12-30.md)。
2. **`ADR-0057` 继续 `Proposed`。** 在转 `Active` 前，先补跨仓消费面核对：lead 已核对 Anaphase CI-144 stdio 的 `resume_session` 使用 `conversation_id` + `period_id`（`src/main.rs:1350`），不读取 `/v1/chat` 响应 `job_id`；`helix-window` 使用响应 `period_id`。**当前确认受影响的恢复路径是 `Cellrix/live-agent` 的 `/v1/sessions.job_id`，CI-144 本身不直接受 `/v1/chat` 字段反转影响。** 这一点与“统一以 `period_id` 为唯一恢复/身份句柄、`job_id` 只是直接 chat 兼容别名”的结论，应补入 ADR-0057 后再由 Accountable 决定 `Active`。
3. **Foundation 3 已放行准备交接单。** lead 已按路线写出：[Foundation 3 · Tentacle 统一执行 runtime/loader 交接单](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-foundation-3-tentacle-runtime-2026-12-30.md)。其硬约束包含：至少一个真实常用工具（如 `calc`）走统一受支持路径；**禁止不支持/加载失败时静默回落绕过 loader 的 `ProcessTool` 旁路**（必须具名拒绝或显式列名的受控信任层）；仍不实现 SD-03/SD-05 策略本体、不碰 live/真实凭据、不混入 Anaphase 默认切换。
4. **节奏**：Foundation 3 与上述跨仓消费端小单不互相阻塞；后者是默认切换的前置条件，不阻塞 Foundation 3 开工。旧内核归档条件不变，仍待真实 E2E、默认切换与上述缺口闭合。

- **GM 复核追加记录提交**：`helix-mind rs@321b30b`（本节 + 两份交接单的路径记录）。

## 证据索引

归档目录：[assets/foundation-main-path-switchover-2026-12-30](assets/foundation-main-path-switchover-2026-12-30/)

- [2.5 方案/现状](assets/foundation-main-path-switchover-2026-12-30/FOUNDATION-main-path-switchover-2026-12-30.md)、[2.5 实施计划](assets/foundation-main-path-switchover-2026-12-30/PLAN-foundation-main-path-switchover-2026-12-30.md)、[2.5 证明报告](assets/foundation-main-path-switchover-2026-12-30/REPORT-foundation-main-path-switchover-2026-12-30.md)
- [契约返修计划](assets/foundation-main-path-switchover-2026-12-30/PLAN-foundation-2-5-contract-rework-2026-12-30.md)、[契约返修报告](assets/foundation-main-path-switchover-2026-12-30/REPORT-foundation-2-5-contract-rework-2026-12-30.md)
- 独立验证：[lead initial all-targets](assets/foundation-main-path-switchover-2026-12-30/lead-independent-cargo-test-all-targets-initial.txt)、[lead final all-targets](assets/foundation-main-path-switchover-2026-12-30/lead-independent-cargo-test-all-targets-final.txt)、[lead initial budget](assets/foundation-main-path-switchover-2026-12-30/lead-independent-line-budget-initial.txt)、[lead final budget](assets/foundation-main-path-switchover-2026-12-30/lead-independent-line-budget-final.txt)、[lead ADR refs](assets/foundation-main-path-switchover-2026-12-30/lead-independent-adr-refs.txt)
- db-agent 原始日志：[首交全量](assets/foundation-main-path-switchover-2026-12-30/foundation_switchover_cargo_test_all_targets.txt)、[首交主入口](assets/foundation-main-path-switchover-2026-12-30/foundation_switchover_foundation_main_path.txt)、[返修全量](assets/foundation-main-path-switchover-2026-12-30/rework_foundation25_cargo_test_all_targets.txt)、[返修主入口](assets/foundation-main-path-switchover-2026-12-30/rework_foundation25_foundation_main_path.txt)、[返修新断言](assets/foundation-main-path-switchover-2026-12-30/rework_foundation25_new_assertions.txt)、[返修 ADR 引用](assets/foundation-main-path-switchover-2026-12-30/rework_foundation25_adr_refs.txt)、[返修行预算](assets/foundation-main-path-switchover-2026-12-30/rework_foundation25_line_budget.txt)

- **验收记录提交**：`helix-mind rs@84cf9a3`（本报告 + 归档的方案、报告与证据）；其后仅一个回填本行的元数据提交。
