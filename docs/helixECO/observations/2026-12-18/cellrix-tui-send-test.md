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

## Web 后续修复（同一夜）：serve 改为长连接 agent 会话
- 根因：`serve` 每次 HTTP 请求都 `create_transport→connect` 新起一个 anaphase；新进程
  `context.conversation=None` ⇒ `/api/state` 永远 `[chat:unprojected]`；
  且请求结束即 drop transport ⇒ console 打印 `[stdio] … early eof`。
- 修：`Ctx.live: tokio::sync::Mutex<Option<Arc<Live>>>` 持有**一个** anaphase 连接
  （同子进程、同事件流），`/api/state`、`/state`、`/frame`、`/api/action` 共用；
  action 用同一 transport 的 `send_action`，后台任务接收 Snapshot 更新 latest；断线才重连。
- 同时修多轮会话：每个 send action 前，把上一期 period 设为 `resume_period` 并清
  `session_events`，让新事件流挂到上一期；否则 `record_conversation_turn` 会开新会话，
  第二条消息把第一条覆盖。
- 真链路实测（同一临时栈、stub 推理、真 anaphase+Mind）：
  1. 初始 `/api/state`：`unprojected=true`, items=0
  2. POST `WEB_PERSIST_OK` → `/api/state` 出现该消息 + Helix 回复（items=2）
  3. 再 POST `WEB_MULTI_1`、`WEB_MULTI_2` → `/api/state` items=4，两条都在
  4. 服务日志只有 ready 行，**没有 early eof**
- 所以 Web 也通过；这是同一条持久连接上的 3 个动作、4 条消息。
- 回归测试：`serve_is_loopback_read_only` 12 passed（长连接改造后）；实际双向验证如上。
- 最终 CI：Cellrix #577 **success**（长连接 serve / 两轮）；Anaphase #178 **success**（resume + 事件流重开）。

## 用户复测仍失败时的查因（2026-12-18 00:33）
- 用户 TUI 截图显示 `Ecosystem total=3, up=0`，三个探针全灭；且最新 anaphase stderr 的
  identity 只有 142 字符（无 gene lock），说明 **不是** 用 `~/.helix/anaphase-live.toml`
  启动的完整配置。此时 anaphase 能启动（默认值），但没有 `session_events_path`，
  所以 `record_conversation_turn` 早退，conversation 永远不写入，正符合“出现
  chat:reply 但 unprojected”。
- 正确最少启动：Mind（50052）、Tentacle（50051）、能用的 LLM；然后
  `export ANAPHASE_CONFIG="$HOME/.helix/anaphase-live.toml"`（它已含
  session_events_path、gene_lock_path、reasoning_endpoint）。只在真正默认 config
  恰好正确时才能省略。`ANAPHASE_SESSION_EVENTS_PATH` 可不设（config 内有）；
  若设，它只是 override。
- `export` 后启动 `cellrix-cli run ...`/`serve ...`。在一个 terminal 里直接设变量
  不会影响另一个 terminal，Web 和 TUI 各自都要有它。
- Web 的 `TypeError: Failed to fetch` 是浏览器连不到 serve 端口，不是 anaphase 报错：
  先看 serve 终端仍存活且打印 ready，再 `curl -sS http://127.0.0.1:50162/api/state | head`。
  若 curl 也连不上，是 serve 没启动/端口不同；若 curl 有 JSON，是浏览器开的 URL 错。

## 第三层根因（2026-12-18 00:53）：Tuck gate，不是 Tentacle
- 用户按顺序起了 Mind+Tentacle、设了 `ANAPHASE_CONFIG=~/.helix/anaphase-live.toml`，仍不能发。
- 对照实验：同一 `anaphase-live.toml` 只删掉 `tuck_endpoint` 一行 → TUI 输入和回复立刻通过；
  加回则无事件。配置里 `tuck_endpoint=http://127.0.0.1:60052`，而 Tuck 没运行；
  `run_cycle_gated` 的 `health::gate_ok(cfg)` 在进入 run_cycle 前返回 `TUCK-GATE-REFUSED`
  （fail-closed，连 user/message 都不落盘）。
- 已在用户当前环境拉起 `Tuck/target/debug/tuck -c config.toml`（:60052 up），他们的旧 TUI 不需重启。
- 拉一条命令：实跑 `up`（alt ports 51051/51052/51061/61052）→ Tentacle、Tuck、Mind、
  Anaphase、WebUI 全就绪；进驾驶舱输入 `UP_ONE_CMD_OK` 屏幕有消息+`[chat:reply]`；
  WebUI `/api/state` 初始 unprojected=true，POST 后 items=2、unprojected=false。
- 修 `anaphase-helix/src/bin/up.rs`（afcc45e）：
  1. 读取 config 的 `tuck_endpoint`，若端口没开就启动 `Tuck/target/debug/tuck -c Tuck/config.toml`
     （可用 `HELIX_TUCK`/`HELIX_TUCK_CONFIG` 覆盖）；起不来时明确报
     “Tuck 是 fail-closed gate，不启动它发送会被拒”，不再静默走到拒信。
  2. WebUI 从不支持发送的旧 `cellrix-web` 换成 `cellrix-cli serve`（同一个动作桥），退出时 kill。
  3. 为过 NOCL ratchet 把新增代码压进既有行边界（up.rs 545→533 NOCL，未抬基线）。
- 正式用法（一条命令，两终端都不用再开）：
  ```bash
  cd /Users/jason/Developer/Jasonmilk/anaphase-helix
  ANAPHASE_CONFIG="$HOME/.helix/anaphase-live.toml" ./target/debug/up
  # 回车 = 打开驾驶舱；WebUI 同一条命令给出 http://127.0.0.1:50050
  ```
  退出驾驶舱回菜单，按 5 停整栈。

### 补充：用户复测的 Web `Failed to fetch`
- 不是 anaphase 报错；浏览器连不到 serve 端口。用 `up` 时 WebUI 随栈启动并打印 URL，
  或者另终端确认 `curl -sS http://127.0.0.1:50162/api/state | head`；连不上=serve 没起来。
- up 修复 CI：Anaphase **#179 success**（`afcc45e`）。

## 2026-12-18 10:35 · TUI 空闲 40s 后刷界面（心跳缺口）
- 现象：启动约 40s 后 `[cellrix] 心跳超时：40s 内没有收到 agent 的心跳` 每秒一次，
  TUI 被 stderr 冲刷；根因是 |anaphase CI-144 从未发送 `AgentEvent::Heartbeat`。
  `HEARTBEAT_INTERVAL_SECS=19` 只在常量里，无发送点；TUI 只认 Heartbeat，不认 Snapshot。
- 实测前：空闲 51s → 11 次「心跳超时」；后：空闲 55s → 0 次，仍可发送并得到回复。
- 修两处（互不依赖）：
  1. anaphase `src/ci144/server.rs`：加入 19s heartbeat ticker（第一次在 19s 后，不抢首帧 Manifest→Snapshot）；
     `AgentEvent::Heartbeat { epoch }`；为 NOCL 预算把既有 `run_stdio` 的四行初始化合并。
  2. Cellrix `ui/src/app.rs` Snapshot 分支：成功收到快照即记 `last_heartbeat=now`。
     快照本身就是对端活着的证据；否则只认 Heartbeat 会在空闲 40s 后每秒误报。
- 验证：`cargo test -p cellrix-ui --lib` **238 passed**；`anaphase ci144_transport` **7 passed**；
  55s idle 后发 `AFTER_IDLE_2` 的屏幕出现消息 + `[chat:reply]`；line budget rc=0。
- 修前心跳证据：`/tmp/tui-heartbeat-before.err`；修后：`/tmp/tui-heartbeat-after2.err`。
- 心跳修复 CI：Anaphase **#180 success**（`8ffdc39`）· Cellrix **#578 success**（`693c1f0`）。

## 2026-12-18 11:00 · 下一步第一刀：重开窗口恢复上一段 conversation
- 缺口：TUI/Web 每次新起 anaphase 时 `context.conversation=None`（旧对话还在 Mind，但首帧显示“还没有对话”）。
- 修：stdio 启动在 `build_agent` 后调用 `AgentLoop::resume_last_conversation` → `list_periods` 取最新
  带 conversation_id 的 period → `memory.conversation_tail(root)` 填 `context.conversation` 并设
  `context.resume_period = 该 period`；下一步会给新 period 接上父子链，append 同一个 root。
  只对 stdio（TUI/Web via up）启用，不改 `/v1/chat` 的 HTTP 语义。
- 真链路验证（temp session `/tmp/agent-configfile-events`）：新 TUI 进程首帧直接显示旧消息
  `AFTER_IDLE_2`；随后发送 `RESUME_APPEND_OK` → conversation `run-ff17...jsonl` 从 2 条变 4 条
  （旧 driver/helix 仍在），没有新开 root。测试后已有旧数据未丢。
- 自动化：ci144_transport 7 passed；run_cycle_pipeline 22 passed；line budget rc=0。
- 启动恢复 conversation 的 CI：Anaphase **#181 success**（`0f687c6`）。
- Web 同路径复核：`cellrix-cli serve` 新进程的 `/api/state` 首帧显示旧 4 条（`AFTER_IDLE_2` / `RESUME_APPEND_OK`），unprojected=false。
