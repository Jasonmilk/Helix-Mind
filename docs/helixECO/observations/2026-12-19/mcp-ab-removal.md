# MCP A/B 摘除对照 + 可控故障注入 — 2026-12-19 (Asia/Shanghai)

**边界**：没有申请/设置真实 `AMAP_MAPS_API_KEY`。全部调用使用 `AMAP_MAPS_API_KEY=placeholder`；
**真实第三方成功返回语义、凭证 egress 端到端安全 = UNMEASURED**，不算成功，不据此继续造层。

**同一个真实 MCP Server**：`@amap/amap-maps-mcp-server@0.0.8`（npm 官方包，已构建到 /tmp/amap-official/package）。
- **A**：MCP-Learner 生成 CI-144 manifest → Tentacle ProcessTool → 生成的 `mcp_proxy.js` → server。
- **B**：把上述层摘掉：官方 `@modelcontextprotocol/sdk@1.0.1` Client → 同一 server。
- 可控故障注入器：`mcp_ab/fault_proxy.py` 包在同一 server 外，`AB_FAULT` 可选
  `is_error` / `rpc_error` / `change_desc`；`AB_ARGS_LOG` 记录到达 server 的 `tools/call` 参数。
  A/B 两路使用同一个 wrapper。

## 被测版本（branch@commit）

| 仓 | 测试时 HEAD |
|---|---|
| anaphase-helix（仅上下文） | `rs@b0cc15e` |
| helix-tentacle | `rs@b0bd878` |
| Helix-MCP-Learner | `main@3a4782a` |
| Tuck | `rs@69742b4` |
| helix-mind | `rs@0ee0586` |
| amap MCP | `@amap/amap-maps-mcp-server@0.0.8` |

## 四格结果（每格有判据、能红）

| 格 | 能红的判据 | A | B | 结果 |
|---|---|---|---|---|
| **字段保真** | 任一工具 name/description/inputSchema 不等于 raw tools/list，或源有字段丢失 | 12/12 manifest 的 description、parameters_schema 与 raw 逐项相等，mcp_name 保留原名 | 12/12 raw 工具 | **PASS**；注：amap 源本身只有 name/description/inputSchema，无 annotations/outputSchema，故“富字段丢失”在这台 server 上不可观测 |
| **失败传播** | MCP error / isError 被当作成功 | 无效 key → 顶层 `ok:false`，原因带嵌套 isError；注入 `rpc_error` → 顶层 `ok:false` | 无效 key → `call.isError=true`；注入 `rpc_error` → SDK 抛 `MCP error -32001: AB_INJECTED_RPC_ERROR` | **PASS**（官方 server）。社区 amap server 占位 key 曾返回 status0 而**不标 isError**（另一份记录），这份风险不由本结果覆盖 |
| **参数填充** | wrapper 看到的 tools/call name/arguments 与传入不一致 | wrapper log：`maps_text_search {keywords:北京大学, region:北京}` | 同 A | **PASS**（两路日志逐字相同） |
| **变更响应** | 源 tools/list 变后，调用方能看见新 schema | **FAIL**：A 的 manifest 仍是旧 description；手动重跑 `mcp-learner learn` 后才看到新 description | **PASS**（fresh tools/list 见 `[AB_CHANGED]`） | **A FAIL / B PASS**；未测 `tools/list_changed` 通知（该 server 无此能力证据） |

## gate=none→pass 反样本

判据（fail-closed）：`gate=none`（没有准入表）时 **不得** 答复 `decision=pass`。
实测反例：Tuck README 已写 observation-only；源码 `crates/tuck-gateway/src/lib.rs::security_gate`
在没装 gate 时 `verdict="pass"`；已有测试：
`crates/tuck-gateway/tests/security_gate_test.rs:57` 断言 `decision=="pass"`，`:67` 断言 `reason` 含
`gate=none`。本场景已用命令跑绿：`cargo test --workspace --all-features --test security_gate_test`
`gate_endpoint_exists_and_answers_the_agreed_shape -- --exact` → **1 passed**。
⇒ 这个测试把错误行为钉成正例（**按 fail-closed 判据，本格是红/FAIL**）；未修代码，不将它说成安全门。

## 复现命令（节选，环境均为 placeholder）

```bash
# 安装/构建官方 amap server 后（/tmp/amap-official/package）
# B: raw list
AB_MODE=list AB_SERVER_CMD=/tmp/mcp_ab/run_wrapped_amap.sh AB_SERVER_ARGS='[]' node /tmp/mcp_ab/b_probe.mjs
# A: learn
mcp-learner learn --command /tmp/mcp_ab/run_wrapped_amap.sh --name ab-amap --output /tmp/mcp_ab/A_plugins
# A: call via Tentacle (maps_text_search; placeholder)
echo '{"tool":"ab-amap.maps_text_search","params":{"keywords":"北京大学"}}' | \
  AB_SERVER_CMD=/tmp/mcp_ab/run_wrapped_amap.sh AB_SERVER_ARGS='[]' \
  tentacle --transport stdio --plugins-dir /tmp/mcp_ab/A_plugins/stable
# B: call
AB_MODE=call AB_TOOL=maps_text_search AB_PARAMS='{"keywords":"北京大学"}' \
  AB_SERVER_CMD=/tmp/mcp_ab/run_wrapped_amap.sh AB_SERVER_ARGS='[]' node /tmp/mcp_ab/b_probe.mjs
# 注入: AB_FAULT=rpc_error | change_desc; 参数日志: AB_ARGS_LOG=/tmp/... 
```

产物：`mcp_ab/b_probe.mjs`（B 探针）、`mcp_ab/fault_proxy.py`（故障注入 wrapper）、
`mcp_ab/run_wrapped_amap.sh`、`mcp_ab/summary.json`。完整输出在 /tmp/mcp_ab/*.json|out|log。

## 结论（只到本批证据）

- 字段保真/失败传播/参数填充：**本台真实 MCP Server 上通过**（占位 key，不是成功调用）。
- 变更响应：**A 这格红**；把转换层摘掉后的标准 SDK 客户端在 fresh tools/list 能见新描述；
  A 必须手动重学才更新。这个差异是后面裁 MCP-Learner/CI-144 的输入，**不是现在直接归档的授权**。
- gate=none→pass：**verified counterexample**；在真正门装好前不得宣称安全。
- 真实第三方成功返回语义 / 凭证 egress 端到端安全：**UNMEASURED**。

## 追加 · gate=none 已改 fail-closed（2026-12-19 01:30）

- Tuck `rs@9c904a3`（ADR-0008）：无准入表/无 access feature ⇒ `decision=reject`,
  `observe_only=false`，reason 仍含 `gate=none`；装了表且显式 `observe_only=true` 的观察态保留。
  原 `decision=pass` 的正例测试改为 reject，并新增 `observe_only=false` 断言。
- Anaphase `rs@e75670e`：`empty_gate_rejection_is_not_observed` 断言该 shape 到消费端为
  `GateVerdict::Reject`、`permits()==false`；既有 `reject_gate_blocks_and_records_blocked`
  证明 reject 后不调用 Tentacle 且写一条 blocked ledger。
- 验证：`cargo test -p tuck-gateway --all-features`（全 pass）；
  `cargo test --workspace --all-features`（rc0）；`cargo test --test security_gate`（13 passed）。
- 未做：真实 key 的端到端、观察态重新收紧的配置、其它 VISION 副本。

### 实机 HTTP 检查（2026-12-19 01:43）

隔离 Tuck 服务：`Tuck rs@9c904a3`，临时 config（`server.host=127.0.0.1`, `port=60054`，
`[gateway] enabled=true`，**无 [access] 表**），`target/debug/tuck --config /tmp/tuck-live-test.toml`。
`POST /v1/security/gate` 返回：

```json
{"decision":"reject","effect":"None","observe_only":false,"reason":"gate=none — 本构建未启用 access feature；fail-closed 拒绝（I7：没有装门不得看起来像门通过了）; tool=probe job=live-gate-fix-20261219 index=0 args_len=2 labels=0; audit=none"}
```

⇒ 从源码 / 单测的判定变成了实机 HTTP 的判定。该临时服务已停止（60054 已关）。

### 实机 HTTP 两侧检查（2026-12-19 01:45）

同一隔离 Tuck 服务，加了 `[gateway] access_rules_path=...json access_observe_only=false` 与一条
allow rule（scope=probe, capability=probe_tool）：

- scope=probe, tool=probe_tool → `decision="pass"`, `effect="Allow"`, `observe_only=false`, audit seq=0
- scope=probe, tool=other_tool → `decision="reject"`, `effect="Deny"`, rule=`default_action`, observe_only=false, audit seq=1

⇒ 并非「一律拒绝」的常量；已有 allow 与 default-deny 都能区分。临时服务已停止（60054 关闭）。
（注：reason 前缀仍写 `observe_mode;` 是旧文案，即使 observe_only=false；可读性残债，不影响判定字段。）

### 实机总装：实际 Tuck 配置补上最小明确的准入表（2026-12-19 02:18）

gate=none 改 reject 后，读实际 `~/.helix/tuck/config.toml` 发现没有 `access_rules_path`；如果不补，
生产会全部被拒（这正是 fail-closed 后必须显式准入的意思）。已做：

- 备份：`/tmp/tuck-config-before-access-20261219.toml`
- 新增 `~/.helix/tuck/access_rules.json`：scope=anaphase，仅 5 个当前已装 Tentacle 工具
  （calc / weather / web_search / numbers / rate）的 allow rule；
- `config.toml` 增 `access_rules_path=...` + `access_observe_only=false`（未改其他字段）；
- 实机用真配置启 Tuck（60052）：
  - scope=anaphase, tool=calc → `decision=pass, effect=Allow, observe_only=false`，rule=allow-anaphase-calc；
  - scope=anaphase, tool=gt_access_check（未登记）→ `decision=reject, effect=Deny, rule=default_action`；
  - 测试后进程停止。
- 新工具（例如 MCP maps）**不会**被默认放行；需要添加显式准入规则后才可调用。
- Tuck `rs@7bcd861`：装表且 observe_only=false 的 reason 不再前缀 `observe_mode;`；测试通过。

## 追加 · 第二台真实 MCP Server：官方文件系统服务器（2026-12-19 02:44）

为了检验 amap server 没有的 rich fields，用 `@modelcontextprotocol/server-filesystem@2.5.0`
（npm 官方，无需 key；工作目录 `/tmp/mcp_fs_work`；A/B 同一 server / 同一 wrapper）；
A/B 仍同前（A: Learner manifest → Tentacle → proxy；B: official SDK client）。

**字段保真这次是 A FAIL / B PASS**（18 个工具）：

- 源 tools/list 每个工具都有 `title`、`annotations`、`outputSchema` 和 `inputSchema.$schema`；
  A 的 manifest **18/18 丢掉了 title、annotations、outputSchema**（manifest 顶层键没有这些）。
- `inputSchema` 原样比较 0/18 相等，因为 18/18 的 `$schema` 键被去掉；去掉 `$schema` 后 17/18
  语义相同，`list_allowed_directories` 多出 `required: []`（类型上无害，仍非逐字段相同）。
- 这与 amap 的“3 个字段全等、源无 rich fields”不同：在真 rich server 上，YB 的“字段损耗”是真的。

**成功调用**：`read_text_file` 读 `/tmp/mcp_fs_work/hello.txt`（无 key）

- B: `content[0].text = "hello from filesystem MCP\n"`，`structuredContent.content` 同；
- A: `ok:true`，data 包着同样的 content/structuredContent；
- ⇒ 这条不需要 key 的真实 server 已经成功走通 A 和 B（仍然不是 AMap 的语义 / 也不是 Tuck 端到端）。

**失败传播**：不存在的 path

- B: `isError:true`，text=ENOENT...；
- A: `ok:false`，error 里保留 MCP isError 的 ENOENT 文本。

**结论**：在第二台真实 server 上，A 三条过（失败/参数/成功）但字段保真明显失败：丢掉
`title/annotations/outputSchema/$schema`。这给后续裁 MCP-Learner 又添一格真实证据；
仍未直接归档（等 owner 依结果裁决），也不改变 AMap 成功语义 = UNMEASURED。

## 追加 · 依赖面扫描（2026-12-19 02:45）

`rg -i 'mcp[-_ ]learner|mcp_learner'` 的工作区结果：非本仓命中主要是
文档/README/ADR 叙述（ECOSYSTEM、PLAN、ADR-0009、Glove 计划），**未发现任何外部 Rust/Cargo 代码依赖**。
⇒ 将 MCP-Learner 降级为研究档案不会直接断生产代码；但这仍是所有权/方向级裁决（等 owner），
本轮不删仓、不改「母语」叙事。

## 裁决执行（2026-12-19 02:46）

依据上面的两次 A/B，MCP-Learner 默认路径退役：`Helix-MCP-Learner` 增加 `DEPRECATE.md` 与 README
横幅（commit `2fc67e3`），定位「研究档案」；不删仓、不拓展学习器、不改 CI-144/母语叙事。
后续 MCP：官方 MCP client SDK + Tentacle 薄驱动，执行经 Anaphase safety gate → Tuck。
CI-144 / 「母语」仍待裁；AMap 成功语义仍 UNMEASURED。

## 追加 · 退役后的替代路径：官方 SDK 1.32.3 薄驱动进 Tentacle（2026-12-19 02:47）

- 新文件：`helix-tentacle/scripts/mcp-sdk-bridge/{mcp_sdk_proxy.js,package.json,package-lock.json,README.md}`。
  Node 22 + 官方 `@modelcontextprotocol/sdk@1.32.3`；不再用 Learner proxy。
- ProcessTool 的 sidecar 查找改为**插件目录**（`<manifest.name>.manifest.json`），因此 bridge
  可以独立于 plugin 目录；`helix-tentacle` rs@177b3fd（`[large]`）。
- 实测（还是同一 official filesystem server）：
  - 16 个 stable manifests 由 Tentacle scanner 注册；
  - `fs-mcp.read_text_file` 读 `/tmp/mcp_fs_work/hello.txt` → top-level ok，content 正确；
  - 不存在路径 → `ok:false`，保留 ENOENT/isError 文本；
  - 这次走的是 **官方 SDK → Tentacle**（不是旧 hand-rolled JSON-RPC）。
- 尚未做的：把它挂进真实 Anaphase→Tuck 路径（需显式准入规则、Tentacle registry reset 等），
  以及 AMap 成功调用（无 key，UNMEASURED）。

## 追加 · 标准 SDK bridge 接入真实 fixtures 与 Tuck allowlist（2026-12-19 13:xx）

- `helix-tentacle/fixtures` 增加 3 个 read-only MCP 工具（read_text_file / list_directory /
  list_allowed_directories）；allowed root=fixtures/mcp_files；fixtures 共 8 个工具（原 5 + 3）。
- 依赖 `@modelcontextprotocol/server-filesystem@2.5.0` 安装到 bridge node_modules；Manifest
  `ci144.mcp_server.args` 指到该入口 + allowed root。
- 实际 `tentacle --transport stdio --plugins-dir fixtures`：8 注册、8 实例化；
  `fs-mcp.read_text_file` → `ok:true` 且 content 正确（hello）。
- 实际 Tuck config 的 allowlist 加了 3 条 scope=anaphase 规则；实际 Tuck gate 实测
  `scope=anaphase, tool=fs-mcp.read_text_file` → decision=pass, effect=Allow, observe_only=false;
  测试后 Tuck 停止。
- 还是 **不是完整 Anaphase 端到端**：Anaphase 进程/UI 未发一次实际调用（现有 Tentacle 进程
  10545 还是启动前加载的 5 fixture；等 `up` 重启才见 8）。未新增写/删工具、未扩大 allowed root。

## 追加 · 全路径实测：真实 TUI → Anaphase → Tuck → Tentacle → 官方 MCP SDK → filesystem（2026-12-19 13:02）

隔离栈（不碰用户的 50051）：Tentacle grpc 50055（fixtures，8 工具）、Tuck 60052（真实 config、
8 条 allow rule）、reasoning stub 8089（只做工具选择，不调 LLM）。TUI 通过
`ANAPHASE_CONFIG=/tmp/mcp-fs-e2e.toml` 跑临时 session 路径。

- 用户消息（经 TUI 输入）：`please call fs-mcp.read_text_file on hello.txt and tell me content`
- session events（run-65b6a7406fdf2ea0-p006b260d6a000000）：
  `assistant/attempt → "planned calls: fs-mcp.read_text_file"` → `tool/call` →
  `tool/result ok:true`（content = "hello from the official MCP filesystem server\n"）→
  `verdict/status Met` → `assistant/reply "REAL_TUI_MCP_OK: ..."` → `turn/end success`
- Tuck audit chain seq 46：`source=security_gate, decision=pass, effect=Allow,
  rule=allow-anaphase-fs-mcp-read_text_file, tool=fs-mcp.read_text_file` ⇒ gate 真被调用、不是缺席。
- TUI 屏显示成功回复；之后临时 50055 / 60052 / 8089 服务全部停止，用户 50051 保持原样。

⇒ 这条是 **TUI → Anaphase → Tuck → Tentacle → 官方 SDK → MCP 文件读** 的真实成功路径。
限制：LLM 由 stub 代替（工具选择是 stub 写死）；这不是 AMap 成功语义（AMap 仍 UNMEASURED），
也不是对真实模型选择准确率的测量。权限只允许 fixtures 下三个 read-only 工具。

## 追加 · 真实模型（非 stub）跑通同一路径（2026-12-19 13:02）

- 隔离栈：Tentacle 50055 (fixtures, 8 tools) · Tuck 60052 (真实 config，8 allow) ·
  真实 reasoning endpoint/model（从用户配置拷贝；未打印 key）。临时 session 路径。
- 用户消息：`Please read /Users/.../fixtures/mcp_files/hello.txt and tell me what it says.`
  （**没提工具名**）
- 结果：真实模型 `agnes-2.5-flash` 自己 `assistant/attempt = "planned calls: fs-mcp.read_text_file"` →
  `tool/call fs-mcp.read_text_file` → `tool/result ok:true` → `verdict Met` →
  `assistant/reply: The file says: "hello from the official MCP filesystem server"` → `turn/end success`。
  `run-734df7b6525f8bd8-p006b260f35000000`。
- Tuck audit chain seq 47：decision=pass, effect=Allow, rule=allow-anaphase-fs-mcp-read_text_file。
- 测试后 50055/60052 已停，用户 50051 保持原样。
- **这是第一条真实模型、真实工具选择、经过 Tuck gate 与 Tentacle 的成功 MCP 调用**；
  AMap 成功调用语义仍 UNMEASURED（无 AMAP key）；没测长期稳定性/选择准确率（n=1）。
