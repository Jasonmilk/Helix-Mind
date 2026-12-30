# Foundation 真实跨进程 E2E 交付报告（2026-12-30）

## 结论

主体验收通过：真实 `anaphase --runtime foundation`、真实 `helix-mind` gRPC、真实 `helix-tentacle` gRPC（未带 `--trust-layer`）、真实 Tuck gateway/安全门、真实 FlowModus HTTP contract/route、真实 `Cellrix/live-agent` 已在同一台本机跑通成功链、两轮续聊、真实 `period_id` 锚点、Tuck 401/403/200 语义、审计拒绝/不可用、HITL 高风险 fail-closed、旧工具具名拒绝、服务重启后 journal 重放。

- 范围约束：未修改任何产品仓 tracked 文件；未 commit/push/merge；仅新增本任务证据、脚本和临时配置；测试服务已全部停止。
- 受控边界：模型与安全审计是本机受控替身，不是生产/付费服务；其他组件均为真实编译二进制和真实本地端口。
- 主要未覆盖：非空 Mind 记忆检索、Tuck gate 503 部署异常分支、真实生产模型/审计后端、HITL 人工审批通道。

## 1. 基线、构建与二进制

六个产品仓开工和收尾均为 clean，分支 `rs`：

| 仓库 | HEAD | 状态 |
|---|---|---|
| anaphase-helix | `56dad940ae76434d8184435afc72b77da115d125` | clean |
| helix-tentacle | `1546828040fa0f2f6d2fb4468f50d69ff829b82b` | clean |
| Tuck | `b2389ce4ce64fbe8c2cc24ef4b9997bdcce26e8f` | clean |
| helix-mind | `6f45e5c78a3597e6ef5b55bfe07180a0b6f083e9` | clean |
| Cellrix | `567e416448fe005544ce3c83f181c4cc6462c500` | clean |
| FlowModus | `94d5f22fb3d44a59bd23e4535fbf69faa2c24ca2` | clean |

开工构建（均 exit 0）：
- `cargo build --bin anaphase`
- `cargo build -p tentacle`
- `cargo build -p tuck --features gateway,access`
- `cargo build -p helix-mind-cli`
- `cargo build -p live-agent --bin live-agent`
- `cargo build --bin flowmodus`

二进制路径、文件大小、SHA-256 全量记录在 `evidence/e2e-real/build_and_baseline.txt`；收尾六仓 HEAD/clean 记录在 `evidence/e2e-real/final_repo_status.txt`。

## 2. 真实服务 vs 本地受控替身

### 真实进程/端口

| 组件 | 启动方式 | 端口 |
|---|---|---|
| Anaphase | `/Users/jason/Developer/Jasonmilk/anaphase-helix/target/debug/anaphase --runtime foundation --config .../configs/anaphase.toml` | `127.0.0.1:60161`（HTTP `/v1/chat` 等） |
| helix-mind | `/Users/jason/Developer/Jasonmilk/helix-mind/target/debug/helix-mind-cli -c .../configs/mind.toml run` | `127.0.0.1:60151`（gRPC） |
| helix-tentacle | `/Users/jason/Developer/Jasonmilk/helix-tentacle/target/debug/tentacle --transport grpc --grpc-port 60154 --plugins-dir /Users/jason/Developer/Jasonmilk/helix-tentacle/fixtures` | `127.0.0.1:60154`（gRPC，主链使用） |
| helix-tentacle（旧工具直测） | 同一真实二进制 `--transport http --port 60155 --plugins-dir .../fixtures`，**不带 `--trust-layer`** | `127.0.0.1:60155`（HTTP） |
| Tuck | `/Users/jason/Developer/Jasonmilk/Tuck/target/debug/tuck -c .../configs/tuck.toml` | `127.0.0.1:60152` |
| FlowModus | cwd `/Users/jason/Developer/Jasonmilk/FlowModus/flowmodus-rs`，`./target/debug/flowmodus serve --port 60153` | `127.0.0.1:60153` |
| Cellrix live-agent | `/Users/jason/Developer/Jasonmilk/Cellrix/target/debug/live-agent --mode stdio http://127.0.0.1:60161`，由 `scripts/live_agent_driver.py` 拉起 | stdio CI-144 |

Anaphase 环境变量（凭据脱敏）：`ANAPHASE_SAFETY_AUDIT_URL=http://127.0.0.1:60198/audit`、`ANAPHASE_SECURITY_GATE_TOKEN="$(cat configs/.gate_token)"`、`ANAPHASE_RUNTIME=foundation`。

### 本地受控替身（如实声明）

- **本地模型**：`evidence/e2e-real/scripts/local_model.py`，`127.0.0.1:59099`，兼容 chat/completions 接口的 `/v1/chat/completions`；确定性返回 `calc` / `numbers` / `rate` 计划及自然语言收尾，不是付费或生产模型。日志 `logs/local_model_requests.jsonl`。
- **安全审计**：`evidence/e2e-real/scripts/audit_server.py`，`127.0.0.1:60198`，读取 `data/audit_mode.txt`（`allow` / `deny` / `error`），不是生产审计后端。日志 `logs/audit_requests.jsonl`。
- **合成凭据**：Tuck gate key_id=`anaphase-e2e`，密钥仅保存在 `configs/.gate_token`（0600，未出现在本报告/交付物）；Tuck gateway 静态 api_key 与模型 key 均为本地合成值，脱敏不写明文。FlowModus 使用仓库既有 `registry/` 与 `.secrets/`，未读取/输出其内容。
- **临时配置**：`configs/{anaphase,mind,tuck}.toml`、`configs/tuck_access_rules.json`、`configs/model_preference_new.json`；只调整临时配置，不修改产品仓文件。

## 3. 成功链原始证据

### 3.1 主链 HTTP `/v1/chat` 两轮（含 lineage）

| 轮次/文件 | 输入 | HTTP / 结果 | reply | period_id / parent |
|---|---|---|---|---|
| 1：`logs/chat_r1.json` | 请计算 17*23+9 | 200 / success=true | `工具执行完成，证据为 ok:true,result:400。` | `run-92750de657a47de0-p006b349535000000` / null |
| 2：`logs/chat_r2.json` | 在上一轮结果的基础上，请计算 2**10+24；`job_id=<P1>` | 200 / success=true | `工具执行完成，证据为 ok:true,result:1048。` | `run-c2bdbf293331dea0-p006b34953a000001` / `<P1>` |

- 路由：第 1 轮 `route.policy=manual_exact`（偏好 sidecar 被 adopt），第 2 轮 `route.policy=config_default`；两轮均解析为 `supplier_id=mock-llm`、`model_id=mock-chat-1`、`endpoint=http://127.0.0.1:59099/v1`，经真实 FlowModus `/api/contract` + `/api/route`。第 2 轮模型请求日志 `contains_history=true`，journal 有 `kernel/continuation` 证据（`resume_from=<P1>`）。
- journal：每行均带 `data.kernel`（所有 10 个 journal 文件、180 行逐行检查，缺失 0 行）。第 1 轮 19 行、第 2 轮 20 行；均含 `safety_checked`（`cleared=true, high_risk=false, hitl_outcome=allowed_once, audit_outcome=allow`）、`security_gate_checked`（`verdict=pass, permits=true, presence=installed`）、`tool/call calc`、`tool/result step_finished`（data 分别为 `{"ok":true,"result":"400"}` / `{"ok":true,"result":"1048"}`）。
- replay：`logs/replay_period_r2.json` 返回 `status=kernel`、`reply=...1048...`、`parent_period_id=<P1>`、`journal_path` 指向第 2 轮 journal。
- 工具覆盖：`logs/chat_numbers.json`（reply `series:[1,2,3,4]`）与 `logs/chat_rate.json`（reply `denominator:5,numerator:3`）均为成功链，均经过 safety_gate → Tuck → Tentacle。

### 3.2 真实 Cellrix/live-agent 两轮

- 驱动：`scripts/live_agent_driver.py`，输出 `logs/live_agent_summary.json`、原始帧摘要 `logs/live_agent_transcript.jsonl`、stderr `logs/live_agent_stderr.log`。
- 握手：`CIB/1.0 MSGPACK`；收到上游 manifest actions：`status, send_message, resume_session, steer_message, set_model_preference`；两轮 `send_message` 均返回 `ActionResponse::Success`。
- 第 1 轮：period `run-92750de657a47de0-p006b3495bc000007`，reply `...result:400...`；第 2 轮：period `run-c2bdbf293331dea0-p006b3495bc000008`，`parent=...000007`，reply `...result:1048...`。
- 锚点证明：第 2 轮 journal 的 `context/inject` 记录 `resume_from=...000007`；`local_model_requests.jsonl` 第 2 轮 plan/final 均 `contains_history=true`。live-agent 上游 manifest 为 5 个 action（不是仅 `send_message`；它的 fallback manifest 才仅含 `send_message`，本链上游可用时优先使用上游 manifest）。

### 3.3 FlowModus / Mind / Tuck / Tentacle 观测

- FlowModus：`logs/flowmodus_contract.json` 记录真实 `/api/contract`（含 `mock-llm` / `mock-chat-1` / `http://127.0.0.1:59099/v1`、`supplier_api_key_set=true`）；`logs/flowmodus.log` 仅启动行（该二进制无访问日志）；路由结果见 Anaphase route observation 和模型请求日志。
- Mind：`127.0.0.1:60151` 真实监听，Anaphase `/v1/health` 的 `mind` 检查为 `ok=true`；主路径 events 有 `memory_observed`（`node_ids=[]`, `nodes=0`, `degraded=null`）。本次新数据目录未注入非空记忆，**非空记忆检索未覆盖**。
- Tuck：`logs/tuck_audit_final.json` 有 12 条 `source="security_gate"` 记录（5 条直测 + 7 条主链成功调用）；`logs/tuck_stats_final.json` 的 `gate_auth_results` = `missing:1, invalid_token:1, insufficient_scope:1, ok:9`。
- Tentacle：`logs/tentacle.log` 启动 loader 显示 `calc/numbers/rate` 为 `route=unified-runtime runtime=js-sandbox`，`weather/web_search/fs-mcp.*` 为 `route=named-reject`；gRPC 执行行共 7 条，全部为 `[runtime] execute tool=calc|numbers|rate route=unified-runtime runtime=js-sandbox`；没有 `[trust-layer]` 行（两个 Tentacle 日志均检查为 0）。HTTP 60155 loader/执行日志用于旧工具拒绝，见下。

## 4. 拒绝/失败链证据

### 4.1 Tuck `/v1/security/gate` 直测（`tuck_gate_direct.txt`）

| 用例 | HTTP | 响应关键字段 |
|---|---|---|
| 无凭据 | 401 | `type=auth_missing` |
| 错误凭据（占位值，非真实密钥） | 401 | `type=invalid_token` |
| 有效凭据但 `scope=other` | 403 | `type=insufficient_scope` |
| 有效凭据、`scope=anaphase`、`tool=calc` | 200 | `decision=pass, effect=Allow, observe_only=false` |
| 有效凭据、`scope=anaphase`、`tool=weather` | 200 | `decision=reject, effect=Deny, observe_only=false`（default deny） |

### 4.2 安全审计拒绝/不可用（D2=A，fail-closed）

- **deny**（`logs/chat_audit_deny.json` + `logs/events_audit_deny.json`）：HTTP 200，`success=false`，`failure_reason="blocked: audit_rejected: safety audit rejected"`；`safety_checked` 为 `cleared=false, audit_outcome=reject, hitl_outcome=allowed_once`；`step_blocked`；无 `security_gate_checked`。执行前后 Tentacle execute 行数 `4→4`，Tuck gate 行数 `9→9`，该 period 不在 Tuck `security_gate` 记录中。
- **error（HTTP 500）**（`logs/chat_audit_error.json` + `logs/events_audit_error.json`）：HTTP 200，`success=false`，`failure_reason="blocked: audit_unavailable: safety audit returned HTTP 500"`；`safety_checked` 为 `cleared=false, audit_outcome="unavailable: safety audit returned HTTP 500"`；无 `security_gate_checked`；Tentacle `4→4`、Tuck `9→9`，该 period 不在 Tuck gate 记录中。
- **恢复 allow**（`logs/chat_allow_recovery.json`）：恢复 `allow` 后新请求成功，reply `...result:400...`，`evidence_ids=["run-92750de657a47de0#0"]`，Tentacle 执行计数上升 1。

### 4.3 HITL 高风险默认 fail-closed

- 用受控模型脚本触发 `calc` 带命令字段参数（`highrisk` 任务，仅测试替身行为），经真实主链被 Anaphase safety gate 拦截：`logs/chat_hitl_high_risk.json` HTTP 200，`success=false`，`failure_reason="blocked: hitl_unavailable: no channel could answer"`；`events_hitl_high_risk.json` 记录 `high_risk=true, cleared=false, hitl_outcome=unavailable, audit_outcome=null`；无 `security_gate_checked`。执行前后 Tentacle `7→7`、Tuck gate `12→12`，该 period 不在 Tuck gate 记录中。

### 4.4 旧工具具名拒绝（`tentacle_legacy_reject.txt`）

- HTTP 60155 manifest 索引仍保留 8 个工具（含 `weather`、`web_search`、3 个 `fs-mcp.*`）。
- 对 `weather`、`web_search`、`fs-mcp.list_allowed_directories`、`fs-mcp.list_directory`、`fs-mcp.read_text_file` 逐一执行：均 HTTP 500，响应含 `runtime_rejected[tool=<name>]: legacy_node_script` 及“不在显式信任层”说明；`logs/tentacle_http.log` 对应 5 条 `[runtime-reject] execute tool=...`。未启动任何旧 `ProcessTool` 旁路。

### 4.5 服务重启与重放

- 首次停旧 Anaphase 时 SIGTERM 5 秒内未退出，新进程启动报 `AddrInUse`（记录于 `logs/anaphase_failed_restart.log`）；随后对旧进程执行 `kill -9` 确认端口释放，以同一配置/环境重新启动新进程（PID 45772，启动于 13:26:04），`/v1/runtime/info` 仍为 `foundation`，`/v1/health` 的 `ok=true`。
- 重启后 `logs/replay_after_restart_r2.json` 从磁盘 journal 重放第 2 轮成功：`ok=true, status=kernel, parent_period_id=<P1>, reply=...1048...`；`logs/replay_after_restart_live_agent.json` 重放 live-agent 第 2 轮成功：`parent_period_id=...000007`。`/v1/sessions` 仍列出 9 个 period（`logs/sessions_after_restart.json`）。

## 5. 可复现命令摘要

完整证据根：`/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/e2e-real`（下文 `$BASE`）。

```bash
BASE=/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/e2e-real
# 受控模型与审计（非生产）
MODEL_LOG="$BASE/logs/local_model_requests.jsonl" python3 "$BASE/scripts/local_model.py" &
AUDIT_MODE_FILE="$BASE/data/audit_mode.txt" AUDIT_LOG="$BASE/logs/audit_requests.jsonl" python3 "$BASE/scripts/audit_server.py" &
# 真实服务
(cd /Users/jason/Developer/Jasonmilk/FlowModus/flowmodus-rs && ./target/debug/flowmodus serve --port 60153) &
/Users/jason/Developer/Jasonmilk/Tuck/target/debug/tuck -c "$BASE/configs/tuck.toml" &
/Users/jason/Developer/Jasonmilk/helix-mind/target/debug/helix-mind-cli -c "$BASE/configs/mind.toml" run &
/Users/jason/Developer/Jasonmilk/helix-tentacle/target/debug/tentacle --transport grpc --grpc-port 60154 --plugins-dir /Users/jason/Developer/Jasonmilk/helix-tentacle/fixtures &
/Users/jason/Developer/Jasonmilk/helix-tentacle/target/debug/tentacle --transport http --port 60155 --plugins-dir /Users/jason/Developer/Jasonmilk/helix-tentacle/fixtures &
TOKEN="$(cat "$BASE/configs/.gate_token")"
ANAPHASE_SAFETY_AUDIT_URL="http://127.0.0.1:60198/audit" ANAPHASE_SECURITY_GATE_TOKEN="$TOKEN" ANAPHASE_RUNTIME=foundation \
  /Users/jason/Developer/Jasonmilk/anaphase-helix/target/debug/anaphase --runtime foundation --config "$BASE/configs/anaphase.toml" &
```

已执行的请求示例（完整原文在 `logs/`）：

```bash
curl -sS -H 'Content-Type: application/json' \
  -d '{"message":"请计算 17*23+9，并告诉我是多少。"}' http://127.0.0.1:60161/v1/chat
curl -sS -H 'Content-Type: application/json' \
  -d '{"message":"在上一轮结果的基础上，请计算 2**10+24，并告诉我是多少。","job_id":"<第1轮period_id>"}' \
  http://127.0.0.1:60161/v1/chat
python3 "$BASE/scripts/live_agent_driver.py" "$BASE/logs/live_agent_transcript.jsonl" "$BASE/logs/live_agent_stderr.log"
curl -sS -H "Authorization: Bearer $(cat "$BASE/configs/.gate_token")" -H 'Content-Type: application/json' \
  -d '{"scope":"anaphase","job_id":"direct-gate-test","index":0,"tool":"calc","args_json":"{\"expression\":\"1+1\"}","identity_labels":{"e2e":"direct"}}' \
  http://127.0.0.1:60152/v1/security/gate
```

审计模式和 Tuck 访问规则通过临时文件切换，不改产品代码：`data/audit_mode.txt` 写 `deny` / `error` / `allow`；`configs/tuck_access_rules.json` 仅允许 `scope=anaphase` 的 `calc/numbers/rate`，其余 default deny。

## 6. 发现、差异与未覆盖项（不修复，留给 lead 决策）

1. **Mind 非空记忆未覆盖**：Mind 真实服务成功启动并被主链查询，但新数据目录返回 0 个记忆节点；仅验证了 `memory_observed` 通道存在，没有验证真实历史记忆注入。
2. **Tuck gate 503 未触发**：401（缺/错凭据）、403（scope 不足）、200 allow/reject 已实测；503 只在 `GateAuthConfig::unavailable()` 的部署兜底状态产生，正常 enforced 配置下不可由外部请求触发，本单未人为制造该内部故障。
3. **受控替身边界**：模型与审计是本地脚本替身；未验证真实付费模型输出稳定性、真实生产审计服务或网络外部工具。
4. **FlowModus/Mind 日志稀疏**：FlowModus 真实二进制只有启动日志，无 HTTP 访问日志；Mind 进程 stdout 为空但端口和 health 正常。路由证据来自 `/api/contract`、Anaphase route observation 与本地模型请求日志。
5. **live-agent manifest 行为**：上游可用时 live-agent 使用 `/v1/agent/snapshot` 返回的 manifest（5 个 action），不是其 fallback manifest（仅 `send_message`）；真实链仍成功完成 `send_message` 两轮并只以 `period_id` 递进锚点，无产品修改需求。
6. **偏好 sidecar 生命周期**：首轮后 `manual_exact` 偏好 sidecar 被消费，后续轮次为 `config_default`；实际仍匹配 FlowModus contract 的 `mock-llm/mock-chat-1`，不影响链路，仅作观察记录。
7. **Anaphase health governance**：启动与 health 均 `ok=true`，但 `governance.state=indeterminate`（`tuck_audit_path` 为 Anaphase 外部前置项，`anaphase_endpoint` 未定义）；按“验证阶段不改产品语义”未修复，如实记录。
8. **清理说明**：8 个测试服务（模型/审计/FlowModus/Tuck/Mind/Tentacle gRPC/Tentacle HTTP/Anaphase）已停止，8 个端口已确认无监听（`logs/cleanup.txt`）。`pgrep` 另见 4 个 2026-12-16 已存在的 `cellrix-cli/live-agent --mode stdio` 进程（无本任务 60161 端点），非本次测试启动，未触碰。

## 7. 交付清单（证据根相对路径）

- `logs/verification_summary.txt`：关键请求、journal 摘要、Tuck/Tentacle/模型/审计计数汇总
- `logs/service_table.txt`：运行期间进程/端口表
- `logs/chat_r1.json`、`logs/chat_r2.json`、`logs/chat_numbers.json`、`logs/chat_rate.json`、`logs/chat_allow_recovery.json`
- `logs/chat_audit_deny.json`、`logs/chat_audit_error.json`、`logs/chat_hitl_high_risk.json`
- `logs/events_r2.json`、`logs/events_audit_deny.json`、`logs/events_audit_error.json`、`logs/events_hitl_high_risk.json`
- `logs/replay_period_r2.json`、`logs/replay_before_restart.json`、`logs/replay_after_restart_r2.json`、`logs/replay_after_restart_live_agent.json`
- `logs/live_agent_summary.json`、`logs/live_agent_transcript.jsonl`、`logs/live_agent_stderr.log`
- `tuck_gate_direct.txt`、`logs/tuck_audit_final.json`、`logs/tuck_stats_final.json`
- `tentacle_legacy_reject.txt`、`logs/tentacle.log`、`logs/tentacle_http.log`
- `logs/local_model_requests.jsonl`、`logs/audit_requests.jsonl`
- `build_and_baseline.txt`、`final_repo_status.txt`、`logs/cleanup.txt`
- `configs/`（含 0600 的 `.gate_token`，**不作为交付附件展示**）