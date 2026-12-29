# Foundation 第 2 单验收：真实主入口接入新 Kernel/Runtime（2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（**显式 opt-in 的主路径切片；默认仍为 legacy，旧内核尚未归档**）
- **执行 owner**：db-agent；**独立验收 / 返修判定 / 归档**：lead
- **交付**：`27361fab42afbb0b2bb686f6707dd7fa364db19c`（真实主入口接入）+ `76477673d36ea54ca53b933ae63f6a403e16508c`（续聊 parent 解析返修）；基线 `anaphase-helix rs@3c06c75`；**fast-forward 合入 `anaphase-helix rs@7647767`**。分支 `db-agent/foundation-main-path` 保留；临时 worktree 已移除。
- **依据**：Accountable 2026-12-30 确认的路线（Foundation 2 → Foundation 3 → 真实 E2E → 安全加固）与 GM 防漏钉；[下一阶段路线记录](/Users/jason/Developer/Jasonmilk/临时资料存放/helix-kernel-runtime-next-route-2026-12-30.md)。
- **未 push**；`helix-mind`、`helix-tentacle`、`Tuck` 源码未改动。验收记录提交见文末元数据行。

## 结论

新 Kernel/Runtime 已接入 Anaphase 的真实 HTTP 主入口 `POST /v1/chat`，通过显式 `--runtime foundation` 或 `ANAPHASE_RUNTIME=foundation` 启用；默认 legacy 未切换。合入的是**可验证的 opt-in 主路径切片**：成功链与关键失败链走同一份 `SessionEventStream`，控制链、既有硬语义与旧 period 只读边界已独立复核。

**本单不构成“可直接替换旧内核”的结论**：新路径还不能连续对话，默认仍是旧路径，旧 `run_cycle`/`pipeline` 未归档（原因见“旧内核归档决定”）。

## 交付内容（实际合入）

- 新增：[`src/foundation_entry.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/foundation_entry.rs)、[`src/runtime/main_path.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/runtime/main_path.rs)、[`src/runtime/control.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/runtime/control.rs)、[`src/runtime/period.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/runtime/period.rs)、[`src/adapters/safety_audit.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/adapters/safety_audit.rs)、[`tests/foundation_main_path.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs) 与仓库内说明 [`docs/design/FOUNDATION-main-path-2026-12-30.md`](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/design/FOUNDATION-main-path-2026-12-30.md)。
- Kernel/Runtime 增加受控主线所需的事件与命令（route 观察、HITL/审计结果、Tuck 门结果、轮次计划），仍只写既有 `SessionEventStream` 的 `data.kernel`（schema 1），没有第二套 store/证据/账本。
- 真实 `/v1/chat` foundation 分支：FlowModus/模型路由（既有 resolver 与单凭据边界）→ Mind 记忆 → 每步 `safety_gate::admit_detailed`（HITL 四值 + 安全审计 fail-closed）→ Tuck `/v1/security/gate` → Tentacle 行动；失败具名且不落回旧路径。
- 旧 `run_cycle`/`pipeline` 仅做共享抽取：[`GateVerdict::blocked_reason`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/security.rs#L157) 成为 SD-01 拒绝原因的单处映射，[`pipeline::blocked_reason`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/pipeline/mod.rs#L130) 委托它；[`safety_gate::admit_detailed`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate.rs#L83) 供旧路径与新路径共用。旧默认路径与旧流程未删未改。
- 行预算按实测登记：新增 `FOUNDATION-MAINPATH-02` pit 与 seeds/fix windows；`src/security.rs` 22 行有期 split window（due 2027-06-30，lead 已接受）；`src/foundation_entry.rs` seed 318；`src/` split window 1530（due 2027-06-30）；`ci/ratchet.gen.toml` 未手改。

## 独立验证读数

| 判据 | 结果 | 证据 |
|---|---|---|
| `cargo test --all-targets`（最终，`7647767`） | **exit 0；61 suites；631 passed / 0 failed / 11 ignored** | [lead final log](assets/foundation-main-path-2026-12-30/lead-independent-cargo-test-all-targets-final.txt) |
| 主入口专项（最终） | **3 passed / 0 failed**（新增续聊边界测试 + 原真实入口链 + 合成 HITL 四值） | [db-agent final spec](assets/foundation-main-path-2026-12-30/rework_foundation2_main_path.txt) |
| 行预算（最终） | **exit 0；PASS ratchet held** | [lead final budget](assets/foundation-main-path-2026-12-30/lead-independent-line-budget-final.txt) |
| 初次交付（`27361fa`）独立复跑 | **630 passed / 0 failed / 11 ignored**；行预算 PASS（之后因续聊边界返修） | [lead initial log](assets/foundation-main-path-2026-12-30/lead-independent-cargo-test-all-targets-initial.txt) |
| Kernel/Runtime 专项 | `kernel_foundation` 7、`foundation_vertical_slice` 5、`foundation_ownership_guard` 3，全部通过 | [db-agent 专项日志](assets/foundation-main-path-2026-12-30/foundation_main_path_kernel_runtime_specs.txt) |

- 初次与最终全量均独立复跑；最终 worktree 干净，四仓基线仓未被触碰。
- 行预算检查器报告的 8 个过期 waiver 与长行 advisory 为既有仓库状态；本单未新增 waiver。

## 验收中发现并已修复的问题：续聊 parent 被静默降级

**首次交付 `27361fa` 被 lead 暂缓合入。** 代码审阅发现并临时探针复现：两个旧 period 共用同一合法 `job_id` 时，`resolve_one` 返回歧义错误，但 `run_chat` 的 `if let Ok(...)` 将错误丢弃，继续创建新 period、调用模型并返回 `200 done:true success:true`。这是“旧 job_id 继续时被静默当成新会话”的确定性问题，违反本单“不静默 fallback / 不把跳过回报成功”的边界。

- 探针原始证据：[lead-ambiguous-job-id-probe.txt](assets/foundation-main-path-2026-12-30/lead-ambiguous-job-id-probe.txt)；探针测试已恢复，未提交。
- 返修 `7647767`：新增 [resolve_parent_period](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/foundation_entry.rs#L195)，改用既有 `session_events::resolve_period(PeriodRef::parse(key))` 显式判定；非空 `job_id` 找不到 / 歧义 / 读取失败分别在模型、门、Tentacle 与新 period 之前返回具名 409 `parent_not_found` / `parent_ambiguous` / `parent_resolution_failed`；唯一解析但重放检查失败为 `parent_unreadable`。唯一旧 period 仍 `409 legacy_read_only`，唯一 kernel period 仍 `409 resume_not_supported`，空白 `job_id` 仍视为未提供。
- 新回归测试 [http_chat_rejects_unresolvable_parent_job_ids_and_kernel_resume](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L672) 用真实二进制覆盖歧义、找不到、读取失败、kernel 续聊、空白 `job_id`，并对 events 文件数、LLM、Tuck gate、审计、Tentacle、FlowModus 请求数做前后快照；拒绝路径零副作用。
- 独立复跑确认 631 passed，续聊问题关闭。

## 硬边界核对

- **真实入口与完整控制链**：通过真实 `anaphase` 二进制与 HTTP `/v1/chat`；FlowModus 契约/路由、Mind gRPC、Tuck gate（HTTP 200 请求只发一次且带 Bearer、身份标签）、审计、HITL、Tentacle gRPC 均被测试断言。Tuck 401/403/503/拒绝映射为独立原因，未被压平；审计拒绝/不可用/未配置为 Block 且在 Tuck/Tentacle 之前终止；HITL 四值中仅 `AllowedOnce` 执行；A→B→A 第 3 轮后 `no_progress_stop`，无第 4 次模型调用。
- **单一事实源**：所有新 period 行带 `data.kernel` schema 1；证据/账本仍为既有类型；replay 成功并与 live 状态一致；旧 period 缺 payload 显式 `legacy_read_only` / `MissingKernelPayload`，文件字节不变，带旧 `job_id` 的请求不发起模型调用。
- **无静默 fallback**：foundation 模式在旧路径装配前分流；该模式下失败均具名返回。旧 period 与无法唯一解析的父引用都不会被当成新会话成功。
- **边界**：未切默认、未删/归档旧路径、未改其他仓、未实现 SD-03/SD-05、未宣称完整权限系统；所有外部服务均为本地契约兼容替身与合成 token，无 live、无付费外网、无真实凭据。

## 已知限制与切换前必须处理的事项

1. **默认仍是 legacy，旧内核未归档**：`run_cycle`/`pipeline` 仍为默认；新路径是显式 opt-in。旧 period 只读保留、不做 Kernel 重放，不再补写 `data.kernel`。
2. **kernel period 续聊未实现**：`/v1/chat` 带指向已存在 kernel period 的 `job_id` 会返回 `409 resume_not_supported`，未实现跨进程/崩溃续跑。真实消费端 `Cellrix/live-agent` 会把 `done` 帧里的 `job_id` 设为下一轮锚点（[job_of](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/src/main.rs#L400)），因此 foundation 模式第二轮会失败；这是**切换默认与归档旧内核前必须关闭的功能缺口**，已登记在 `resume_not_supported` 与仓库内说明中。
3. **真实消费端 parity 缺口**：新路径的模型请求以 `None` 构造推理适配器（[foundation_entry.rs:259](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/foundation_entry.rs#L259)），未带 legacy 的 identity system prompt（legacy 见 [main.rs:1023](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/main.rs#L1023)）；新路径响应也没有 live-agent 读取的 `memory` 摘要字段（`memory_of`/`tools_of` 见 [live-agent src](/Users/jason/Developer/Jasonmilk/Cellrix/live-agent/src/main.rs#L420)）。单帧 SSE（含 `delta`/`reply`/`model`/`job_id`）本身可被该消费端解析，不会导致第二轮之前的解析失败。
4. **Tuck 探测顺序的口径澄清**：真实主入口在分流前仍会做一次既有的 `health::gate_ok` TCP 可达性探测（[main.rs:593](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/main.rs#L593)）；Tuck 不可达时会先返回既有 503。父引用检查在 `foundation_entry` 内部、其自身 `gate_ok`/adapter 之前执行，但严格从整个主入口看并非“先于 Tuck 探测”。这不产生模型/门/Tentacle/新 period 副作用，也不破坏拒绝不变量；仓库内说明该句应在后续文档修订时补上此限定。
5. **未单独覆盖的分支**：`parent_unreadable`（唯一解析但 `inspect_period` 重放失败）已实现，但本单未单独构造该用例；`parent_resolution_failed` 已由“损坏的 events 目录”用例覆盖。
6. **部署层与验证边界**：`ANAPHASE_SAFETY_AUDIT_URL` 是新增部署层契约，仓库内无生产审计后端；未做 live FlowModus/Tuck/Mind/Tentacle/真实 LLM 联调；SD-03/SD-05 仍 OPEN，安全门/HITL/审计不构成完整权限系统。

## 旧内核归档决定

Accountable 已授权“新内核测试通过后旧内核可归档/删除，并留下迁移备注”。lead 本次复核结论是：**授权保留，但归档条件尚未满足，本轮不归档、不删除旧 `run_cycle`/`pipeline`**。原因：

- 新路径目前是 opt-in，默认仍走旧路径；此前默认切换本就需要 lead 验收后的决定。
- 新路径的多轮续聊仍返回 409，真实消费端第二轮会失败；直接删除旧路径会让默认可用性和连续对话同时失去。
- 真实消费端依赖的字段/身份提示尚未补齐，新主路径还缺少 live/真实服务验证。

归档前的硬条件建议写死为：① kernel period 续聊可用且真实消费端连续对话通过；② 新旧消费端字段/身份 parity 明确；③ 真实 E2E 通过；④ 默认切换完成；⑤ 为旧 `run_cycle`/`pipeline` 写具名迁移与退役说明。旧 period 永久只读保留，不假装重放成功。

## 下一步建议（lead）

路线仍是 Accountable 确认的 **Foundation 2 → Foundation 3 → 真实 E2E → 安全加固**；但本单暴露的续聊缺口会直接阻塞“新路径成为默认 / 旧内核退役”。因此 lead 建议在进入 Foundation 3 之前，先立一个小的 **Foundation 2.5“主路径切换就绪”** 单，聚焦：kernel period 续聊（真实 `/v1/chat` 连续两轮以上）、真实消费端字段与 identity system prompt 的 parity 决策/补齐、`parent_unreadable` 测试与文档口径澄清。该单不应重做控制链、不扩 SD-03/SD-05；Foundation 3（Tentacle runtime 统一）仍随后。

## 证据索引

归档目录：[assets/foundation-main-path-2026-12-30](assets/foundation-main-path-2026-12-30/)

- [初次交付报告](assets/foundation-main-path-2026-12-30/REPORT-foundation-main-path-2026-12-30.md)、[一页方案](assets/foundation-main-path-2026-12-30/FOUNDATION-main-path-2026-12-30.md)、[实施计划](assets/foundation-main-path-2026-12-30/PLAN-foundation-main-path-2026-12-30.md)
- [续聊返修报告](assets/foundation-main-path-2026-12-30/REPORT-foundation-main-path-continuation-rework-2026-12-30.md)、[返修计划](assets/foundation-main-path-2026-12-30/PLAN-foundation-main-path-continuation-rework-2026-12-30.md)
- 独立验证：[lead final all-targets](assets/foundation-main-path-2026-12-30/lead-independent-cargo-test-all-targets-final.txt)、[lead final line budget](assets/foundation-main-path-2026-12-30/lead-independent-line-budget-final.txt)、[lead initial all-targets](assets/foundation-main-path-2026-12-30/lead-independent-cargo-test-all-targets-initial.txt)、[歧义 job_id 探针](assets/foundation-main-path-2026-12-30/lead-ambiguous-job-id-probe.txt)
- db-agent 原始日志：[初次全量](assets/foundation-main-path-2026-12-30/foundation_main_path_cargo_test_all_targets.txt)、[初次主入口专项](assets/foundation-main-path-2026-12-30/foundation_main_path_spec.txt)、[Kernel/Runtime 专项](assets/foundation-main-path-2026-12-30/foundation_main_path_kernel_runtime_specs.txt)、[返修全量](assets/foundation-main-path-2026-12-30/rework_foundation2_cargo_test_all_targets.txt)、[返修主入口专项](assets/foundation-main-path-2026-12-30/rework_foundation2_main_path.txt)、[返修行预算](assets/foundation-main-path-2026-12-30/rework_foundation2_line_budget.txt)、[返修状态](assets/foundation-main-path-2026-12-30/rework_foundation2_git_status.txt)

- **验收记录提交**：`helix-mind rs@<to-backfill>`（本报告 + 归档的交付报告、返修报告与证据）；其后仅一个回填本行的元数据提交。
