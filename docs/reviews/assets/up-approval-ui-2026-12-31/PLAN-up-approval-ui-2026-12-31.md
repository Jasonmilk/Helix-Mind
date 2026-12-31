# 计划：up Critical 审批 UI opt-in 接线 + WebUI 动作面补齐（2026-12-31）

## 目标与边界

- 唯一可写仓：`anaphase-helix`（`rs@1a45052`）与 `Cellrix`（`rs@567e416`，上一张卡未提交工作树）；其余四仓（`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind 88d0943`、`FlowModus 94d5f22`）只读且不碰。
- 不 commit / push / merge；不改默认 → Foundation 的切换路线；不重开 3c 审批协议改造；不把 handle 暴露给 WebUI。
- 终态：`ANAPHASE_RUNTIME=foundation` opt-in 时 `up` 启动真实 `cellrix-cli serve --exec "live-agent ..."`，WebUI 能完成正常对话、模型偏好 default/auto/group/manual 写回并下一 Turn 生效、会话切换/刷新保持 period 锚点、428 待批展示/复制 operator 命令/显式续接/工具结果/单条调用边界说明；未 opt-in 时默认 `up` 仍走旧 Anaphase stdio WebUI 且正常聊天。

## 步骤、判据与测量

### P0 基线冻结与红线
- 判据：六仓 HEAD 与 handoff 一致；Cellrix 现有未提交改动原样保留；四只读仓 `git status --porcelain` 为空。
- 测量：`git -C <repo> rev-parse --short HEAD && git -C <repo> status --porcelain`。
- 停止线：任何只读仓出现改动、或需要修改 Tuck/Tentacle/Mind/FlowModus 才能继续时停下汇报。

### P1 Anaphase HTTP 最小接口与模型偏好生效
- 在 `foundation_entry.rs` 增加 `GET/POST /v1/model-preference`：
  - GET `?conversation_id=`：空/缺省读 `_new.json` 草稿；非空校验格式 + 必须存在于 `/v1/sessions` 分组根，再读根偏好；返回 `{ok, conversation_id, preference}`，损坏/未知会话/不可用具名拒绝。
  - POST body：`mode` 必须 `default|auto|group|manual`；字段白名单与组合严格校验（manual 需 supplier/model、group 需 group、auto/default 不带选择字段）；未知字段/控制字符/非法 mode/未知会话 400/404/503 具名拒绝；保存/清除写真实 `model_preference` 文件并返回 canonical `preference`。
  - 在 `main.rs` 注册路由；不改变 `/v1/chat` 合同。
- 修复 Foundation 续聊偏好作用域：`run_chat` 续接时解析父 period 的 `conversation_id` 根，`ConfigRoutePort` 对续聊加载根偏好；新会话仍走 `adopt_draft(period_id)` 把草稿固化到新根。无偏好时保持既有路由行为。
- 判据：真实 HTTP 测试验证 default/auto/group/manual 写回、GET 持久、未知/坏参数具名拒绝、续聊 Turn 报告 `route` 使用偏好（manual/group/auto 可区分）；新会话草稿首 Turn 固化。
- 测量：单测 + 真实 up E2E + 读取生成的 `model_preference` 文件与 chat 返回 `route`。
- 停止线：协议字段/既有 `Foundation` 主路径测试红；或偏好无法在续聊实际路由体现。

### P2 up opt-in 接线（默认不回归）
- `ANAPHASE_RUNTIME` 为 Foundation（沿用现有解析规则）时才启用 live-agent WebUI；解析非法值 fail-closed 具名错误。
- 解析 live-agent 真二进制：`HELIX_LIVE_AGENT` 环境覆盖，否则 `<workspace_root>/Cellrix/target/debug/live-agent`；必须在启动前校验存在且可执行，缺失/不可执行 `fail_closed` 具名报错 + `cd Cellrix && cargo build -p live-agent` 提示；不得静默回退旧 WebUI/空白面板。
- opt-in 时 `cellrix-cli serve --mode stdio --exec "<shell-quoted 绝对 live-agent 路径> --mode stdio http://127.0.0.1:<snapshot_port>"`；日志明确写出 WebUI transport；默认路径 exec 仍是原 Anaphase launcher。TUI 仍走原 Anaphase stdio，在报告如实说明 opt-in 下 WebUI/TUI 语义差异。
- 判据：opt-in 下 `ps/日志` 显示 live-agent 及 `--exec` 绝对路径；未 opt-in 下 `/v1/runtime/info` 为 legacy 且 WebUI 子进程是 Anaphase launcher；缺失 live-agent 负例 exit 非 0 且日志含具名错误与 build 提示，不启动栈。
- 测量：`up_fail_closed` 新负例 + 真实 up E2E（opt-in 与默认各一条）。

### P3 Cellrix live-agent 动作面与真实状态投影
- manifest 真实性：暴露面只保留并补齐 `send_message`、`resume_session`、`set_model_preference`、`resume_approval`；过滤上游 `status` / `steer_message` 死动作；不提供 approve/deny/freeze。
- `resume_session` 新合同：`{conversation_id, period_id}`，两者同空 = 新会话；同非空时校验二者真实归属（period 必须属于该 conversation root）再设置 period 锚点与当前根；混合空/不存在/越权失败具名拒绝。保留旧 `index` 兼容时仍解析为真实 period 锚点，不削弱语义。
- `set_model_preference`：校验白名单/组合；仅作用于当前选中会话（无根即新会话草稿）；单次 POST `/v1/model-preference`，校验响应 canonical 回显后更新投影；失败具名不伪造成功；下一 Turn 由 Anaphase 真实生效。
- 投影刷新：live-agent 从真实 `/v1/sessions` + `/v1/events?id=` 构建会话列表（`conversation_ids` + 分支）、选中会话对话记录（user/message + assistant/reply）、status 节点 `conversation_root` / `period_anchor` / `model_preference` / 最近真实 `active_model`；每次 send_message（含 428）、resume_session、set_model_preference、resume_approval 后推送新 Snapshot；重连/页面刷新后 `/api/state` 仍返回同一选中锚点。
- Cellrix WebUI 小修：tick 时从 status 同步 `currentRoot` / `selectedTurn` 并展开当前根，保证 F5/重连后界面与 live-agent 锚点一致；不改审批卡已有安全要求。
- 判据：单测/集成测断言动作集合、新 resume 合同、偏好 POST 单次与失败不改状态、Snapshot 的会话/消息/偏好/锚点随真实 fixture 变化；刷新后同锚点继续发消息的 `job_id` 等于选中 period。
- 测量：`live-agent`/`cli` 单测集成 + 真实 Chrome 探针捕获的 `/api/action` 请求与状态 DOM。

### P4 真实全栈 E2E + Chrome 交互验证
- 新增 ignored E2E：真实 `up`（`ANAPHASE_RUNTIME=foundation`）+ 真 Tuck/Tentacle/Anaphase/Cellrix/live-agent/serve + 本地假 FlowModus/Mind/LLM + 真 PTY operator + 真实 Chrome headless（Node CDP 探针，脚本放 `anaphase-helix/tools/up_approval_ui_probe.js`）。
- 流程：模型选择器确认默认 → 选择偏好保存（覆盖 default/auto/group/manual，最后保留一个 manual/group 用于下一 Turn 验证）→ 发普通消息（`7 + 7`）确认回复、会话归属、工具条/过程显示 → 发 `NOTE_TOKEN_ALPHA` 触发 428 → WebUI 待批卡展示、复制命令文本不触发请求 → 用真实 PTY 执行复制出的 operator 命令批准 → 显式点击“续接此工具” → 工具成功结果与“只完成这一条待批工具调用”边界 → 页面刷新后仍同 root/period 锚点 → 下一普通消息仍走同一会话且使用已选模型偏好（LLM 请求/报告 route 断言）。
- 审计：扫描 up 运行目录、events/journal、Tuck audit、探针输出无 `apv_` / `x-tentacle-approval-handle`；HTTP journal/结果无拒绝内部细节泄漏。
- 判据：E2E exit 0；Chrome 探针输出 `ok:true` 与关键 DOM/网络证据；无 handle needle。
- 停止线：真实组件间出现无法在本卡范围内解释的契约不一致时记录具名证据并停下，不绕过真实路径。

### P5 回归、边界与证据卡
- 回归命令：Anaphase `cargo test --lib`、相关集成（`up_fail_closed`、`foundation_main_path`、新增/既有 `up_tool_catalog_e2e`）；Cellrix `cargo test -p cellrix-protocol -p live-agent -p cellrix-ui -p cellrix-cli`；双方 `git diff --check`；默认 up 回归。
- 证据卡：`/Users/jason/Doubao/chats/2026-12-30/new-chat/REPORT-up-approval-ui-2026-12-31.md`，含真实命令/exit code/通过数、关键行号、Chrome 点击到 HTTP 证据、会话归属与偏好生效证据、无 handle 扫描、默认/opt-in 边界、git status。
- 停止线：任何测试假绿/跳过真实路径未说明、只读仓脏、或需要扩大写入仓库时停止并汇报。
