# Foundation 真实跨进程 E2E 验收（2026-12-30）

- **状态**：`ACCEPTED`（**验证阶段通过；无产品代码合入，默认仍是 legacy，旧内核仍未归档**）
- **执行 owner**：db-agent；**独立复核 / 归档**：lead
- **基线（E2E 运行与收尾时六仓均 clean）**：`anaphase-helix rs@56dad94`、`helix-tentacle rs@1546828`、`Tuck rs@b2389ce`、`helix-mind rs@6f45e5c`、`Cellrix rs@567e416`、`FlowModus rs@94d5f22`。`helix-mind` 随后只因本验收记录产生 docs 提交。
- **依据**：[真实 E2E 交接单](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-foundation-real-e2e-2026-12-30.md)、Foundation 2.5 / 3 / Cellrix 验收、Accountable 2026-12-30 路线。
- **交付**：仅验证/证据交付；未修改六个产品仓 tracked 文件、未 commit/push/merge；E2E 任务自己启动的 8 个服务已停止、8 个端口已确认释放。

## 独立复核结果

### 1. 原始证据抽查（lead 独立读取）

- **成功链**：`logs/chat_r1.json`、`logs/chat_r2.json` 为真实 `anaphase --runtime foundation` 响应；第 1 轮 `17*23+9 → 400`，第 2 轮带首轮 `period_id` 续聊 `2**10+24 → 1048`，parent 正确；`numbers`、`rate` 成功响应存在。
- **journal / replay**：10 个 journal 文件共 **180 行，逐行 `data.kernel` 缺失 0**；`replay_after_restart_r2.json`、`replay_after_restart_live_agent.json` 均为 `ok=true, status=kernel`，父链/reply 保持。
- **Tentacle**：gRPC 日志 7 条 `[runtime] execute ... js-sandbox`，HTTP 旧工具 5 条 `runtime_reject`；`[trust-layer] execute` **0**；loader 日志显示 `calc`/`numbers`/`rate` unified，`weather`/`web_search`/`fs-mcp.*` named-reject。5 个旧工具响应均为具名 `runtime_rejected[...]: legacy_node_script`。
- **Tuck**：`tuck_stats_final.json` 总 12 条 gate 请求；`gate_auth_results` = `missing:1, invalid_token:1, insufficient_scope:1, ok:9`；审计记录含 401×2、403×1、200 allow/reject，以及主链允许调用。直测文件 `tuck_gate_direct.txt` 存在。
- **审计与安全门**：`chat_audit_deny.json` 为 `blocked: audit_rejected`，`chat_audit_error.json` 为 `blocked: audit_unavailable: ...HTTP 500`；两者均无后续 Tuck/Tentacle 执行；`chat_allow_recovery.json` 恢复 allow 后成功。audit 日志含 9 次审计调用（allow 7 / deny 1 / error 1，另有 2 条启动日志，非审计调用）。
- **HITL**：`chat_hitl_high_risk.json` 为 `blocked: hitl_unavailable: no channel could answer`，无执行。
- **live-agent**：`live_agent_summary.json` 显示 CIB/1.0 握手、上游 manifest 5 个 action、两轮 `send_message` 成功、reply 400/1048；transcript/stderr 与 parent journal 一致。
- **清理**：E2E 自己使用的 8 个端口 `60151/60152/60153/60154/60155/60161/60198/59099` 当前均无监听；`cleanup.txt` 记录了 SIGTERM 后对 8 个残留进程的强制清理。

### 2. 独立复跑主链（lead）

在**不修改产品仓、不改原始证据**的前提下，把 E2E 配置/脚本复制到临时目录，使用真实编译出的 Anaphase（`--runtime foundation`）、helix-mind gRPC、Tuck、FlowModus 与 Tentacle gRPC（**不带 `--trust-layer`**），模型/审计仍用本地受控脚本；独立跑了两轮真实 HTTP `/v1/chat`：

- 第 1 轮 `17*23+9 → 400`；`success=true, runtime=foundation`，`route=config_default`。
- 第 2 轮带第 1 轮 `period_id` 续聊 `2**10+24 → 1048`；`parent_period_id` 正确，`success=true`。
- 本地模型收到 5 个阶段请求、审计 allow 3 次、Tentacle 有 2 条 `[runtime] execute` 统一 JS 执行、0 条 trust-layer 执行。
- 复跑结束后端口全部释放。独立复跑日志归档在 `lead-independent-rerun/`；原始证据未改。此次 lead 复跑未重复 live-agent 与全部失败矩阵，失败/安全链以 db-agent 原始证据为准并已抽查。

## 验收结论

- **真实本机服务链主体验收通过**：真实 Anaphase HTTP、真实 Mind/Tuck/Tentacle/FlowModus 进程，加本地受控模型/审计契约替身，确实完成了工具执行、两轮续聊、lineage/历史、replay；旧 Node 工具默认具名拒绝，无信任层/ProcessTool 旁路；Tuck 401/403/200、审计 deny/500 fail-closed、HITL 高风险 fail-closed 均有真实服务证据。
- **受控边界明确**：模型与安全审计是本地脚本替身（非生产/付费服务）；无 live、真实凭据、付费 API key；未修改产品代码；测试服务已停止。
- 本单是**验证阶段**，不改变默认 runtime、不归档旧路径、不宣称 SD-03/SD-05 完成。

## 真实 E2E 暴露的限制 / 未覆盖项（不阻塞主体验收）

1. **Mind 非空记忆未覆盖**：新 Mind 数据目录返回 0 个 memory 节点，`memory_observed` 通道存在但真实历史记忆注入未验证。
2. **Tuck gate 503 内部兜底未触发**：401/403/200 已实测；503 属部署内部不可用状态，未人为制造。
3. **模型/审计是受控替身**：未验证真实生产模型或真实安全审计后端；真实部署需要另行提供这两个服务。审计不可用时按 D2=A fail-closed。
4. **FlowModus/Mind 访问日志稀疏**：FlowModus 二进制无 HTTP 访问日志，Mind stdout 为空；真实端口/health、FlowModus contract 与 Anaphase route observation 提供证据。
5. **Anaphase governance `indeterminate`**：health 总体 `ok=true`，但外部 `tuck_audit_path`/`anaphase_endpoint` 配置使 governance 未确定；E2E 未改产品语义。
6. **Anaphase SIGTERM 停机**：重启时旧进程 5 秒内未退出，需 `kill -9` 才释放端口后重启成功；这是实际运维风险，记录待后续处理。
7. **工具目录 / `up` 对齐仍未完成**：E2E 手动启动服务与本地脚本模型只调用 `calc`/`numbers`/`rate`；Anaphase `up` 仍未传 Tentacle `--trust-layer`，identity 拼装仍把被默认拒绝的 `weather`/`web_search`/`fs-mcp.*` 列入模型工具目录。真实 E2E 没有让模型依赖这些工具成功，也没有把 `up` 作为一键链路验证。**默认切换前仍需对齐；不得通过默认放开未受控 ProcessTool 解决。**
8. **`calc` 边缘语义**：负数取模/负数分数幂与旧 Python 版不同（见 Foundation 3 验收）；不影响本 E2E 主链。
9. **完整配置/数据未进仓库**：完整原始证据（含合成凭据用的临时配置、`.gate_token`、Mind DB、Tuck audit chain）仍在外部证据目录，**未提交到 helix-mind**；仓库内归档的是报告、计划、日志、脚本与独立复跑日志，已检查不含 token/key。复现需要按报告使用这些临时配置。
10. **E2E harness 未进产品仓**：本次无 tracked 文件改动；脚本/证据位于外部目录。若后续需要 CI 固化为回归，需另立测试/脚本提交（不改变产品语义）。

## 默认切换与旧内核归档

- 真实 E2E 是重要里程碑，但**没有把默认 Anaphase runtime 切到 foundation，也没有归档旧 `run_cycle`/`pipeline`**。
- lead 建议暂不切换：本地模型/审计不是生产后端；非空 Mind 记忆、Tuck 503、governance/SIGTERM、工具目录/`up` 对齐仍未闭合。旧内核仍是默认可回退路径；您先前的归档授权保留，等部署与集成缺口处理后按条件执行。
- 真实 E2E 通过不代表生产部署完成；生产还需真实模型与安全审计服务、约定部署配置、以及上述集成交付。

## 下一步

按已确认路线进入 **安全加固（SD-03 / SD-05）**；CLI 作为受控执行能力应与 SD-03 一起设计（显式信任层、静态 allowlist、argv、无 shell 拼接、资源/审计约束，不能找回复默认 ProcessTool）。在安全加固之外，默认切换前还需单独处理：Anaphase `up`/工具目录与信任层对齐、真实审计/模型后端、非空记忆验证、governance 与 SIGTERM。SD-03/SD-05 仍 OPEN，当前不宣称权限强制。

## 证据

归档目录：[assets/foundation-real-e2e-2026-12-30](assets/foundation-real-e2e-2026-12-30/)
- [真实 E2E 计划](assets/foundation-real-e2e-2026-12-30/PLAN-foundation-real-e2e-2026-12-30.md)、[真实 E2E 报告](assets/foundation-real-e2e-2026-12-30/REPORT-foundation-real-e2e-2026-12-30.md)
- 原始日志/脚本：[logs](assets/foundation-real-e2e-2026-12-30/logs)、[scripts](assets/foundation-real-e2e-2026-12-30/scripts)、[build_and_baseline](assets/foundation-real-e2e-2026-12-30/build_and_baseline.txt)、[final_repo_status](assets/foundation-real-e2e-2026-12-30/final_repo_status.txt)
- 独立复跑：[lead-independent-rerun](assets/foundation-real-e2e-2026-12-30/lead-independent-rerun)
- 关键原始读数：`logs/verification_summary.txt`、`logs/chat_r1.json`、`logs/chat_r2.json`、`logs/replay_after_restart_r2.json`、`logs/replay_after_restart_live_agent.json`、`logs/tentacle.log`、`logs/tentacle_http.log`、`logs/tuck_stats_final.json`、`logs/audit_requests.jsonl`、`logs/live_agent_summary.json`、`logs/cleanup.txt`

- **验收记录提交**：`helix-mind rs@<to-backfill>`（本报告 + 归档证据；不含 `.gate_token`、临时配置或 Mind DB）。
