# Cellrix TUI / WebUI 发送消息：根因与修复（2026-12-17 深夜）

> owner 报：“TUI 和 WebUI 均无法发送消息?!”。两条链不是同一个原因。

## Web：参数名写错

- `cli/src/serve.rs` 页面 JS 发 `POST /api/action` 时用的是 `parameters:{text}`；
- anaphase 的 `send_message` 契约是 `parameters:{message}`（`src/main.rs` 读取
  `req.parameters["message"]`；manifest 也声明 `{"message":{"type":"string"}}`）。
- ⇒ agent 收到的是空消息（动作可能「成功」，但内容丢了）。
- 修：页面发送 `parameters:{message:text}`；页面测试锁住字符串；
  `mock-agent` 现在把收到的 `message` 回显在成功回执里，测试断言 `message=hi`；
  原有 `{"text":"hi"}` 的测试 payload 同步改为 `{"message":"hi"}`。
- `serve_is_loopback_read_only`：12 passed。

## TUI：anaphase 的 active_focus 指向已删除节点

- anaphase `src/ci144/mod.rs` 的 `project_snapshot` 仍写
  `active_focus: Some("status-action")`，但 `status-action` 节点已于 2026-12-11 删除；
- Cellrix 首帧的 `pending_chat` 规则只在 **`snap.active_focus().is_none()`** 时
  才自动置 `input_action`；有 active_focus 时故意把 Enter 留给确认按钮。
  结果：TUI 打开后 focus 落在 Send 按钮，用户直接打字没有进入输入缓冲
  （不是 agent 拒收；是输入未激活）。
- 修：anaphase 改为 `active_focus: None`（没有推荐焦点时，让首帧自动打开 needs_input
  的聊天输入）；`tests/ci144_transport.rs` 改为验证**若 Some 必须是现有节点 id**，
  不再要求必须 Some。
- `ci144_transport`：6 passed；行预算 rc=0。
- 用 mock TUI 直接打字 + Enter 验证：动作回执出现（`[chat:reply] 65 字`）。
  注意：这是 mock；完整真实 anaphase 还由 CI/后续真链验收。

## 没改的

- `unprojected_marks`、`last_response` / `prove_track` / `error` / `thinking_tail`
  基线等均未动（和发送无关）。

- **CI**：修复提交后 #574 红在无关的 `transport::p3_real_tui`（20s 等 nano 超时），
  本地同测 1.04s 绿；文档重跑 **#575 success**（commit `d37a51d` 的前一提交 `d3a9bfa` 为代码修复）。
