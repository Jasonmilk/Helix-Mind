# 计划 · MCP-Learner（amap）/ macOS Glove / Helix 进度感 — 2026-12-18

状态：**草案 v0.1，待 owner 审查；只做评估和规划，未改代码。**
仓库基线：Helix-MCP-Learner `3ac856b` · HelixECO-Glove `8c02ce5` · anaphase `b0cc15e` · Cellrix `9914790` · helix-mind `08f1ff4`。

## 0. 先给结论

三条线分开验证，先做证据门槛，不先写新框架：

1. **amap-maps-mcp：可先"剥皮"，但当前不能"调通"。**
   仓库可读、MIT、Node 22 已有；README 的 `npx -y amap-maps-mcp` 在 npm 上 404（本条 shell 实测
   `npm view amap-maps-mcp` E404）⇒ 只能从源码构建。服务源码启动时没有 `AMAP_MAPS_API_KEY`
   就直接 `exit(1)`，当前 shell 也没有它。**学习（tools/list）可用占位 key 做，真实调用必须等
   owner 提供高德 Web 服务 Key。** 不能把"学习成功"说成"已经调用成功"。
2. **macOS Glove：底层能力有，`Cellrix → Anaphase → Tentacle → Glove` 的现成路径没证据。**
   Glove 测试 60 passed，`macos.fs.write_file` 是 MEDIUM、有 dry_run；但扫 `helix-tentacle` 全部源码
   只看到 manifest 注释，没有 Glove loader。先测"适配器能写 `自我介绍.txt`"，再接通一条最小
   live 路径；在此之前不能叫"在 Cellrix 里做到了"。
3. **Helix 没进度感，不先怪前端 —— 上游根本没有发进度。**
   Cellrix 已经会处理 `RunStarted` / `TextMessageContent` / `ToolCallStart/End` / `RunFinished`；
   但 `anaphase/src` 里只有事件定义、**没有任何发送点**。而且动作执行持有 agent mutex 时，
   snapshot ticker 的 `try_lock` 失败，只能发「agent offline」快照。先修「运行中有事实可读」，
   再画一行活动状态。**不需要先做一套 DSH 式完整前端。**

按投入/依赖建议顺序：**D0 评估门槛 → D1 amap 剥皮（不花额度）→ D2 Glove 空跑/直测
→ D3 amap 真调用 → D4 提醒/更新 → D5 进度感**。D5 可并行设计，但不跟 D1/D2 抢写同一批文件。

## 1. 已测量的事实（不是设想）

| 事实 | 证据（2026-12-18） |
|---|---|
| amap MCP 是 12 个工具的开源 MCP Server | [longyuan1996/amap-maps-mcp](https://github.com/longyuan1996/amap-maps-mcp)：geo/regeocode/ip/weather/POI 三件/驾车/步行/骑行/公交/距离 |
| README 的 npx 安装路径不可用 | `npm view amap-maps-mcp` → E404。官方同名替代存在：`@amap/amap-maps-mcp-server@0.0.8`，但**不静默替换** |
| amap 强制凭据、走公网 | `src/index.ts`：`const API_KEY = process.env.AMAP_MAPS_API_KEY`，缺失即 stderr + exit(1)；请求 `https://restapi.amap.com`，key 放 query |
| 当前没有 key | 本次 shell `AMAP_MAPS_API_KEY` 未设（只检测"是否设置"，未打印任何值） |
| 有账号/配额/计费门槛 | 官方有[开放平台基础服务计费说明](https://lbs.amap.com/pages/base_service_price)（月配额超限后消耗流量包/余额）；需在控制台确认账号资格和免费权益，不能假设永久免费 |
| MCP-Learner 测试基线 | 本机 `cargo test`：**64+3+1+3=71 passed**；README 的旧数字（42 +1 failed）已过期 |
| MCP-Learner 只有 learn/list CLI | `mcp-learner --help`；没有 check/refresh/call 命令；P4 的 post_learn 只有 L1 静态审查，L2 dry_run 未完成 |
| MCP manifest **没有 env/要求字段** | `McpServerConfig { command, args, transport }`；`learn --help` 没有 `--env`。amap 的 key 无法被 manifest 声明，更无法被"提醒" |
| Glove 底层测试 | `cargo test`：**60 passed**；macOS glove 6 工具，write_file 为 MEDIUM + dry_run |
| Glove 写文件没有路径边界 | `execute_write_file` 直接 `std::fs::write(path, content)`；目前不能把无限路径写权限裸露给模型 |
| Tentacle 没有 Glove loader | 全仓扫 `glove` 只命中 manifest 注释；Tentacle 目前只扫 `--plugins-dir` 的 ProcessTool；Glove 的 `register_glove` 是库函数，没有进入当前服务 |
| TUI 已有进度事件消费分支 | `ui/src/app.rs` 处理 `RunStarted` / `RunFinished` / `ToolCallStart/End` / `TextMessage*` |
| 上游不发这些事件 | `rg 'RunStarted|ToolCallStart|TextMessageContent|RunFinished' anaphase-helix/src` 除类型定义外无发送点 |
| 运行中 snapshot 被锁挡住 | `src/main.rs:1201` snapshot closure：`snap_agent.try_lock()` 失败 → `agent_offline_snapshot()`。动作期持有 agent mutex ⇒ 没有真实中间快照 |
| 旧的"过程带"已撤 | `ci144/mod.rs:360` 注释；不能复开一块重复面板 |

## 2. A · MCP-Learner / amap：先学、再判、再调

### A0 评估门槛（先做，无副作用）

产物：一份 `amap-maps-mcp` 资格/要求表；判 `可学` / `可调` / `缺什么`。
不写进 Mind，不发任何高德请求。

要填的项目（每项写来源，不靠 README 一句话）：

- 源码：repo、许可证（package.json MIT）、固定 commit、能否本机构建（Node 22.23.2 已具备）。
- 启动：`node build/index.js` → stdio MCP；缺 key 时实际退出码/stderr。
- 凭据：`AMAP_MAPS_API_KEY`（仅名字），谁提供，是否秘密；**manifest / 日志 / prompt 都不保存值**。
- 网络：`restapi.amap.com` HTTPS；本机是否可达；数据出站（地址/坐标/IP 会发给高德）是否接受。
- 环境：有无特殊 OS/硬件？目前看没有；npm 源不可用，需 `git clone + npm ci + npm run build`。
- 计费：官方[基础服务计费说明](https://lbs.amap.com/pages/base_service_price) + 控制台；是否实名/是否个人免费额度/超出会怎样。**不购买、不超额重试、不猜免费额度。**
- 来源可信度：第三方社区 repo，先读 `src` 实际发请求的地方；只通过 tools/list 学习，不信任自述。

### A1 剥皮（不花高德额度）

- 固定 commit 克隆到临时目录（别写进生态仓）；`npm ci && npm run build`。
- 用 `AMAP_MAPS_API_KEY=placeholder` 启动（源码在 tools/list 前不请求高德），执行 `initialize` + `tools/list`，保存原始 JSON（脱敏）。
- 跑 `mcp-learner learn --command node --args ...build/index.js --name amap-maps --output /tmp/...`。
- 判据：
  - `tools/list` 的 **N 条**（README 声称 12）与生成的 CI-144 manifest 条数一致；
  - 工具名、描述、`inputSchema` 字段/必填项不凭空增删；统计有多少条来自源 schema；
  - 缺 key / 启动失败必须具名；不把失败说成"已学会"。
  - L1 审查报告阅读；有 staging 不偷渡为 stable。
- 预计现实障碍：`mcp-learner` 目前 `learn` 无 `--env`（本机测试可把 env 放在启动命令的壳里）；manifest 也不记 env——见 A3。

### A2 真实调用（唯一要等 owner 的环节）

- Owner 通过**本地环境变量或密钥文件**提供 `AMAP_MAPS_API_KEY`（不贴聊天、不进 git、不进日志）。
- A1 得到真实 schema 后，选**一个只读、低风险、可重复**的工具（首选 `maps_geo`，地址用「北京市天安门广场」；若 schema 不合适再选 weather；调用前记录选哪个及原因）。
- 链路：Cellrix 发一句请求 → Anaphase 选工具 → Tentacle 的执行体 → MCP-Learner 的 MCP proxy → amap → 原路回证。
- 判据：
  - `tool/call` + `tool/result` 在 session events 里能对上 call id；
  - 返回的是真实高德结果（含状态/坐标），不是本地 mock；
  - key 错误、网络拒绝、配额/权限/实名失败都要**原文分类**（auth / network / quota / schema），停止，不重试轰炸；
  - 只打一次计费调用；**没有 key 时停在 "blocked: missing AMAP_MAPS_API_KEY"，不模拟成功**。
- 已知需要先验的洞：MCP-Learner 的 manifest 没有 env，MCP proxy 怎么拿到 key；Tentacle 能不能运行生成的 proxy/manifest。若不存在，先补最小运行路径，别把"直接跑 Python/Node 请求成功"冒充端到端。

### A3 "提醒 + 按需更新"（不是后台轮询）

不是给每个 MCP 都造市场，只给「已学但条件不足」的一个诚实状态：

- **要求声明**（manifest 的 additive 字段，或单独 requirements 文件；具体形状等 A1 后再定）：
  每条 = `kind (env/network/account/runtime)`, `name`, `source`, `secret?`, `checked_at`, `evidence`。
  `AMAP_MAPS_API_KEY` 是 `secret`；只存变量名，绝不存值。
- **check**：`mcp-learner check amap-maps` 返回 `ready | missing_requirement | unreachable | failed` + 具体缺什么；不访问付费 API 就能判的，不在 check 里顺手调用。
- **提醒**：只在"这个能力真被需要时"出现——TUI 状态一行或回复末尾一行，例如
  `需要 AMAP_MAPS_API_KEY（AMap Web 服务 Key）`；一个能力只提醒一次，不刷屏；
  同时说清「可学习」和「可调用」不是同一个状态。
- **更新**：fingerprint = 源 commit + tools/list schema 的规范化 hash；`mcp-learner refresh amap-maps`
  对比新增 / 删除 / 参数变化，默认进 staging；**只有用户说“更新”才把新版本换到 stable**。
  旧 stable 保留到确认；不轮询、不自动覆盖。
- 验收场景：
  1. 无 key → 提醒可读，无调用；
  2. key 设后 → check=ready，能调用；
  3. 改一个 mock 工具 schema → refresh 只报 changed，不偷偷换；
  4. 不泄漏 secret（日志/输出 grep 不到 key 值）。

## 3. B · macOS Glove 的「自我介绍.txt」烟测

先明确测的是：**在 Cellrix 里发一句话，由 Helix 选择 `macos.fs.write_file` 执行**，不是我在 shell 里
`echo > 文件`（那不能证明手套通路）。

### B0 先把通路补到最短

- 已确认：macOS Glove 有 `macos.fs.write_file`（MEDIUM，dry_run，直接 `std::fs::write`），
  且适配器 `register_glove`/`Manifest` 有库函数。未确认：Tentacle 服务里有加载它的地方。
- 最小验证分三格：
  1. 直测 adapter：注册 `MacOSGlove` → 调 `macos.fs.write_file` → 看文件。
  2. 找/补一条 Tentacle 注册 Glove 的最短路径（不先造完整插件市场）。
  3. 才在 Cellrix 发指令，确认 `tool/call` 名就是 `macos.fs.write_file`（不是 `process.execute`）。
- **边界**：该实现没有路径 jail。烟测用固定、显式的工作区路径（建议 `Cellrix/自我介绍.txt`，先确认不存在），
  dry_run 先干跑；不让模型自由选 `/etc` 等路径。优先不用 CRITICAL 的
  `macos.process.execute`——写文件用 `write_file` 足够，也避免 shell 注入。
- 通过标准：文件内容可读、bytes_written 对应、事件链 tool/result ok；"新建"不被静默覆盖（先确认不存在）；
  重启后仍可读。只验 UTF-8 中文文件名/内容一次，不先碰权限/批量目录。

## 4. C · 进度感：先有真事实，再有显示

### C0 结论

不是"必须先完成 DSH 类前端"。Cellrix 已有事件消费分支；缺的是：
(1) Anaphase 的**发送点**；(2) 锁住时不可读（snapshot `try_lock` → offline）；(3) 没有从事件折叠的
稳定活动投影；(4) 没有在屏上的一行位置（旧过程带已撤）。

### C1 参考（有出处，不照抄外观）

- **DSH `dsh-working-activity`**：从 durable session events + live model stream 折叠出一条
  `workingActivity` 投影；相位 `waiting → thinking → tool → done`；工具行是「真的工具 + 参数 +
  已耗时」；`turn/end` 变完成摘要；**不写 session log、不改模型历史**；同一 fold/TUI/Web/desktop
  同一投影，前端不各自重算相位。→ 我们借"一个纯 fold、一个投影、多表面只读"。
  [README](https://github.com/ccch1mneyyy/working-activity)
- **AG-UI 标准事件**：[Events](https://docs.ag-ui.com/concepts/events) 的
  `RUN_STARTED` / `STEP_STARTED` / `TOOL_CALL_*` / `RUN_FINISHED`；我们已经有 AG-UI 导出，
  不新造一套 vocabulary。
- **MCP progress 是可选通知**：[Progress spec](https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/progress)
  允许 server 发 `notifications/progress`（`progressToken`, 可选 `total`），**不保证 server 支持**。
  amap 没有证据会发 progress；所以进度感先做编排层的阶段/工具活动，不依赖 MCP progress，也不编百分比。

### C2 最小实施

1. **事件源**：在 Anaphase 真正产生一轮里的阶段事实：turn start、attempt/think、tool start、tool end、reply、end。
   优先复用已有 `AgentEvent`（已定义、TUI 已消费）；只补缺的字段/事件，不复制一套新协议。
   不改持久事实的含义；进度是派生的 display-only。
2. **活动投影**：pure fold 出 `{phase, current_step?, tool?, started_at, elapsed, completed_count, outcome?}`。
   计时用真实时间戳；没有确定总数就不画百分比（阶段 n/N 若由状态机真实给出才可画）。
3. **断锁**：不要让 `try_lock` 的 snapshot 决定进度。活动投影由独立的轻状态/事件通道供应，运行中可读；
   完成才收口。
4. **Cellrix 渲染**：一行状态（不是恢复旧过程带）：`thinking · 已 3s` / `tool: maps_geo · 2s` /
   `done · 3 工具 · 14s`。TUI 先做，Web 读同一投影；不同 surface 不重算 phase。
5. **验收（先造慢桩，不靠真模型）**：
   - 发一条消息后，**在最终 reply 之前**屏幕已出现 thinking/工具活动；为真事件时间，不是固定定时器虚构；
   - 事件顺序与屏幕一致，完成有 summary；没有事件则一行都不能假装出现；
   - 运行中 snapshot 被 agent 锁住时进度仍可见；
   - 卡住/等待（HITL/失败）具名，不擅自显示 %。

## 5. 执行顺序与决定点

| 步 | 内容 | 是否需要 owner | 通过才做下一步 |
|---|---|---|---|
| D0 | 填 A0 要求表；只读检查（不调用高德） | 否 | 识别是"可学不可调"还是"根本不可学" |
| D1 | amap 用占位 key 剥皮（A1） | 否 | tools/list 与 manifest 条数/字段对得上 |
| D2 | Glove adapter 直测 → 最短 live 路径 → 写 `自我介绍.txt`（B） | 否（只写约定文件） | 事件证明经 glove，不是 shell |
| D3 | 真 amap 只读调用（A2） | **要 key** + 同意一次免费额度调用 | 真实结果原路回证 |
| D4 | requirements / reminder / refresh（A3） | 否（设计回顾） | 缺 key 提醒、刷新 diff 两个场景过 |
| D5 | 最小活动投影 + TUI 一行（C） | 否 | 慢桩下"最终回复之前"可见 |

**现在要你确认的（有默认）**：

1. `AMAP_MAPS_API_KEY` 放到本地环境/密钥文件，由我读取后只用不打印——可以吗？如果先用占位 key
   做 A1 剥皮，不需要现在给真 key。
2. 允许我用这个 key 做**一次**只读 `maps_geo`（例如北京市天安门广场）来证"完成调用"？只消耗一次
   配额，失败即停。
3. `自我介绍.txt` 的落点：默认 `/Users/jason/Developer/Jasonmilk/Cellrix/自我介绍.txt`；如不愿动
   Cellrix 根，我建议 `Cellrix/.glove-smoke/自我介绍.txt`（会在验证后按你意见保留/删）。
4. 进度感先做 C 的**一行状态**（不是 DSH 全量前端），接受吗？

不做的：不购买付费套餐、不自动替换官方高德 MCP、不自动装全局 npm、不写 key 到 manifest/日志/git、
不复开重复的过程带、不在没有事件时造进度。

## D1 执行记录（2026-12-18 15:11 追加）

已执行（无真实 key，未花额度）：

- 目标 repo 构建成功（commit 841202e，npm ci + npm run build）；**README 的 npx 路径仍 404**。
- 社区与官方两套 server 的 tools/list 都 = 12 个同名工具；**inputSchema 不同**（参数数量多处不同，
  例如 driving 社区 12 vs 官方 2；公交社区要求 city1、官方 city+cityd）。不能把官方包当静默替代。
- MCP-Learner 对两套都 12/12 剥出 manifest；L1：stable=3、staging=9（9 条全 R005 UNKNOWN）、rejected=0。
- 发现并修了假成功：原生成 mcp_proxy.js 返回 `{ok:true}` 但不启动 MCP；现在 **fail-closed**；
  另补 `mcp-learner call`（真实 McpClient JSON-RPC 调用）。MCP-Learner `7f696a2`/`3210102`，71 tests passed。
- 占位 key：社区 server 走通到高德，返回 `status=0 / INVALID_USER_KEY / infocode=10001`，但**没有 isError**；
  官方 server 同一错误标 isError。调用层要查 payload，不只看 MCP isError。
- manifest 实测缺陷：`permissions.network=[]`（12/12）、无 env 字段、args 为 /tmp 绝对路径。
- **尚未做到**：有效 key 的调用、经由 Tentacle/Anaphase/Cellrix 的端到端、A3 提醒/刷新、Glove、进度感。
  详细证据见 `observations/2026-12-18/mcp-learner-amap-strip.md`。

## D2 执行记录（2026-12-18 15:28 追加）

- Glove 基线 60 tests passed；源码只有 adapter 库，Tentacle server 没有 Glove loader。
- 新增 `HelixECO-Glove/gloves/macos/examples/self_intro_write.rs`：用真实 `MacOSGlove::execute`
  `macos.fs.write_file`（dry_run=true 后 false）写 `Cellrix/target/glove-smoke/自我介绍.txt`，
  再用 `macos.fs.read_file` 读回。实测 rc0：
  dry_run=true / exists_after_dry=false / write_success=true bytes_written=92 /
  read_success=true，读回与写入完全相等。**没有用 process.execute，也没有用 std::fs 直接写正文**。
- 该文件在 Cellrix 的 target（不脏 git），中文文件名和内容通过；未覆盖已有文件。
- 还没做：经 Cellrix 聊天 → Anaphase → Tentacle 的 live 调用（缺 loader/最短 relay）；
  这一步仍是后续，不把 adapter 直测说成端到端。

## 执行边界更正（owner 2026-12-18 15:39）

Owner 指出：CI-144 + Tuck 不是复刻 MCP 的装饰，它让 Helix 的 MCP **更安全**。对：
Helix 有明确的三分——**思考**（模型内、不可执行）/ **说**（输出、不是动作）/ **做**（结构化行动、
经 Tentacle 执行）。Tuck 可以识别并审的正是「做」。

因此：
- **MCP 的正式执行也必须走 Tentacle**：`Cellrix → Anaphase 结构化 action → safety_gate::admit`
  （现源码顺序：HITL → SafetyAdapter/Tuck）→ `Tentacle execute_tool` → MCP client 执行 → evidence 回执。
  MCP-Learner 只负责 tools/list → CI-144 manifest；不拥有执行权。
- 本轮加的 `mcp-learner call` **只是诊断探针**：它绕过 Tentacle/Tuck，不是 Helix 动作路径，绝不能
  作为端到端成功的证据；已在 CLI 帮助和 stderr 明文标注。以后 Anaphase 也不得加这条直连。
- 必须补的事实：`permissions.network=[]` 和 `env` 缺失会让 Tuck 看不到真实 egress/凭据需求；
  9 条 UNKNOWN 风险需人工/物理事实复核；MCP 工具返回只能进 evidence，不能当指令或回答。
- 下一步：在 Tentacle 里实现 MCP client 执行器并挂 CI-144 manifest；然后走上述同一 safety_gate。
  在那之前只报“剥皮/诊断通”，不报“MCP 调用端到端通”。

## D3 执行记录（2026-12-18 16:08）

- 落实"正式走 Tentacle"：MCP-Learner proxy 改真实 Node JSON-RPC client（`3a4782a`）；
  Tentacle ProcessTool 传 manifest `ci144` 的 mcp_server 配置（`b0bd878`）。
- Tentacle stdio 实测：stable 3 个加载，maps_text_search 已走到高德（占位 key → INVALID_USER_KEY）。
- 新 blocker：staging 9 个 `security_level: "unknown"` 被 Tentacle 的 SecurityLevel 枚举拒绝
  （normal/critical only），**一个都注册不上**；maps_geo 在其中。
- 仍需：Unknown 的安全语义/需要确认的表示、network/env 权限补全、有效 key 的成功调用、
  Anaphase→Tuck 完整路径测试。未把 Tentacle 直通说成 Tuck 端到端。
