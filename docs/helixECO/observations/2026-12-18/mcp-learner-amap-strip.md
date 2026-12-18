# MCP-Learner × amap-maps-mcp：剥皮实测（2026-12-18 15:11）

问题：MCP 官方 server 与 Helix 看到的形状是否相同？只差 MCP-Learner 这层"剥皮"吗？

## 结论

**"形状相同"在 tools/list 的 12 个名字上成立；不是可互换的同形。** 真正 rip 出来是
12 个 CI-144 manifest，但 **MCP-Learner 生成的 mcp_proxy.js 原来只是占位实现（返回 ok:true，根本不连 MCP）**。
已把假成功改成 fail-closed，并补了 `mcp-learner call`（McpClient JSON-RPC 真调用）。
用占位 key 调用，社区 server 已走到高德：`status=0 / INVALID_USER_KEY / infocode=10001`
—— **成功调用仍未验证：没有真实 AMAP key**。官方包也同一错误但标记 isError。

## 输入

- 社区目标：[longyuan1996/amap-maps-mcp](https://github.com/longyuan1996/amap-maps-mcp) commit `841202e`；MIT；
  用 `git clone` + `npm ci` + `npm run build` 构建成功（README 的 npx npm 包 404，不能按它跑）。
- 官方参考：`@amap/amap-maps-mcp-server@0.0.8`，npm 可获取；也确实是 12 个同名工具。
- Node v22.23.2, npm 10.9.8。当前 shell `AMAP_MAPS_API_KEY` 未设置。
- MCP-Learner 基线 `3ac856b`：`cargo test` 64+3+1+3 = **71 passed**（README 42+1 failed 已过期）。

## 剥皮结果（两套 server 都测）

| | 社区 repo | 官方 0.0.8 |
|---|---|---|
| tools/list | **12** | **12** |
| 同名 12 个？ | 是 | 是 |
| 同名工具的 inputSchema 完全相同？ | **否** | — |
| 参数更多 | 社区（如 maps_direction_driving 12 个 property vs 官方 2；公交社区要求 city1，官方 city+cityd） | 少 |
| 对占位 key 的 maps_geo 结果 | JSON 文本 `status:0 INVALID_USER_KEY`，**没有 isError** | 报 `isError`/Tool error |

所以"官方可以，Helix 也可以"的**同形**只在协议/工具名层；参数 schema 不同，不能拿官方包当社区包的
静默 drop-in fallback。官方包是比对的参照物（"巨人"），不是替代品。

## MCP-Learner 实跑

`AMAP_MAPS_API_KEY=placeholder mcp-learner learn --command node --args <build/index.js> --name amap-maps ...`

- Discovered 12 → Extracted 12 → Generated 12.
- post_learn L1：**stable=3，staging=9，rejected=0**。
  - stable（名称规则 inferred LOW，但 `trusted=false`）：maps_text_search / maps_around_search / maps_search_detail。
  - staging 9 条全部是 R005：`UNKNOWN` 风险（origin unknown，source none）。**不是错误、不是静默通过**。
  - `maps_geo` 也在 staging —— 要真调用它，得人工复核风险等级。
- manifest 缺陷（实测）：
  - `permissions.network = []`，而高德调用是 HTTPS 外网请求（12/12 都是空）；
  - `ci144.mcp_server = {command,args,transport}`，**没有 env**；`learn --help` 也没有 `--env`；
  - `args` 是 `/tmp/amap-community/build/index.js` 绝对路径；移目录即断；
  - `integrity.hash` 是自算的 proxy 文件哈希。

## 发现的假成功（已修）

原 `ensure_mcp_proxy_exists` 写的 `mcp_proxy.js` 里：

```js
const result = { ok: true, data: { tool, params, serverConfig,
  message: "MCP Proxy placeholder — replace with tentacle-transport-mcp in production" } };
```

它**不启动 MCP Server，不调工具，却返回 ok:true**。如果看门只看 `ok`，这会把"剥皮成功"错报成
"调用成功"。

已改（MCP-Learner `3210102`/`7f696a2`）：
1. 生成 proxy 改为 `console.error(...)` + `process.exit(1)`，不再输出假成功；
2. `mcp-learner call --command ... --args ... --tool maps_geo --params '{...}'`
   用现有 McpClient 做真实 `initialize → tools/call`。
   - 社区 server + 占位 key：`{"status":"0","info":"INVALID_USER_KEY","infocode":"10001"}`（rc 0，server 没有 isError）；
   - 官方 server + 占位 key：`Error: Server("Tool maps_geo returned error")`（rc1）。
   — 社区 server **不会把 status=0 标 isError**；调用层必须看 payload，否则还会假绿。
3. `cargo test` 改后仍 71 passed；重学仍是 12 个（stable 3 / staging 9）。

## 还没做到 / 下一步

- **没完成真实成功调用**：缺有效 `AMAP_MAPS_API_KEY`。当前只验证了网络/协议/错误原文。
- **没接通 Helix 完整链路**：`mcp-learner call` 是独立 CLI；尚未经 Tentacle → ProcessTool/Anaphase →
  Cellrix。Tentacle 的 ProcessTool 启用的是占位 proxy（现在会 fail-closed）；需要真正 relay 或加载 MCP client。
- 需人工修：requirements/env、permissions.network、`maps_geo` UNKNOWN 风险。
- 未动 Glove / 进度感（本回合优先把 MCP 这条从"计划"推成实测）。

## 追加：通过 Tentacle 走真实 MCP client（2026-12-18 16:08）

按 owner 的边界要求：正式 MCP 执行必须经 Tentacle，不经 `mcp-learner call`。

- 修 MCP-Learner 生成的 `mcp_proxy.js`：改成 Node 内置模块实现的**真实 MCP JSON-RPC client**
  （spawn server → initialize → notifications/initialized → tools/call → 检查 isError），
  不再占位。`MCP-Learner 3a4782a`。
- 修 `helix-tentacle` 的 ProcessTool：从同目录 `<manifest.name>.manifest.json` 读 `ci144`
  并作为第 4 个 argv 传给 proxy（不猜 command / key）。`helix-tentacle b0bd878`。
- 实测（在 `/tmp` 重学 12 个）：
  - **stable**：Tentacle 扫描 3/3 成功；`amap-maps.maps_text_search`（keywords=北京大学）
    从 stdin `{"tool":...}` 进入 → Tentacle → proxy → MCP server → 高德；
    返回外层 `ok:true`，内层是 `status:0 / INVALID_USER_KEY`（占位 key）。
  - **staging**：Tentacle 扫描 9/9 **跳过**，原因
    `invalid manifest JSON: unknown variant "unknown", expected "normal" or "critical"` —
    MCP-Learner 的 `security_level:"unknown"` 与 Tentacle 的 SecurityLevel 枚举不兼容。
    ⇒ maps_geo 等 9 个根本不会注册；不是"已审核未启用"。
- 另：社区 AMap server 不把 `status:0` 标 isError ⇒ Tentacle 外层 `ok:true` 但业务失败。
  下游必须查 payload status，不能把 `ok` 当"成功"。

**仍未做到**：有效 key 的成功调用；经 Anaphase→Tuck 的完整路径（本轮只测了 Tentacle stdio 直接输入）；
UNKNOWN 风险如何接入 Tentacle 而不丢安全语义。下一步：决定 Unknown 的显式执行语义（阻止/需确认）
并补 `permissions.network`/env 要求；不该直接把它映射成 normal；再测 Cellrix/Anaphase。
