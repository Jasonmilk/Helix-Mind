# Foundation 真实 E2E 计划（2026-12-30）

## 0. 结论目标

在**不修改五个产品仓任何文件**的前提下，用真实编译出的可执行文件在本机启动完整受控环境，跑通并留证：

1. **主成功链**：真实 `anaphase`（`--runtime foundation`）+ 真实 `helix-mind` gRPC + 真实 `helix-tentacle` gRPC（无 `--trust-layer`）+ 真实 `Tuck` gate/audit + 真实 `FlowModus` HTTP contract/route + 受控本地 OpenAI 兼容模型服务与安全审计服务（仅替代未授权的外部模型/审计端点）。
2. **真实 Tuck 安全门**：`POST /v1/security/gate` 使用合成 `<key_id>.<secret>` 凭据，验证 401 / 403 / 200 pass / 200 reject 语义及审计链。
3. **两轮真实续聊**：第 1 轮 `calc` → 返回唯一 `period_id` 与 `job_id=period_id`；第 2 轮以该 `job_id` 续聊，`parent_period_id` 指向第 1 轮，`GET /v1/runtime/period` replay + `GET /v1/events` 可读 lineage/continuation，重放状态一致。
4. **真实 Cellrix/live-agent 两轮**：以本地模拟客户端通过 stdio CI-144 协议驱动真实 `live-agent`→真实 `anaphase` 两轮，锚点使用 `period_id`，验证两轮成功与 `job_id` 入参。
5. **真实失败/拒绝路径**：
   - 在真实服务链上关闭/拒绝安全审计（D2=A fail-closed），`/v1/chat` 规划调用 `calc` 被 Block，journal 具名记录 `audit_unavailable`/`audit_rejected`，Tuck gate 与 Tentacle 执行计数不增加（Tentacle 日志无新增 `[runtime] execute` / Tuck 审计无新增 gate 调用）。
   - 无信任层 Tentacle 被调用旧工具 `weather` → 具名 `runtime_rejected`（不静默回退外部进程）。
   - 可选：HITL 高风险工具在默认无审批通道下 fail-closed（如模型计划调用高风险工具名由 `HITLApprover` 判定；若真实入口链路容易触发则纳入，否则记录未覆盖原因）。
6. **真实数据核对**：Mind gRPC 可查询；Tentacle 只执行 `calc`/`numbers`/`rate`（成功链模型仅调用这 3 个）；成功链 3 次工具执行（`calc`/`numbers`/`rate`）与 journal evidence、`/v1/stats`、reasoning trace 计数闭合；确认无 live 外部 API key/付费网络。

## 1. 基线（实测，先核对后开工）

| 仓库 | 分支 | HEAD | 工作区 |
|---|---|---|---|
| anaphase-helix | rs | `56dad94` | clean |
| helix-tentacle | rs | `1546828` | clean |
| Tuck | rs | `b2389ce` | clean |
| helix-mind | rs | `6f45e5c` | clean |
| Cellrix | rs | `567e416` | clean |
| FlowModus | main | `94d5f22`（`flowmodus-rs` 子目录） | clean（只读使用） |

先核对以上基线一致；不一致即停，不改产品代码。

## 2. 受控环境设计（全部运行于 `/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/e2e-real/`，不写仓库）

### 2.1 端口与进程（开工前用 `lsof` 确认空闲；占用则换端口并记入报告）

| 组件 | 地址 | 启动方式（均从各自仓库/HEAD 构建） | 配置/说明 |
|---|---|---|---|
| 受控模型（OpenAI 兼容） | `127.0.0.1:59099` | 自写 Python stdlib HTTP 服务（非产品代码） | 与 FlowModus 现有 `registry/free/mock-llm.json` 端点一致；`/v1/chat/completions` 根据 prompt 阶段返回计划或自然语言；记录请求 |
| 受控安全审计 | `127.0.0.1:60198` | 自写 Python stdlib HTTP 服务 | `POST /audit` 返回 `{"allow":true}`；支持切换到 `allow:false` 或停机模拟审计拒绝/不可用；记录请求 |
| FlowModus | `127.0.0.1:60153` | `flowmodus-rs/target/debug/flowmodus serve --port 60153`，cwd=FlowModus/flowmodus-rs | 使用真实现有 registry（`mock-llm` 等）与真实 `/api/contract`、`/api/route` |
| Tuck | `127.0.0.1:60152` | `Tuck/target/debug/tuck --config <临时配置文件>`（构建 `--features gateway,access`） | `gateway.enabled=true`；`api_key` 合成；`audit_path` 临时链；`[[gateway.gate_auth_keys]]` 合成 `anaphase-e2e.<secret>`（只存 sha256）；`access_rules_path` 临时规则；`access_observe_only=false`；`upstream=http://127.0.0.1:59099/v1` |
| helix-mind | `127.0.0.1:60151` | `helix-mind/target/debug/helix-mind-cli -c <临时配置> run` | 临时 sqlite/parquet 等目录；`[api].listen_addr=127.0.0.1:60151`、`transport=tcp`（按配置默认） |
| helix-tentacle | `127.0.0.1:60154` | `helix-tentacle/target/debug/tentacle --transport grpc --grpc-port 60154 --plugins-dir <fixtures>`（**不带 `--trust-layer`**） | fixtures 含 `calc/numbers/rate`（沙箱 JS）+ `weather/web_search/fs-mcp.*`（legacy 默认拒绝）；日志记录 loader 路由与 `[runtime]`/`[runtime-reject]` |
| anaphase-helix | `127.0.0.1:60161` | `anaphase-helix/target/debug/anaphase --runtime foundation` + 临时 config | `cap_http_enabled=true`；`session_events_path` 临时目录；`mind_endpoint=grpc://127.0.0.1:60151`；`tentacle_endpoint=grpc://127.0.0.1:60154`；`tuck_endpoint=http://127.0.0.1:60152`；`flowmodus_contract_endpoint=http://127.0.0.1:60153`；`reasoning_endpoint=http://127.0.0.1:59099/v1`；`reasoning_model=mock-chat-1`；`reasoning_supplier_id=mock-llm`；合成 `reasoning_api_key`；env `ANAPHASE_SAFETY_AUDIT_URL=http://127.0.0.1:60198/audit`、`ANAPHASE_SECURITY_GATE_TOKEN=<合成凭据>`、`ANAPHASE_RUNTIME=foundation`；不设置 `cap_http_bearer` 外部门禁（保持本机服务真实默认配置） |
| Cellrix live-agent | stdio | `Cellrix/target/debug/live-agent`，env `ANAPHASE_ENDPOINT=http://127.0.0.1:60161` | 本地 CI-144 协议客户端脚本驱动两轮 `send_message`，捕获请求与响应 |

### 2.2 受控数据与凭据（仅测试，不写入仓库）

- `events_dir/.model_preferences/_new.json` 手动模式 `supplier_id=mock-llm`、`model_id=mock-chat-1`，使真实 FlowModus `/api/route` 被调用并返回该端点/模型（HTTP `/v1/chat` 侧无 action 入口，按既有 sidecar 文件契约预置）。
- Tuck gate 合成凭据：`key_id="anaphase-e2e"`，随机 secret 固定写入临时证据文件；`key_sha256=sha256(secret)`；`allowed_scopes=["anaphase"]`；请求 `Authorization: Bearer anaphase-e2e.<secret>`。
- Tuck access rules JSON：仅允许 `scope=anaphase` 使用 `calc`、`numbers`、`rate`；默认 `deny`。
- 本地模型逻辑：
  - plan prompt（包含 `Respond with either a single JSON object`）→ 返回 `{"calls":[{"tool":"calc","args":{"expression":"17*23+9"},"expect":"ok"}]}`（第 1 轮）；
  - 任务输入含 `numbers`/`rate` 时返回对应单工具调用（供成功链 3 次工具覆盖，可用三轮或单独任务；务必只调用 calc/numbers/rate）；
  - final/continue prompt → 从 Tool evidence 中读取 `data`，返回自然语言答案（含具体数值，不能是 JSON plan）。
- 受控审计服务：`POST /audit` 默认 `{"allow":true}`；负面测试时切换 `{"allow":false}` 或停止监听。
- Tuck 直测用 `curl`：无 token→期望 401 `auth_missing`；错误 token→401 `invalid_token`；合法 token + 未授权 scope `other`→403 `insufficient_scope`；合法 token + `scope=anaphase` + `tool=calc`→200 `decision=pass`；+ `tool=weather`（未列入 access rules）→200 `decision=reject` / `effect=Deny`（`observe_only=false`）。所有 gate 调用应进入 Tuck 审计链（`/v1/audit` 查到 `source=security_gate` 行）。

## 3. 执行步骤与判据

### Step 1：基线、端口与构建核对（停止线）
- 核对五仓基线/clean；检查端口；记录实际路径、`git rev-parse HEAD`、二进制 `shasum -a 256`、构建命令与版本输出到 `evidence/e2e-real/build_and_baseline.txt`。
- 构建：Anaphase `cargo build --bin anaphase`；Tentacle `cargo build -p tentacle`；Tuck `cargo build -p tuck --features gateway,access`；Mind `cargo build -p helix-mind-cli`；Cellrix `cargo build -p live-agent`（均 `CARGO_NET_OFFLINE=true`，需基线锁文件则说明来源，不提交锁文件）。
- 任一仓库 dirty/HEAD 不符/构建失败 → 停下，报告缺口，不修改产品代码。

### Step 2：启动基础设施并做健康检查
- 写入临时配置/脚本（仅项目目录）；按依赖顺序启动：受控模型、审计、FlowModus、Tuck、Mind、Tentacle、Anaphase。
- 健康检查判据：FlowModus `/api/health`/contract 200（记录实际响应）；Tuck 监听；Mind gRPC 端口可连且日志无致命错误；Tentacle gRPC 启动日志显示计算器/numbers/rate `route=unified-runtime runtime=js-sandbox`，weather/web_search/fs-mcp `route=named-reject`，无 trust-layer；Anaphase `GET /v1/health` 200 且 `GET /v1/runtime/info` 显示 `foundation`；日志落盘 `logs/*.log`。

### Step 3：Tuck 真实门直测
- 用 `curl` 发 401/403/200 allow/200 reject 五个请求并保存原始响应/状态码到 `evidence/e2e-real/tuck_gate_direct.txt`；`GET /v1/audit` 验证 `security_gate` 行与 `auth_result` 分布（ok/missing/invalid_token/insufficient_scope）；记录 `/v1/stats` 原始 JSON。防止 token 出现在报告/证据（脱敏为 `<redacted>`）。

### Step 4：主成功链（真实 HTTP 两轮 + 工具覆盖）
- 第 1 轮：`POST /v1/chat` 消息触发 plan→`calc` `17*23+9`（真实 FlowModus `/api/route`、Mind Query、安全审计 allow、Tuck gate allow、Tentacle calc 执行、final 回答）；判据：HTTP 200，`runtime=foundation`，`success=true`，`reply` 含 `400`，`route.supplier_id=mock-llm`、`route.model_id=mock-chat-1`、`route.endpoint=http://127.0.0.1:59099/v1`，`job_id==period_id`、`replay_job_id != period_id` 且为摘要，`memory` JSON 可解析且 `tools` 含 `calc ok=true`；日志能对应 FlowModus `/api/route`、Mind gRPC 调用、Tuck `security_gate` 200 pass、Tentacle `[runtime] execute tool=calc`。保存原始响应（脱敏）。
- 第 2 轮：携带第 1 轮 `job_id` 发消息（例如计算 `2**10+24`，脚本按输入返回 calc 调用）；判据：`success=true`，`reply` 含 `1048`，`period_id` 新，`parent_period_id==第1轮period_id`，`job_id==第2轮period_id`；`GET /v1/runtime/period?id=第2轮period_id` 成功、`status=kernel`、`parent_period_id` 正确、`journal_path` 存在；`GET /v1/events?id=第2轮period_id` 含 `continuation` 行（`data.resume_from` = 第1轮period_id）、`model_route`、`safety_checked`、`security_gate_checked`、`tool_call`/`tool_result`、`verdict`；对两轮 journal 做确定性 replay 检查（`period` 端点即 `Kernel::replay`；另外可 `GET /v1/runtime/period` 检查 rows/status/checkpoints）。
- 工具覆盖：再跑一轮消息含 `numbers`（如 `series:[1,2,3,4]`）与一轮 `rate`（`numerator=3,denominator=5`），确认 Tentacle 真实执行 3 个工具（日志各 `[runtime] execute tool=...`）且证据/响应 `tools` 数组含对应 `ok=true`；核对 Tuck `/v1/stats` gate auth ok 计数 +3、Tentacle 执行日志 +3、audit 请求记录 +3、FlowModus route 请求 +3（记录前后计数对比）；确认没有 `[trust-layer]` 且无 weather/web_search/fs-mcp 执行日志。
- 续聊链检查 `GET /v1/sessions` 返回两轮/多轮 period 的 `period_id`、`job_id`、`preview`、`parent_period_id`（若字段提供），无 `parent_ambiguous`。

### Step 5：真实 `Cellrix/live-agent` 两轮
- 用 Python stdlib 按 CI-144 协议（写 `CIB/1.0\n` 握手、读取 4 字节 LE + MessagePack 帧；可用极简 msgpack 编码器或复用项目内测试？若字节级实现复杂，使用 Cellrix 现有测试协议解析器/小型 Rust helper 仅在项目目录，不改仓库）启动真实 `live-agent` 二进制，发送两次 `send_message`，解析其发往真实 Anaphase 的 `/v1/chat` 请求（从 Anaphase 日志/推理 trace 或模型服务记录看到两轮请求体 `job_id`）：
  - 判据：两轮 `ActionResponse::Success` 文本包含 `400` 与 `1048`；第 2 轮 `/v1/chat` 请求 `job_id` 等于第 1 轮返回的 `period_id`；Anaphase 生成第 2 个新 period 且 `parent_period_id` 指向第 1 个；无 mock 上游/降级日志。保存客户端脚本、原始帧摘要与 Anaphase/模型服务记录到 `evidence/e2e-real/live_agent_two_turns.txt`。

### Step 6：真实拒绝/失败路径与计数闭合
- **审计拒绝（全链）**：将受控审计切为 `allow:false`（或停机），向真实 Anaphase 发一条新的 `calc` 任务（新根，不带 job_id）；判据：HTTP 200 但 `success=false`/`done=false`，`failure_reason` 含 `blocked: audit_rejected`（或 `audit_unavailable`）；`GET /v1/runtime/period` 的 `failure_reason` 一致；`/v1/events` 含 `safety_checked`（`clear=false`、audit 结果具名）与 `step_blocked`，无 `security_gate_checked` 为 pass 的新行；**计数**：Tentacle 日志 `[runtime] execute` 行数不变；Tuck 审计 `security_gate` 行数不变；模型仍被调用（plan prompt 出现）但无工具调用；恢复审计 allow 后服务仍可正常跑一轮。
- **旧工具具名拒绝**：启动同 HEAD 真实 `tentacle --transport http --port 60155 --plugins-dir <fixtures>`（无 `--trust-layer`），调用 `weather` / `web_search` / `fs-mcp`（HTTP `/v1/tools/<name>/execute`）返回具名 `runtime_rejected` / `legacy_node_script`，且日志 `[runtime-reject] execute tool=...`、无 `[trust-layer]` 与外部进程执行；`/v1/manifest` 仍列出这些工具。保存原始响应与日志。
- **HITL 高风险**：核对默认无审批通道时高风险工具计划会 `blocked: hitl_unavailable`（若真实链可触发则作为附加失败用例；若不能自然触发，记录实现路径与未覆盖原因，不造假）。
- 全流程时间与计数记录到 `evidence/e2e-real/counts_before_after.json`；停止后台进程（记录 PID/退出），保留日志、config、临时 journal 与模型/审计请求记录。

### Step 7：报告与交付
- 生成 `/Users/jason/Doubao/chats/2026-12-30/new-chat/REPORT-foundation-real-e2e-2026-12-30.md`（中文、结论先行；含基线/二进制哈希/端口/配置摘要/脱敏合成凭据说明、每个用例真实命令与原始响应摘要、计数闭合表、journal/replay/lineage 证据、live-agent 两轮记录、失败路径、未覆盖项与停止线核对）。
- 证据文件全部放 `evidence/e2e-real/`；不修改五仓 tracked 文件，不 push/merge/commit，不把临时配置写进仓库；交付后用 `present_files` 发送报告与关键原始证据。

## 4. 停止线（触发即停，报告缺口，不顺手改产品代码）

1. 五仓基线不一致或任一仓 dirty（非预期）。
2. 任一真实服务构建失败/启动失败，且非本机端口/配置问题。
3. 真实主链出现产品代码缺陷（如 500、路由/安全门/记忆/工具接线缺失、journal/replay 不一致、live-agent 锚点错误等）——保留现场与日志，停止修改，写缺口报告。
4. 需要真实外部 API key、付费网络、修改产品代码/仓库配置、放宽 Tuck 认证/安全门默认语义才能通过。
5. Tuck/Tentacle 的拒绝路径出现静默回落、成功链调用 `weather`/`web_search`/`fs-mcp.*` 或出现 `--trust-layer`。
6. 凭据/密钥等敏感值出现在报告或最终回复（必须脱敏）。