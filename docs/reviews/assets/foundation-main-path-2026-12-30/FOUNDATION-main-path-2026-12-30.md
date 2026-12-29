# Foundation 第 2 单：真实主入口接入（一页方案 / 现状，2026-12-30）

## 结论

已把 Foundation 1 验收的 Kernel/Runtime 接到真实主入口 **`anaphase` HTTP `POST /v1/chat`**，通过显式开关 **`--runtime foundation`** 或 **`ANAPHASE_RUNTIME=foundation`** 选用；**默认仍是 legacy，不偷切主入口、不做静默 fallback**。旧 `run_cycle` / `pipeline` 保留，旧 period 只读保留。

- 工作位置：`/Users/jason/Developer/Jasonmilk/.foundation-main-path/anaphase-helix`
- 分支：`db-agent/foundation-main-path`（基于 `rs@3c06c75`）
- 提交：`27361fab42afbb0b2bb686f6707dd7fa364db19c`
- 当前状态：**已实现、测试与预算全绿，停在这里等 lead 验收**；未 push、未合并、未删旧路径。

## 选定入口与完整控制链

`POST /v1/chat` 是现有 panel 输入框真实使用的入口。foundation 模式下，handler 在所有旧路径装配（`build_agent` / `run_cycle` / `pipeline`）之前直接进入 `foundation_entry::http_chat` 并返回；任何错误都在 foundation 路径内具名结束，不会落回旧路径。

```text
POST /v1/chat
  └─ foundation_entry::http_chat
       ├─ FlowModus / 模型路由（ConfigRoutePort → model_preference::adopt_draft → resolve_turn_route → RouteSlot）
       ├─ Helix-Mind 记忆（仅 MemoryAdapter → GrpcMindAdapter）
       ├─ 每步：run_cycle::safety_gate::admit_detailed
       │       ├─ HITL（HITLApprover；主入口装配默认 fail-closed 审批器）
       │       └─ 安全审计（SafetyAdapter → HttpSafetyAudit，ANAPHASE_SAFETY_AUDIT_URL）
       ├─ 每步：Tuck `/v1/security/gate`（HttpSecurityGate + 可选 Bearer；SD-01 语义保留）
       ├─ 行动：仅 ActionPort → TentacleAction → GrpcTentacleAdapter::execute_tool_with_labels
       └─ 唯一事实源：SessionEventStream + SessionJournal + Kernel（每行 data.kernel schema 1）
```

- **模型路由**：走既有配置与单凭据边界，路由成功后写入 `RouteSlot` 交 `HttpReasoningAdapter` 消费；路由失败具名 `model_route_failed: …`，不回落旧模型路径。`route` 审计写入 journal。
- **HITL / 安全审计**：复用同一份 `safety_gate::admit_detailed`；HITL 四值闭集（allowed_once / rejected / cancelled / unavailable）落安全事件；审计返回 `Err`（未配置 / 不可达 / 非 2xx / 坏响应）一律 **Block（D2=A fail-closed）**。
- **Tuck 安全门**：真实请求 `/v1/security/gate`，401/403/503/200 拒绝拆成 `gate_auth_failed:` / `gate_insufficient_scope:` / `gate_unavailable:` / `gate_reject:`（以及 `gate_hitl_required:`）单处映射（`GateVerdict::blocked_reason`）。
- **多轮与 A→B→A**：支持多轮计划；每轮按 `(calls, 本轮 evidence)` 签名判非连续重复，命中即 `no_progress_stop` 失败并落 checkpoint；轮数上限取 `run_cycle.cycle_cap`，超限 `round_limit_reached`。旧路径的签名早停逻辑保留未删。
- **身份标签**：请求 `identity_labels` 对象同时进入 Tuck `GateCheck` 与 Tentacle `ExecuteToolRequest`（测试已在 wire 层断言两者收到同一组标签）。
- **只读旧 period**：`GET /v1/runtime/period?id=` 对缺 `data.kernel` 的旧 period 返回 200 + `status:"legacy_read_only"` / `legacy_read_only:true` / `missing_kernel_payload:true`，原因含 `MissingKernelPayload`；`POST /v1/chat` 带旧 `job_id` 返回 **409 `legacy_read_only`**，不启动模型工作，旧文件字节不变。

## 旧路径边界与迁移建议

- 默认行为：不传 `--runtime` / env 时仍为 legacy；未知 runtime 值启动报错并 `exit 2`，不会静默当 legacy。
- 本单对旧路径只做两处共享逻辑收拢：`pipeline::blocked_reason` 改为委托 `GateVerdict::blocked_reason()`（语义不变），`run_cycle::safety_gate` 改为 `pub mod` 供共享；旧 `run_cycle` / `pipeline` 主流程未删未改。
- **建议的 lead 验收后顺序**：
  1. lead 验收本 worktree 后合并；
  2. 用真实本机服务跑一次 E2E，并把 `--runtime foundation` 设为部署默认（或保留显式开关由部署决定）；
  3. 给旧 `run_cycle` / `pipeline` 写具名迁移说明并标记退役，再归档/删除；旧 period 继续只读保留，不做静默改写或跳过；
  4. 归档/删除动作留到验收后决定，本单不执行。

## 真服务 vs 本地契约替身

| 环节 | 本单证明里实际是什么 |
|---|---|
| 入口 / 控制面 | 编译出的真实 `anaphase` 二进制，真实 axum HTTP `/v1/chat`、`/v1/runtime/info`、`/v1/runtime/period` |
| Kernel / Runtime / Journal | 真实生产代码：`Kernel`、`FoundationRuntime`、`SessionJournal`、`SessionEventStream`、`Kernel::replay` |
| 适配器 | 真实生产适配器：`GrpcMindAdapter`、`HttpReasoningAdapter`、`HttpSecurityGate`、`HttpSafetyAudit`、`GrpcTentacleAdapter` |
| 外部上游 | **本地契约兼容测试服务（非 live 生产）**：Mock Mind gRPC、Mock Tentacle gRPC、脚本化 HTTP 模型上游、Mock FlowModus `/api/contract` + `/api/route`、Mock Tuck `/v1/security/gate`、Mock 安全审计 HTTP |
| 凭据 | 合成 token `synthetic-gate-token` 仅经测试 env 注入；仓库/事件/日志无真实 key；**无付费 API key** |

**未验证 / 风险**：未连接 live FlowModus / Tuck / Mind / Tentacle / 真实 LLM；安全审计 HTTP 适配器是新加的部署层 env 契约（仓库原本没有生产审计后端），不把它称为完整权限系统；SD-03 / SD-05 仍 OPEN；foundation 模式的既有 kernel period 续聊返回 409 `resume_not_supported`，未实现跨进程续跑；旧 period 只读；行预算按实测登记（详见证明报告，其中 `src/security.rs` 触发 fix 上限后使用了有期文件窗口 22 行，供 lead 复核）。

## 范围清单

- **新增（6）**：`src/foundation_entry.rs`、`src/runtime/control.rs`、`src/runtime/main_path.rs`、`src/runtime/period.rs`、`src/adapters/safety_audit.rs`、`tests/foundation_main_path.rs`
- **修改（15 + 测试辅助 1）**：`src/main.rs`、`src/lib.rs`、`src/security.rs`、`src/pipeline/mod.rs`、`src/run_cycle/mod.rs`、`src/run_cycle/safety_gate.rs`、`src/adapters/mod.rs`、`src/kernel/{mod,state,journal,engine}.rs`、`src/runtime/{mod,prompt}.rs`、`ci/baseline.toml`、`ci/pits.toml`、`tests/common/mod.rs`
- **其他仓**：`anaphase-helix` 主工作区、`helix-mind`、`helix-tentacle`、`Tuck` 均未改动且干净（基线 `3c06c75` / `0cca56f` / `afc3ebd` / `b2389ce`）；`ci/ratchet.gen.toml` 未手改。
- **附带修复**：`src/main.rs` 既有启动日志按字节截断 `identity_system` 在中文文本上会 panic，已改为按字符边界截断（由真实二进制启动测试暴露）。