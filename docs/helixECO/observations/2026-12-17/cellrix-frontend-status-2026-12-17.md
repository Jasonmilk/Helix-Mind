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
