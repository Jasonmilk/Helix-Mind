# Cellrix 前端现状（2026-12-17 修正版）

> owner 问：“什么时候完善 Cellrix？我现在看不到类似 DSH / Claude Code / 元宝的前端。”
> **修正**：前一版只读了 `README.md` 与 11-05 的死亡证明，漏了 12-16 的
> `PLAN-interactive-surface.md` I.84 与当天的 `serve.rs` 实现。现状不是“只有 TUI”。
> 本页按最新证据改写；不改 Cellrix。

## 现在已有的原生 Web 前端

- `cellrix-cli serve --mode stdio --exec <agent> [--bind 127.0.0.1:50062]`
  提供**原生 Web 聊天前端**（不是把 TUI 字符帧塞进浏览器）。
- `docs/PLAN-interactive-surface.md` **I.84（2026-12-16）** owner 判词：
  WebUI 要的是 Web 原生的对话体验（时间轴 / 过程行挂消息 / 输入贴底 / 流式 / 可交互），
  **不是** `/frame` 的逐格网格；`/frame` 只留作“终端模式”，TUI 的岗位是
  特殊环境（无浏览器 / SSH）+ 给 Agent 看。
- 现有形状：
  - `GET /api/state`：结构化数据面（messages / process / status / actions 等），
    字段追溯到同源 `SemanticSnapshot`；
  - `POST /api/action`：通过**既有动作桥**（`ActionRequest{action_id, parameters,
    view_hash}`），只放 `CapabilityManifest.actions` 已声明的动作；未声明 403 具名；
  - 页面可编辑输入框、过程行可折叠、状态行读 `/api/state`；不是 TUI 的 `/frame`。
- 动作桥的来源：`cellrix-cli action` / `connect` + `send_action` / stdio 写 agent stdin
  都是既有桥；Web UI 是同一动作面的第二个前端，不是新权限面（I.86）。

## 碳硅同构 / 契约桥的准确含义

**是“同一份投影、不同视图”，不是“TUI 加一个薄 CSS 层就成 WebUI”。**

- TUI：字符网格，人与模型看同一格；用于 SSH / 无浏览器 / 给 Agent 读。
- WebUI：原生 Web 交互（时间轴 / 过程 / 输入），从同源投影取事实；不重算、不造第二真源。
- 所谓“薄层”：是 `serve` 这一层**薄服务面**（HTTP 数据面 + 既有动作桥转发），
  不是要复刻 TUI 的排版。
- “契约桥”：如果指 `SemanticSnapshot` / `CapabilityManifest` / `ActionRequest`
  与 anaphase 的 CI-144 / 事件流这条链——是，它负责双方说同一种事实；
  Web 端只消费投影并通过既有动作桥回传 `send_message`，不另造 API 或权限。

## 实现进度（代码读数，不等于全部验收）

- 2026-12-16 的里程碑：批 3 / M1 服务面、M2 只读侧体验、M3 动作面闭环已记 ✅；
  `serve_is_loopback_read_only` 12 passed（有两条变异验红）。
- 随后 **12-16/17 又落了 conversation 投影**（commit `6102d8b`、`e249b88`、
  `eb3a0b7`、`3920fae` 等）：`/api/state` 现在读 `snapshot.conversation`，
  页面时间轴能渲染带 `#seq`/role 的投影消息；不再必然是 `[chat:unprojected]`。
- 但旧的 Web 验收判据里仍有 `#[ignore]`（例如 `chat_reaches_the_browser_face`），
  文档最后的里程碑表还停在这轮代码之前。所以准确状态是：
  **原生 Web 前端已实现并有真实入口；全链验收仍在收尾，不能写成“全部完成”。**

## 回答“什么时候”

**已经不是“将来”；从 2026-12-16 起就是主线并已有可运行入口。**
但 “DSH 级完成”的完整验收没有可承诺的日期；下一步是把已接 conversation 的
Web 全链判据解 ignore、跑绿并补页面体验。想看当前形态可直接运行：

```bash
cellrix-cli serve --mode stdio --exec <agent> [--bind 127.0.0.1:50062]
# 浏览器打开 http://127.0.0.1:50062/
```

（`<agent>` 可以是 mock-agent 先看界面；真链需按 anaphase 的 transport 配置接上。）
前一版说的“只有 TUI / 没有已批 Web 线”**作废**：那是旧 README 与 11-05 死亡证明，
不包含 12-16 的 owner 改向与后续代码。

## 同构 ≠ 同形（回应 owner 2026-12-17 晚）

- **不是“TUI 和 WebUI 长得一样”。** 2026-12-16 的 owner 判词已经明确：
  `/frame`（浏览器里模拟 TUI）降级，WebUI 要原生 Web 对话体验。
  TUI = 字符网格（SSH / 给 Agent 看）；Web = 时间轴。外观不同是**设计结果**。
- **同构 = 同一份事实、同一组动作、两种视图。** 完成判据应是：
  1. 同一 `SemanticSnapshot` 下，两边展示的对话条目（seq / role / text）、
     过程、状态读数一致；
  2. 两边都不持有第二事实源（TUI 不能靠本地 chat 镜像，Web 不能前端自算）；
  3. 同一动作走同一 `ActionRequest` + `CapabilityManifest` 白名单；
  4. 对应判据必须去掉 `#[ignore]` 并实际跑绿；
  5. 呈现形态可以不同——不要求像素一致。
- **当前缺口**：`chat_reaches_the_browser_face`、`chat_geometry_agrees_in_the_fixture`
  仍是 `#[ignore]`；里程碑表未随 conversation 落地更新；`serve` 目前是
  `refresh_ms` 轮询、每请求重连取快照，不是原生流式推送 → 离 DSH 式体验还需薄层打磨。
- **可行顺序**：先做“同构判据”（验同一份事实/动作，非重画 UI）→ 再打磨原生 Web
  薄层（流式、过程折叠、输入/回执）→ 得到 DSH 类完整前端。
  不要倒过来用“看起来一样”作为同构，那会走回已降级的 `/frame`。

## 2026-12-17 晚：同构验收的一小步

- 已解 `chat_geometry_agrees_in_the_fixture` 的 `#[ignore]`：
  `mock-agent` 在 `MOCK_CONVERSATION=1` 时提供协议级 `conversation`（两条，含 400 字长消息）；
  该 App 级几何判据重新进 CI。
- 实跑：`cargo test --all-features --test chat_geometry_agrees_in_the_fixture`
  ⇒ **1 passed / 0 ignored**。
- Cellrix 提交 `bca3479` 已推送；CI 当前在跑，尚未读出结论。
- `chat_reaches_the_browser_face` 原是旧 S1 的 `/chat` 面判据（CLI 已无 `--serve-port`）；
  已按 `after-helixmind-lands.md` 2.2 改写（见下）。
- 本地 `cargo test --all-features`（600s 上限）跑到 `docs_vocab_gate` 时超时，
  未完成；不把它写成全量绿，等 CI/单靶重跑再判。
- 补：Cellrix CI **#567 success**（run 50074131974，commit `bca3479`）。

## 2026-12-17 晚：2.2 也已改写

- `chat_reaches_the_browser_face.rs` 不再是旧 S1 的 `/chat` 判据：
  现起 `cellrix-cli serve`（`GET /api/state`）和 `cellrix-cli run`（TUI），
  两者都用同一个 `mock-agent` + `MOCK_CONVERSATION=1` 的快照；
  断言两面都出现 `PROJECTION_ONE_OK` / `PROJECTION_TWO_OK` 两条投影消息；
  不比较像素/布局（同构 ≠ 同形）。
- 实跑：`cargo test --all-features --test chat_reaches_the_browser_face`
  ⇒ **1 passed / 0 ignored**；`chat_geometry_agrees_in_the_fixture` 同时仍 1 passed。
- 旧 `/chat` + `--serve-port` 测试文件没有删除历史；文件已改写，旧判据不再有效。
- 此时仍**未**完成：Web 的流式推送 / 页面交互体验、里程碑表最终状态更新；
  `cargo test --all-features` 全量由 CI 再确认。
- **CI 状态**：改写后首跑 #569 失败（旧的 `s1_is_labelled_a_temporary_bridge` 仍要求已不存在的临时桥标记）；按 `after-helixmind-lands` 3.4 删掉该旧判据，**#570 success（commit `ff5b30b`）**。改写后的 `chat_reaches...` 与 `chat_geometry...` 均在 CI 全量中通过。

## 2026-12-17 晚：2.5 已不是欠账
- `thinking_max_rows_is_a_widget_rule` 的注释与实现已是 App 级不可达后的部件级判据
  （2026-12-15 落地）：`max_rows=2` 只画 2 行且说出隐藏行数；`max_rows=6` 多画。
- 本轮实跑：该文件 1 passed；`expanded_thinking_is_capped` 1 passed；
  `think_summary_cap_comes_from_the_setting` 3 passed。
- `after-helixmind-lands` 的“2.5 待办”已更正；**目前清单只剩第 4 项**（同构棘轮基线）
  待做，不能先硬降：`unprojected_marks` 等仍需要本地镜像来区分“本地有、投影无”。

## 2026-12-17 夜：棘轮开始下降（chat_history 4→2）
- `ui/src/app.rs` 的滚动上限不再读本地 `state.chat_history()`，改为读
  `presentation::conversation_from_projection` 的条数；
- `view_identity` 现在也以投影 conversation 为输入（同源），不再把本地镜像混进身份；
- `APP_BASELINE` 的 `state.chat_history()` 4→2（只降不升），新增
  `projected_conversation_is_part_of_view_identity` 回归：
  `render_on_demand` 55 passed、isomorphism 4 passed；
- 剩余直读：`state.chat_history()` 2（其中 1 行是注释）用于 unprojected 检测；
  `last_response/prove_track/error/thinking_tail` 仍保留（unprojected 三态/状态栏）。
  **未做**：这些镜像的彻底移除，不硬降基线。
- **CI 573 success**（commit `c97dbbe`）确认以上改动通过全量；当前基线 `chat_history` 4→2。

## 2026-12-17 深夜：实际起 WebUI 看了一眼（mock 投影）

- 起 `cellrix-cli serve --mode stdio --exec target/debug/mock-agent --bind 127.0.0.1:50162`
  并带 `MOCK_CONVERSATION=1 MOCK_LONG=1`；用 headless Chrome（1440×900）实际打开并截图。
- 屏上可见：顶部状态（状态/节点/动作/用时/对话水位 #2）、两条投影消息
  （`#1 · driver`, `#2 · helix`）、可折叠的过程行（System State / Trajectory / 工具 / 对话）、
  贴底输入框与“发送”按钮。
- 这只证明**当前原生 Web 骨架真实可渲染、对话来自投影**；仍是半成品：
  没有侧栏会话列表，`serve` 每次请求重取快照（非流式），离 DSH 式完整体验还有薄层工作。
- 截图：`cellrix-web-ui-mock-2026-12-17.png`（同目录）。这不是人工验收；是自动化/助手看屏证据。
