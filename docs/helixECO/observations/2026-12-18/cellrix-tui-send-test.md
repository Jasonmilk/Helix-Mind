# Cellrix TUI 发送：真链路自测与复测方法（2026-12-18 00:0x CST）

> owner 报 TUI/Web 都发不出去，并要求先自己测 TUI。以下是实际测试和根因。

## 真链路实测（不是 mock TUI）

环境：真 Helix-Mind + Tentacle + `cellrix-cli run --mode stdio --exec <anaphase>`；
由 PTY 输入 `TUI_WIRE_OK` 并 Enter。由于外部 agnes 模型接口当时
`SSL_ERROR_SYSCALL` 不可达，推理上游用本地 OpenAI-compatible stub（8080）替代；
anaphase/TUI/Mind 的发送、会话、投影链全部为真。

结果：
- anaphase 事件：`user/message {"text":"TUI_WIRE_OK"}` → `turn/end done=true`
- TUI 屏幕：`#1 driver TUI_WIRE_OK`、`#2 helix ...`、`[chat:reply] 51 字`
- 发送后无 `data did not match any variant of untagged enum Incoming` 读循环错误

## 又查出并修好的两个问题

1. **action 路径没有写 conversation**。原有 `record_conversation_turn` 只在
   `/v1/chat` 用的 `run_cycle_continued` 末尾调用；TUI/Web 走的是 `send_message`
   action → `run_cycle_gated` 循环，所以事件有、投影永远没有 conversation（chat:unprojected）。
   已加 `AgentLoop::note_action_turn`，send action 完成后调用记录；`src/main.rs`
   同一行接入（保持行预算）。
2. **anaphase 的 MessagePack 用 array-form**（`rmp_serde::to_vec`），无 conversation 时背得动，
   加上 conversation 字段后 Cellrix 的 untagged `Incoming` 解码失败（实测
   `wrong msgpack marker FixArray(2)` → “data did not match…”）。改为
   `rmp_serde::to_vec_named`（map-form，与 mock-agent 的既有一致）。
   回归测试：`snapshot_with_conversation_survives_the_wire`；`ci144_transport` 7 passed。

## 如何自己测 TUI

1. 编译当前版本：
   ```bash
   cd /Users/jason/Developer/Jasonmilk/anaphase-helix && cargo build --bin anaphase
   cd ../Cellrix && cargo build -p cellrix-cli
   ```
2. 确认 Mind（50052，`helix-mind-cli -c <config> run`）、Tentacle（50051）和你的
   LLM 接口在运行。若用非默认配置：
   ```bash
   export ANAPHASE_CONFIG=/path/to/anaphase.toml
   export ANAPHASE_SESSION_EVENTS_PATH=/path/to/session_events
   export HELIX_CODEX=/path/to/knowledge_base/fixture-codex.json
   ```
3. 在 Cellrix 仓内启动 TUI（`--exec` 必须是可执行文件路径）：
   ```bash
   cd /Users/jason/Developer/Jasonmilk/Cellrix
   ./target/debug/cellrix-cli run --mode stdio --exec "$PWD/../anaphase-helix/target/debug/anaphase"
   ```
4. 等首帧后，**直接打字**（`TUI_SEND_OK`）按 Enter；应该看到：
   - 对话里出现你发的那条（`#seq` driver），
   - 随后 Helix 回复（`#seq` helix），
   - 底部出现 `[chat:reply]`；事件在 `<session_events>/*.events.jsonl` 的
     `user/message` / `turn/end`。

若外部模型不可达，仍应能在事件里看到 `user/message`；回复会显示模型错误，
那不是发送失败。我的真实 agnes 测试即遇到此情况；用本地 stub 后完整通过。

## 仍未完成（Web）
Web 的 `send_message` 参数已从 `text` 改成 manifest 的 `message`，消息也能到达 anaphase；
但 `serve` 每次 `/api/state` 都新起一个 anaphase 进程 → 新进程 `conversation=None`，
页面仍显示 `[chat:unprojected]`。这是下一项（持久 serve 连接或启动读取 conversation），
不能说 Web 已通过。
- 修正后 CI：Anaphase #177 **success**（`3b6931c`）。
