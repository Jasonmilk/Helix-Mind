# Progress sense · 第一片（2026-12-19）

## 根因（先没造 UI）
- CUI（Cellrix）: `run_loop` 在 Enter 分支里 await `handle_key` → `send_action_request` → `transport.send_action`；
  等响应时事件循环停；已入队 snapshot 无法被读/画。
- Anaphase CI-144: `run_loop` 读到 action 后在同一个 `select!` 分支 await `handle_action`；
  期间 ticker/heartbeat 不跑。且 action 持有 agent mutex，snapshot 闭包 `try_lock` 失败 ⇒ offline。

## 这一片（已做）
- `anaphase-helix` rs@2d034e2：action in-flight 期间仍按原 push_interval 发 Snapshot
  （把 action future 放进内层 select 与 ticker 并存；仍一次只处理一个 action，不改响应语义）。
- 新增回归 `tests/ci144_transport.rs::snapshots_keep_ticking_while_a_slow_action_is_in_flight`：
  240ms slow action + 20ms push → 响应前至少 2 个 Snapshot；8 tests passed。
  `ci/check_line_budget.py` rc=0（保持原 fix allowance，未加 waiver）。
- 既有 `read_response` 适配：action 期间 snapshot 会穿插在 response 前。

## 还未做（下一步）
- Cellrix TUI 事件循环：await action response 时不能消费 event_rx / 画帧；
  需把等待 response 与事件处理解耦，否则快照到了也看不到。
- Snapshot 的 activity 投影（目前 try_lock 失败仍是 offline snapshot，未带阶段）；
  需从 shared EventRing/agent 读 phase+elapsed 并画在 Status 区域。
- 验收：慢 response 期间屏上 must show working/tool; 真实模型 etc.

以上是「先放事实出去」的一半；不是已交付进度感。

## 第二片：TUI 现在能看见「还在等」＋真实秒数（2026-12-19 14:00）

- `Cellrix rs@4c2e741`：`run_loop` 在 await key-triggered action 时用
  `await_with_busy_screen(terminal, handle_key_future)`；future 仍被并发轮询，
  timer 250ms 触发（首次立即）→ 全屏 busy：`Helix 工作中 · 已等待 {n}s`。
  响应回来即退出 busy，原路径的 `reliability_dirty` 全屏重绘恢复。
- pty 实测（慢 stub，6s 延迟）：
  - 发送后 1.2s 屏上：`Helix 工作中 · 已等待 1s`
  - 2.8s：`Helix 工作中 · 已等待 2s`
  - 最终回复 `PROGRESS_E2E_OK` 出现，busy 消失
  - 路径经过真实 Tuck→Tentacle→MCP filesystem；服务在测试后全停。
- `cargo test -p cellrix-ui --lib`：238 passed。
- 还没有：当前只有 elapsed/working，没有 phase/tool 名称；要读 snapshot/event ring
  的 activity 投影仍在后面。服务端现在的快照在等 action 时会排队（TUI 暂时不消费），
  不丢但可能会消耗内存。

⇒ 进度感现在已不再是空白：用户能在最终回复前看到「Helix 在工作 + 实际经过秒数」。
离「思考 / 调 Tuck / 调哪个工具」的阶段线还有一段。

## 第三片：WebUI 首次能看到运行中的 activity（2026-12-19 15:47）

- 之前只是 TUI 本地 busy，**没有进共享投影**。本轮改了 Web 的 SSE 通道：
  - `anaphase-helix` rs@1c1f207：`events::activity_text(EventRing)` 从最近一条
    StageEvent 读当前 phase；`/v1/chat` SSE 在 done 前发 `{"activity":"Reasoning"}` /
    `{"activity":"Reflection"}`；activity 每 200ms 检查，值变才发。
  - `helix-window/server.js`（非 git 目录）收到 activity 后把状态行改为
    `工作中 · Reasoning`。没有改 Web 的请求/响应协议。
- 真 HTTP 实测（临时 config + 慢 stub）：
  `curl -N ... /v1/chat` 输出顺序含 `activity: Reasoning` → `delta` → `activity: Reflection`
  → `done`；done 前至少有 activity 帧。临时 50061/50055/60052/8089 均已停。
- 仍未做/仍是短版：
  - 这是 Web live 的通路；`SemanticSnapshot` 里还没有 activity，TUI 仍只有本地 elapsed
    busy，两个前端尚未同源同内容。
  - activity 来自 EventRing 最近一条 StageEvent；不包含 tool 名（在 state=Execution 时只是
    Execution），也未写进 session_events 的「经历」回放。
  - 时长大致是 stage 粒度，不是 DSH 级别的完整过程记录。

## 第四片：TUI 与 Web 的 activity 来自同一 EventRing（2026-12-19 15:56）

- `anaphase acfd8df`：CI-144 stdio 的 snapshot closure 在 agent 忙（try_lock 失败）时，
  把 `events::activity_text(ring)` 写进 `SemanticSnapshot.metrics["activity"]`。
  不新增字段/协议；用上一片同一个 helper，Web SSE 与 snapshot 得同一字符串。
- `Cellrix b9ec553`：App 新增 activity watch；dispatcher 收到 Snapshot 时发 activity，
  若 event 队列满就 try_send 丢过时快照（watch 仍更新）。TUI busy 画面现在显示
  `Helix 工作中 · Reasoning · 已等待 1s`（之前只有 elapsed）。测试 fixture 加字段，238 UI tests pass。
- 慢 stub pty 实测：1.2s 与 2.8s 都显示 `Reasoning` + elapsed；最终 reply 出现后 busy 消失。
- 成功路径与 `acfd8df` 的 anaphase build 均通过；line budget rc0。
- 仍缺：activity 没写 session_events（经历回放不含）；没有工具名（state=Execution 只是“执行”）；
  阶段只有最近 StageEvent 的单行；没有「等待 Tuck」。这不是 DSH 完整折线。

## 事故复盘：工具有被 gate=none 拦住（2026-12-19 16:00）

- 用户现象：Helix 回复「这轮我只发出了工具请求，没有实际执行」。
- 读取 `~/.helix/anaphase-sessions/run-3f937cf1...events.jsonl`：
  assistant/attempt=tool web_search → tool/result ok=false, `blocked by security gate: gate=none — 未装配任何准入表`
- 实况：`up` 的 Tuck 是 `tuck -c .../Tuck/config.toml`（PID 4357），不是
  `~/.helix/tuck/config.toml`。我 02:18 只改了后者，实际启动路径没有 access_rules_path ⇒
  08-12-19 上午起所有未获 gate 的调用都被 fail-closed 拒绝。**是我改错配置路径，不是 progress 代码。**
- 已修：备份 `/tmp/Tuck-config-before-access-rules-20261219.toml`；给实际 `Tuck/config.toml` 增加
  `access_rules_path=~/.helix/tuck/access_rules.json`、`access_observe_only=false`；只重启 Tuck
  （PID 4844, 60052），未动 Anaphase/Cellrix。
- 修后实测：POST gate `scope=anaphase, tool=calc` →
  `decision=pass, effect=Allow, observe_only=false, rule=allow-anaphase-calc, audit=seq55`。
- 预防：以 `up.rs` 的 `HELIX_TUCK_CONFIG`/默认 `Tuck/config.toml` 为唯一实际入口；以后验证
  gate 必须打印进程命令行 + config 路径 + 实际响应，不用临时配置当部署证据。

### 修后真实请求复核（16:02）

实际 `POST 127.0.0.1:50061/v1/chat`（真实 agnes-2.5-flash）问「用 calc 算 2 的 10 次方」→
`tool/result ok:true result:"1024"`，`verdict/status Met`，回复 `2 的 10 次方等于 1024`。
→ 证明实际 launcher Tuck 已加载 access table，工具重新可执行；不是只 curl gate 通过。

## P0：finalize 丢上下文（2026-12-19 16:15）— 局部修复 + 回归

- 根因证据：`reflection.rs` 的 finalize prompt 之前只有 `Original question:<当前 user_input>` + `Tool results:`；
  没有 Reasoning 所用的 conversation skeleton / resume 摘要。故工具之后 #12/#14 说“没有上一轮上下文”，
  而 #10 工具之前能列出前文。（非模型突然失忆。）
- 修复 `anaphase rs@3edff8f`：finalize 两个分支都注入与 Reasoning 同源的
  `skeleton_for_prompt(session_events_dir, resume_period, ...)`；无 skeleton 时用 `context.resume`。
  新增回归：`run_cycle_pipeline::continued_loop_feeds_tool_results...` 要求 finalize prompt 含 prior context。
- 仍留的降级：finalize 仍失败时，原始工具回执还会返回，但在前面加了
  「工具已执行，但本轮未能生成可用的自然语言答复；以下是原始工具回执，仅供核对」。
  **verdict/success 仍是 Met**（因 `last_verdict` 来自工具 checks）；这一条未改革，不能算 P0 完成。
- 验证：`cargo test --test run_cycle_pipeline` 22 passed；line budget rc0；
  `cargo build --bin anaphase` ok。**没有重启用户正在跑的 Anaphase/TUI 会话**，新二进制下次 up 生效。

## P0 续：finalize 降级不再算 Met（2026-12-19 16:22）

- `anaphase b5eedd5`：Reflection 的 finalize 最终仍 None 时：
  - `last_verdict = "Unmet"` ⇒ `CycleOutcome.success=false`（`run_cycle` 的本轮结论不再说成功）；
  - 追加 session events：`check/status`（check=`answer.final`, passed=false, reason=`finalize failed: no natural-language answer`）
    和 `verdict/status`（status=Unmet, reason 同）。后写者覆盖读方的“最新 verdict”。
  - 原文回显仍带“未生成可用的自然语言答复”的说明。
- 回归：`finalize_never_leaks_a_tool_plan_as_the_reply` 断言 outcome.success=false；22 tests passed；line budget rc0；
  `cargo build --bin anaphase` ok。
- **未清**：早先写入的 `pipeline.ledger` 里的 Verdict 记录仍是 `Met`（现在的 Unmet 是 context/session 层追加），
  `outcome.ledger` 仍含旧记录；必须再统一（别把“success=false”当全部收口）。
- 用户正在跑的 Anaphase/TUI 仍是旧二进制，尚未重启；新 up 后生效。

## P0 收口：finalize 失败也修正 ledger（2026-12-19 16:26）

- `anaphase ac9e708`：finalize fallback 除 `last_verdict=Unmet` + session Check/Verdict 外，还
  append 第二条 LedgerRecord::Verdict（status=Unmet，check_reports 含 answer.final=false）到
  `pipeline.ledger`。append-only 所以原先那条 Met 行仍在，但 **最后一条 verdict 是 Unmet，
  `outcome.success=false`**；测试断言 `out.ledger.last()` 为 Unmet。
- 旧 `full_chain_met/unmet` 测试改用 finalize-aware stub（计划+自然语言），不再依赖旧的 raw fallback。
- `cargo test --test run_cycle_pipeline`: 22 passed; line budget 0; `cargo build --bin anaphase` ok。
- 仍在：已运行进程没重启，新二进制未生效；原始 Met 行作为历史保留（append-only），读取方必须看 last；
  两步内的 `pipeline` 事件没有追加第二次 stage6 事件；这些明示未清。

## 真实两轮续接测试（2026-12-19 16:35）— 发现新的残留

- 隔离栈新 Anaphase（/tmp/finalize-context.toml, port 50063），真实模型：
  t1「请记住…最喜欢的数字是 77，只回复：记住了」→ reply 记住了；
  t2 带 job_id 再问「刚才我最喜欢的数字是多少？用 calc 算它加 1…」。
- 结果：模型初次 Reasoning 却说「根据记忆…911」并调用 calc(911+1)→912；finalize 回复知道 77/78，
  指出 calc 结果 912 不对（说明 finalize 上下文修复起作用），但最终 `verdict/status Met, success true`。
  还出现额外的「继续上一目标」period（run-177…）——`run_cycle_continued` 工具后又开了一段。
- 结论：finalize 上下文修复可见；但模型在初次 Reasoning 的 77→911 错误、答案与证据矛盾未被 check 拦住，
  及 continued 多开一段，仍是真实缺陷。不能宣称 P0 全绿。
- 测试栈 50055/50063 已停；Tuck 60052 保留（此前修复的）。

## P0 续 · short numeric evidence contradiction（2026-12-19 16:40）

- 定位：`contract::contradicts_evidence` 以 `digits_only(...).len() < 4` 为门槛，所以
  `calc` 912 vs 回复 78 完全没检查。`anaphase e340de9` 把门槛改为 `want.is_empty()`（只空才跳过），
  并加回归：912/78 → Some；12/"twelve" → Some。
- 只能抓「最终答复没有携带该标量」。实测另一形态：「答案说 calc 返回 912 是错的，正确是 78」
  因为文本含 912，仍会通过 check — 这个语义矛盾还没解，不冒充已解决。
- `cargo test --lib contract`：31 passed；line budget rc0；build 沿用（仅测试行和条件改动）。

## 清理测试污染（2026-12-19 16:42）

- 对我在 16:01 修后验证写入真实会话的两条 period 做 tombstone（append-only，不删文件）：
  `run-ff41d65dca431d3d-p006b2639dd000001`、`run-ecf22f1d4da2a917-p006b2639e1000002`；
  reason 标注「测试污染：2026-12-19 16:01 修后验证的 calc 请求，非用户对话」。
- 使用 `anaphase::session_events::tombstone_period`，只对这两条 id；其他历史未动。
- 另：截图里重复的「继续上一目标…」条目来自 `run_cycle_continued` 在工具后仍再开一个 period；
  这是行为待修，不是同一桩测试污染。

## 更正：auto-continuation 不是 bug（2026-12-19 16:44）

我上一段把截图里多出的「继续上一目标…」period 当成 bug 准备关掉；读了
`observations/2026-12-17/lodestone-auto-continuation.md` 后更正：**run_cycle_continued 是
2026-12-17 有意落地的 ReAct caller loop**，每轮工具后自动再开一个 period，直到无工具调用。
这本身不该被“修掉”。问题在展示：`experience_rows` 应经 group_into_conversations 归到 root，
但截图里的续接轮次仍像独立「经历」；需复查 lineage/分组的实际读数，不能改 loop。
另一个真问题是续接时 context/日期等 label 复制；待查。

## 「经历」分组实测（2026-12-19 16:46）

- 读全部 session events 的 `context/inject.resume_from` 建父链（按 root 分组），
  并排除 tombstoned：
  - 主对话：root `run-ee296ad9...`（「我是Jason…」）下 8 个 period，包括
    `49ad79…→3f937c…→02b5cb…→3ece6c…→cbd5f8…→72afb2…→77fd3d…`；
    它们是一条链，不是 7 条根。
  - 我的两条 calc 测试是独立 root（resume_from=null），已 tombstone；侧栏不再出现。
  - 其他单条 `Calculate 2 to the power of 10` 根是更早的旧测试历史（未动）。
- `experience_rows` 标签取 group 最后一个 period 的 name/preview；所以根行会显示
  「你不是可以用mcp吗?mcp有!」——这是**最新句作标题**，不等于把同链的每个 period 都当独立经历。
- ⇒ 「auto-continuation 多开 经历」证伪；分组数据正确。loop 不改。
- 仍存：同一组里现在的可见链只有 root 行 + 展开后的历史（UI 是否折叠），但数据分组通过。

## 「经历」垃圾根的真实来源：启动 smoke 写进了真实历史（2026-12-19 16:49）

- 数据：`anaphase-sessions` 有 231 groups / 311 periods；大量单根都是输入
  「Calculate 2 to the power of 10」——恰是 `src/main.rs` 的非 stdio 启动 smoke 默认输入
  （`DEFAULT_SMOKE_INPUT`）。每次 daemon 启动都跑一轮 smoke，`session_events_dir` 指向真实目录，
  于是每个 boot 都新增一条「经历」根（跨 12-09..12-19）。
- 修 `anaphase d3cbba5`：非 stdio 模式下，未显式传 `--input` 的启动 smoke 设置
  `agent.session_events_dir = None`，不再把 smoke 写进用户经历；显式 --input / stdio / 真正的
  /v1/chat 不受影响。
- 旧 smoke 根未批量 delete；是否清理要按名字「Calculate...」逐条表决（避免误删人真的问过）。
- 同一数据还证实：主对话 8 periods 一条链，grouping 不是 bug；乱象来自这些 smoke 根。

## 等待界面改为不擦对话（2026-12-19 16:54）

- 依 DSH 的「durable event + transient live」原则：等待中不能把已显示的对话清掉。
- `Cellrix e32c03c`：主循环保存上一帧 `CompletedFrame.buffer`；等待 helper 每 250ms
  重画「上一帧 + 底部状态行」，不再 `Clear` 全屏。耗时行沿用 shared activity。
- pty 实测（慢 stub）：
  - 第一轮回复 `FIRST_OK`；发送第二轮进入等待后 1.2s：
    屏上 `Helix 工作中 · Reasoning · 已等待 1s`，**同时 FIRST_OK 仍可见**；
  - 第二轮 `SECOND_OK` 回来，status 消失；`cargo test -p cellrix-ui --lib` 238 passed。
- 仍非 DSH 完整：没有 tool by tool 时间线/可点折叠，只是不再遮对话的底部状态行；
  等 next 做。

（注：此前的等待实现是全屏 Clear —— 不是 DSH 做法，已被本提交替换。）

## 更正「全屏重绘」措辞 + 按需等待刷新（2026-12-19 16:58）

- 上一条写「全屏重绘」不准确：TUI 的 `terminal.draw` 提供完整逻辑帧给 ratatui，
  ratatui 用 double-buffer diff 只把 changed cells 发到终端；不是擦屏重画。
  但等待 helper 每 250ms 都调用 draw、即使显示串没变，确实不按需。
- `Cellrix 2031c81`：新增 `shown: Option<String>`；只有状态文本（activity 或 elapsed 秒）变化才 draw，
  250ms tick 只是检查；相同秒内的 4 次 tick 不再 clone/draw。
  238 UI tests pass；build ok。
- 未验证 DSH / Claude Code 终端渲染实现细节；不再声称「一样」。DSH docs only confirms
  conversation incremental model, not terminal repaint strategy.
- 仍然是用 `last_screen` 整帧副本重建（为了 ratatui buffer 一致性），非真正的单行 cell patch；
  「按需」只指没变化不 draw。若需真 cell patch，需改渲染架构，不能假称已做。

## 渲染架构改造：UI 循环不再 await 业务响应（2026-12-19 17:13）

- 旧：`handle_key → send_action → await response`，循环冻结 ⇒ last_screen 整帧副本的权宜补丁。
- `Cellrix 2e7890d`：`CapTransport` 增 `start_action` / `try_take_action_response` /
  `supports_pending_action`；StdioTransport 实现（send_action 仍兼容）。`InputHandler`
  拆 `begin_input_send` + `complete_send_response`（旧阻塞路径共用同一完成函数）。
- run_loop：Enter 时 `begin_input_send`→ pending_action；50ms guardian 轮询 response；
  等待期间继续选 event_rx（Snapshot/Heartbeat）；`request_in_flight` 只作状态/心跳；
  删除 `await_with_busy_screen` 与 `last_screen` 复制；状态条 `[working Ns · activity]`
  从 activity watch + 本地 started_at 读取，由状态哈希/强制 dirty 触发正常按需重绘。
- `anaphase d954bbc`：busy 时 snapshot 改用最近一次成功 `SemanticSnapshot` 的 clone
  （保留 conversation），再加 activity（否则 UI 在等待中处理 snapshot 会把对话清空→chats:unprojected）。
- 实测慢 stub（TUI）：等待 1.2s 状态条 `[working 1s · Reasoning]`，**FIRST_OK 仍在**；
  第二回复出现后 working 消失。238 UI tests pass。
- 仍欠：pending 路径没有等价 action_timeout 计时（原来 stdio send_action 有 15s timeout）；
  轮询粒度 50ms；activity 仍只是当前 StageEvent；非 stdio transports 仍走旧阻塞路径。

## 非阻塞等待补 timeout（2026-12-19 17:17）

- `Cellrix` 新增：pending_action 超过 `cellrix_transport::protocol::action_timeout_ms()`
  则清 pending、request_in_flight=false、写 `UiError::RequestTimeout`；
  同一 deadline 语义与旧 blocking send_action 一致；lifecycles.close_all。
- `cargo test -p cellrix-ui --lib` 238 passed; build ok。
- 没对 timeout 做 pty 实测（本轮只 build/unit）；遗留：50ms 轮询粒度。

## 超时后的两种坑（2026-12-19 17:20）

- `Cellrix 0cdfc71`：
  - `UiError::RequestTimeout` 现在单独说「等待 agent 响应超时」，不再笼统说“无法连接 agent”
    （两种不同事实不能同一句话）。
  - 重开新 action 前先 drain `try_take_action_response()` 的过时响应（否则超时后迟到的
    旧回复会被当成新请求的恢复）。
- `cargo test -p cellrix-ui --lib` 238 passed；build ok。
- 超时 pty 实测未完成：两次把 CELLRIX_ACTION_TIMEOUT_MS 调到 500/3000，第一轮都来不及完成
  （说明第一轮真实耗时 >3s），所以不说“已验证 UI 超时提示”；仍待用足够大的阈值做。
- 共享 activity / snapshot / 非阻塞 loop 的架构改动仍有效。

## 超时 pty 观测（2026-12-19 17:26）

- 用 7s timeout、10s 慢响应 stub 的隔离 TUI：
  - 第一轮在 0.5s 内出现 `[chat:reply]` 状态行（响应被非阻塞路径正确消费）；
  - 第二轮等待 7.6s 后 `working` 状态消失（timeout 分支被执行）；
  - 但本次屏幕行扫描**没有找到**「等待 agent 响应超时」文本；因此不能宣称超时提示已可见验证。
- 原因是临时 config 的 Mind 不可用 ⇒ conversation 投影为空（`chat:unprojected`），状态扫描可能找不到；
  且 timeout 后是在 top-of-loop 设置 reliability_dirty 但随后立即进 select，若后续没有事件，画面不刷新。
  这是下一步要修的（timeout branch 应 continue/直接进入绘制）——
  **发现一个真实刷新缺口，不是硬说已好**。

## 17:37 timeout 后立刻画（仍没看到提示）

- `Cellrix dd3172f`：run_loop 顶部处理 response/timeout 后设 `just_finished`；
  select 增加 `std::future::ready(())` 分支，避免设置 dirty 后立即卡在 select 等下一个事件。
- 238 UI tests pass; build ok。
- 再跑 7s timeout / 10s stub pty：第一轮 `[chat:reply]` 正常；7.6s 时 working 消失，
  但屏幕 `超时` 文本仍未出现，状态栏也没有 `[chat:reply]` —— 可能被状态栏打包丢/被后续快照覆盖，
  没定位到。只确认 working 清掉；不宣称超时提示 UI 已修好。

## 17:40 timeout 仍然不可见（不假称已解）

- 发现此前 `record_failure(..., recoverable=true)` 在“上一轮有答案文本”时会把这次超时改写成
  `[chat:stream] 答案由事件流提供`；`Cellrix 3d45ec1` 已把 RequestTimeout 改为 `recoverable=false`。
- 重跑 7s timeout / 10s stub：working 消失但仍未在 140 列屏里找到「等待 agent 响应超时」，
  底部也没有 chat:reply 状态。仍未定位（可能是状态栏 pack/drop 或后续 snapshot）。build ok；238 UI tests 上一轮通过，本轮只 build。
- 不能再声称 timeout UI 已验。下一步该直接读 `state.last_response()` 的运行时值，而非猜屏面。

## timeout 不可见的真因：状态栏只画 `[` 开头的 last_response（2026-12-19 18:23）

- 代码：status bar 的 last_response 条件只看 `starts_with('[')`；`record_failure` 产生的是
  `✗ 发送失败: 等待 agent 响应超时`，因此从未被绘制。不是 timeout 分支没跑。
- `Cellrix 6e28bee`（接 3d45ec1）把 `✗` failure line 也允许进入状态栏。
- pty（7s timeout / 10s stub）终于看见：
  `SENSORS: [anaphase-helix] ✗ 发送失败: 等待 agent 响应超时`
  working 消失，第一轮 `[chat:reply]` 仍出现过。
- 全量 `cargo test -p cellrix-ui --lib`: 238 passed (16.94s)。之前一次 600s 超时是机器上
  其他等待/测试时序；单测单跑也用 16s（测试包含计时等待），非代码死锁。
- 这是继 DSH 研究后的非阻塞架构闭环之一：超时事实现在可见。

## 测试边界（2026-12-19 19:35）

- `cargo test -p cellrix-transport --all-features`: 103 passed / 1 ignored，多处集成测试 pass。
- 但 `--test anaphase_live` 单独运行时只打印 `running 1 test` 后挂住，连测试名行都不出；
  chain.json 的 anaphase 端口 50061 是 down，按理应 NEEDS-INPUT pass。当前是测试 harness/环境挂起，
  未找到原因，不算 case 失败也不能算通过。
- `cargo test --workspace --all-features` 同样未在 300s 内完；编译完后第一段 CLI 6 tests pass。
  不再拿这个当作全绿证据。

## 更正：anaphase_live 不是挂起，是慢（2026-12-19 19:45）

- 单独运行 `cargo test -p cellrix-transport --all-features --test anaphase_live -- --nocapture`
  最终打印 `NEEDS-INPUT: Anaphase unreachable at http://127.0.0.1:50061`，
  `live_snapshot_roundtrip ... ok`，result: 1 passed，耗时 18.89s。
  上一轮 30s timeout 内没出结果 / 300s 整套未结束，是这套 PTY/真实等待测试本身很慢，不是 harness 死锁。
- 全套 transport 再跑（300s）在 p3_pty_contracts 之前所有 suite 都 ok：103 passed/1 ignored 等，
  无失败断言；整体仍未跑完，所以只是“无已知红”，不是全绿。
- 不修正代码。不把 timeout 当失败。

## 18.9s 根因找到：reqwest 建 client 时查系统代理（2026-12-19 19:58）

- 计时 probe：`HttpAnaphaseClient::new()` 单次耗了 ~19s（有一次 >60s），health_check 之后 0ms；
  即 `tokio::time::timeout(4s)` 包不住同步的 `reqwest::Client::new()`（系统代理查找）。
- `Cellrix` 修复：本地 Anaphase HTTP client 用 `reqwest::Client::builder().no_proxy().build()`；
  计时变为 client_new_ms=0 / health_done_ms=0。`cargo test -p cellrix-transport --all-features
  --test anaphase_live` 现在 0.00s、打印 NEEDS-INPUT、1 passed（之前 18.9s）。
- 更正上一段：不是 harness 挂死/慢，是 sync 构造器在 timeout 外。transport 全套仍未在 300s 完
  （之后还有若干慢套件），但至少不再虚耗在 client_new。

## proxy-block 同类点清理（2026-12-19 20:14）

- Cellrix `2ad5167`: `TuckAuditClient::new` 和 live-agent 的 local snapshot/chat `reqwest::Client::new()`
  改为 `Client::builder().no_proxy().build()`；
- Anaphase `9975aa3`: `HttpSecurityGate`（本地 Tuck）builder 加 `.no_proxy()`，timeout 原样保留。
- 没有改外部 LLM clients（http_reasoning / judge）：它们可能确实需代理。
- build ok；line budget 0；`anaphase_live` 复测 1 passed 0.00s（初始 compile 19s 后）。

## 20:35 验证：transport 所有 suite 实际已过（总墙钟仍 >600s）

- `cargo test -p cellrix-transport --all-features` 到 600s 时已经跑完所有 unit/integration suite、
  进入 doc-tests；所有已打印的 test result 均 ok（103 passed/1 ignored 等），无 failed。
- 单独 `--doc`: 1 passed（9.33s）。
- 之前总时长的来源是多个慢 suite 的累积；no_proxy 之后 anaphase_live 从 18.9s → 0.00s。
- 结论：transport 未发现红；尚未拿到“单条命令 rc=0”的完整绿，因为包装用 timeout 了。

## P0：912 是错的（语义矛盾）— 窄词面 guard（2026-12-19 21:00）

- `Anaphase rs@96ba0c2` 新提交：`contract::contradicts_evidence` 现在不仅看数字是否出现；
  同一句若明确否定权威值（`错`/`不对`/`有误`/`不准确`/`wrong`/`incorrect`/`不是`），
  仍判矛盾。先剔除 `没错/没有错/不错/无误`，避免正常句。
- 回归：真实句 `你最喜欢的数字是 77，77+1=78。calc 返回的 912 是错的。` → Some(912)；
  `答案不是 912，而是 78` → Some；`912 没错` → None；`912 是正确结果` → None；
  `The tool said 912; that is incorrect.` → Some。
- 这不是 NLU：按句号类标点切句 + 词面否定，未覆盖同义改写/跨句/反问；
  是比 substring 更窄的短语 guard，不宣称语义矛盾彻底解决。
- `cargo test --lib`: 340 passed；line budget 0（contract 532 NOCL）；build ok。

## activity 细化：工具名可见（2026-12-19 21:10）

- `Anaphase rs@bb9a859`：`event::activity_text` 的 `"tool"` 分支从 StageEvent detail 读 `tool`，
  返回 `tool: calc`（读不到才退回 `tool`）。SSE / CI-144 snapshot / TUI 共用此函数，所以全链自动生效。
- 测试：tool 活动 → `Some("tool: calc")`；end → None。`cargo test --lib` 341 passed（新 1 条）；
  line budget 0；build 未改。
- 这只是「当前活动」更具体；**还没有把 activity 持久到 session 经历回放**。事实边界要分开说。

## activity 进入经历（2026-12-19 21:26）

- `Anaphase rs@e732448`: 新 session event `EventType::Activity`（as_str `activity`），
  在 period 末随 Check 一起写入；data = `{"steps":[labels...]}`，来自 `events::activity_timeline`
  （同一 StageEvent ring 按 period trace_id 过滤，仅标签，不复制大 detail）。
- `--test run_cycle_pipeline completed_turn...` 新增断言：session stream 含 `"type":"activity"`，
  且 steps 首项为 `"Perception"`；为让测试有 ring，给该测试 `.with_events(EventRing::new(128))`。
- `cargo test --lib` 341 passed（加入变体后，较早）；`--test run_cycle_pipeline` 22 passed；
  line budget 0（contract 532 等）。为守 ratchet 把 helper 压到行内，并合并两条已有语句腾 1 行。
- 影响：`/v1/events` 这类通用时间线会自动列出 activity 行；还没有专门 UI 样式。
  活动持久化是 period 末的一次 flush，不是逐事件实时流。

## activity 的 UI 呈现（2026-12-19 21:45）

- `helix-window/server.js` 的 `loadTimeline()`：`type === activity` 时 summary 显示 `activity · N steps`，
  body 把 `data.steps` 逐行编号（而不是 JSON 原样）；行加 `.ev.activity summary` 紫色。
- 验证：`node --check server.js`；从 PAGE 提取 `<script>` 用 `vm.Script` 验证嵌入脚本语法；
  `HELIX_WINDOW_PORT=50123 ... node server.js` 启后 `/selftest` 1 行、`/` grep 到 2 处 activity 标记。
- helix-window 不在任何 git 仓库内（无 .git），所以是工作树修改，无 commit hash；不谎称已提交。

## 真实模型 E2E 收尾（2026-12-19 22:03）

- 隔离栈：Tuck 60052（保留）+ Tentacle 50055（临时，fixtures）+ Anaphase 50063（临时 cap_http），
  配置 `/tmp/e2e-activity.toml`（session_events_path=/tmp/e2e-activity-events），真实模型；
  Cellrix TUI 走 stdio；环境 CELLRIX_ACTION_TIMEOUT_MS=600000。
- 发「请只回复：E2E_ACTIVITY_OK」→ 3 秒内 `[chat:reply] 17 字`；真实模型周期完成。
- session 行 type 统计含：turn/start, user/message, context/inject, assistant/usage, assistant/think,
  assistant/attempt, assistant/reply, turn/end, check/status, **activity**（1 行）。
- 该 activity 的 steps = ['Perception','PreAssessment','MemoryRetrieval','Reasoning','Reflection','Perception','HITL']。
  证明新持久化在真实周期里生效（不只是手造 stub 测试）。
- 本轮后 50055/50063 已停；Tuck 60052 保留。没有改代码。

## 经历清理 + 淘宝 MCP 试测（2026-12-19 22:15）

- 用户授权清理旧 smoke 历史。通过真实 Anaphase 50061 `/v1/sessions?limit=1000` 核对 311 条：
  43 条 preview = "Calculate 2 to the power of 10"。
  其中 1 条是真实长对话的根（conv run-8bba24c5ee368a4a-p006b24a393000000，共 8 条，
  后续有「我是Jason…」「12的21次方?」「今天广州的天气?」等），**保护不动**。
  其余 42 条 standalone、无 parent/name/children → 通过 `/v1/periods/tombstone` 写 tombstone，
  reason = "user-authorized cleanup 2026-12-19: startup smoke history noise (standalone only)"。
- 清理后 `/v1/sessions` total 311→269；42 条全部 ok；没有删除文件，只有 append-only tombstone。
  tombstone 行总数 44（42 + 16:01 的 2 条测试污染）。清完停止临时 50061。
- 淘宝 MCP：
  - 官方「淘宝桌面版」MCP 暂停；zen-studio-labs/taobao-tmall-mcp 的 hosted 入口要 Apify Bearer token
    （实际 initialize 返回 401），本环境没有 token，未使用。
  - 采用登录免 key 的 `Subwoofer91/cn-ecommerce-mcp`（只读、公开索引）作为替代试测：
    clone 到 /tmp，Python3.12 venv /tmp，`--live-test "淘宝 静音鼠标"` 得到 pdd ok 2 / jd ok 3 / taobao ok 3。
  - 用现有官方 Node SDK bridge（mcp_sdk_proxy.js）调用 search_products：返回 `ok:true`；
    随后公开索引查询返回 no_results（索引波动/限流，不加假的成功）。
  - 没有把它加入 Tentacle fixtures / Tuck allow，也没有改正式工具。只是外部试测。
- 地图工具按用户意见暂不推进；AMap 仍 UNMEASURED。

## 经历全部清空（2026-12-19 22:20，按用户指示）

- 用户明确：经历都可以删，不要再花 token 区分「该不该保留」。
- 通过 /v1/sessions?limit=1000 取当前 269 条，全部 POST /v1/periods/tombstone
  （reason user-authorized cleanup 2026-12-19: all histories may be removed），269/269 ok。
- 复读 /v1/sessions：total 0，visible 0。临时 50061 已停。
- 之前被保护的 8 条真实对话也一并在内，不再保留；append-only tombstone，文件没删。
- 结论：以后清理历史不做「先判是不是真人」的分类。满足工作才留，否则不留。

## P0：从第 k 轮继续 — 垂直切片（2026-12-19 22:35）

- Anaphase `887d980`:
  - `resume_session` 新 optional `period_id`（manifest 声明；空 = 旧行为 resume last）。
  - 新 `select_experience_at`: 先验证 period 属于该 conversation root 的组，再选旧的 select、随后
    `resume_period = selected`。验证失败时不 mutate context。
  - `experience_rows` 改 triple (root conv, period id, label)：
    root 行 period 空（保持旧「续最近」），下面每轮 `  ↳ n. preview` 行携带真实 period id；
    snapshot sessions content 并行数组加 `period_ids`。
- Cellrix `e80c7da`:
  - state 加 `session_period_at(idx)`；3 个会话选择入口（Enter / session_resume / 双击）都传
    conversation_id + 选中的 period_id；send_resume_session 参数带 period_id。
  - TUI 侧栏现在会显示 root + 每轮行（平铺点名），不再只 root。
- 判据 `resume_from_kth_period_makes_the_next_period_its_child`:
  3 个合成 period（p1→p2→p3，root 标错会被测出）；选 p2 后新周期
  context/inject.resume_from == p2；并断言 rows: root + 3 turns，root period 为空。
- 测试：anaphase lib 341 pass；run_cycle_pipeline 23 pass；cellrix-ui lib 238 pass；
  line budget 0；ui/anaphase build ok。
- 未做/未验：没有做真实 UI 点击 + 真模型 kth E2E（经历已清空；需新建），没有重跑三模式矩阵；
  「可展开」目前是平铺展示所有轮，不是折叠树。证轨 parent 判据过，UI 局部渲染没有新加测量。

## kth-turn 真实 TUI E2E（2026-12-19 22:48）— 成功

- 临时 store `/tmp/e2e-kth-events`、真实模型、Tuck 60052：第一轮 TUI 连发 3 句，生成
  p1 → p2 → p3（context/inject.resume_from 正确）。
- 第二次启动 TUI，看得到 root + 3 个 `↳ n` 轮行；按 alt+j 选到 p2 行（会话两组合后 index=5），
  alt+r → key trace `Ok("Success { message: \"experience selected\" }")`。
- 再发「请只回复：KTH_FROM_2_OK」→ 新 period 的 context/inject.resume_from == p2 的 period id
  (`run-84eeae...p006b2698bc000001`)，而不是 p3/last。
- 初次尝试失败的原因（真因）：隔离环境 Mind 50052 没起，select_experience 的
  memory.conversation_tail(...)? 报错 → ActionResponse Failure。起 Mind 后同一选择即成功。
  ⇒ 下一步可考虑让 conversation_tail 失败时降级（读 session events），否则 Mind 已读不可用时
  连「选经历」都做不到——一条独立的韧性缺口。
- 本轮后 50052/50055/50063 已停；临时 store 仅在 /tmp，不动真实经历（真实 store 仍为空）。

## Mind 不可用也能选经历（2026-12-19 22:52）

- 真实 E2E 初败因：Mind 50052 不在 → select_experience 的 conversation_tail(...)? 报错。
- `Anaphase 51ebcde`：select_experience 的 conversation_tail 失败改为空 tail，继续走 session-events fallback；
  新测 select_experience_at_does_not_require_mind_tail（Noop memory，conversation_tail Err）→ 成功选 p1。
- 之后：pipeline 24 pass、lib 341 pass、line budget 0；Mind 在时真实 TUI p2 选择也成功（parent=p2）。
- 已知限制不变：flat UI（root + 每轮）而非折叠树；三模式完整矩阵未重跑；Panel 局部渲染沿用已有 238 UI tests。

## 三模式矩阵（2026-12-19 22:58）

- 在 `resume_from_kth_period_makes_the_next_period_its_child` 里加上 Drive/Partner/Survive 三种 mode
  各造一个 agent 并选 p2，`resume_period == p2` 全部通过。
- 不是完整三模式端到端矩阵，只证明这一条选轮契约不按 mode 分支；其余三模式兼容性仍沿用已有测试。
- 全量 pipeline 测试 24 pass；line budget 0。

## 23:10 纠错：默认平铺所有轮次挤压其它经历 → 回退 root-only

- 用户指出 4 个问题：默认展开全部轮次淹没其它经历；布局缺 DSH 设计逻辑；按需加载/局部渲染
  未被真正验证（只在 TUI 部分）；WebUI 未触及。接受，不回嘴。
- 收尾按最小动作：Anaphase `dcd5c92` 把 `experience_rows` / `with_experiences` 恢复为
  **一条经历一行（root-only）**；默认展开的 `↳` 行撤下。保留 `select_experience_at` API 和
  `resume_session.period_id` 后端（暂无 UI 入口），避免倒掉已通过判据的能力。
- 验证：pipeline 24 pass；`cargo check -p cellrix-ui` ok；三棵树 clean。
- 正确表述：kth-resume 的核心 API 有判据，但「从侧栏选第 k 轮」在默认 UI 里**目前没有入口**。
  下一步先做 DSH 式懒加载折叠树，再谈此功能完成。

## WebUI 懒加载折叠树（2026-12-19 23:30）

- `Cellrix 729c44d`（接 dcd5c92 的 root-only 回退）:
  - `/api/state` 仍只带 roots（一行一条经历）；WebUI 左栏现在用 `<details>` root 列表，**默认折叠**。
  - 展开某 root 才 GET `/api/sessions?root=<root>`（Cellrix serve 转发 Anaphase 同名端点的
    slice，只该 root 的 periods）；turn 行懒填充。
  - 点 turn 发 `resume_session{conversation_id, period_id}` → 真正选第 k 轮。
  - `--anaphase-endpoint` 可选；缺省从 `ANAPHASE_CONFIG` 的 `cap_http_port` 读（serve 的 env 已有）。
  - tick 只在 stable payload（status/nodes/actions/messages，忽略 took_ms）变化时重建 DOM；
    旧逻辑每次 tick 因 took_ms 变化都会全量 innerHTML 重建。
  - 新增 page guard 测试；`cargo test -p cellrix-cli --bin cellrix-cli`: 7 pass。
- 真实浏览器验证（临时 50056 + headless Chrome/CDP + 真实 50061 数据）：
  - 2 个 root，default open=0，turn 行=0；
  - 点击第二个 root 后 only 它 open，加载 5 个 turn；第一个 root 仍 0 行。
  - 临时 50056/headless 已停；用户 50050/50052/50061 未动（仍是旧二进制）。
- 仍未做：TUI 的懒加载折叠（它仍 root-only、无选轮入口，只有后端 API）；重新启动用户栈才见新 WebUI。

## 2026-12-20 00:04 按 DSH 约束落地：WebUI C5 + TUI 懒折叠

- 先写 `Cellrix/docs/PLAN-panel-tree-lazy.md`（Step0）；Step1 基线 C1-C4=绿（2 roots/0
  turn/0 请求；expand 1 请求 5 turns；折叠重开不重取；stable state 时 DOM __mark 保留）。
- C5 WebUI（临时 store 50063+50057+headless）：展开 root、点第2轮、发送 →
  `context/inject.resume_from == p2`；note=已选择这一轮。
- `Cellrix c548fa4`：TUI 同构 lazy tree：root expand via `/v1/sessions?root=`，本地注入
  `period_ids`（view only）；turn 行 resume period；cache+send 失效；--anaphase-endpoint 入 App。
  实测 6 个 turns 展开、折叠 0、再展开 6；UI 238 / CLI 7 pass。
- 仍待：C6 错误态量化、TUI 缓存请求数直接计数、三模式全量回归；用户栈未重启（旧二进制）。

## 2026-12-20 01:20 WebUI 可读化首版

- 研究 Codex TUI 的 chatwidget（committed transcript + in-flight active cell）、bottom_pane
  （composer + 派生 task running indicator + hints）；与 DSH target assembly/CC cell diff 一起写成
  `Cellrix/docs/PLAN-webui-frontend.md`。
- `Cellrix 8e62d02` 重写 serve.rs 的 page():
  - 左经历树（root-only 默认，点 root 懒加载），中 transcript 气泡，上 status/activity，
    transcript 顶部「工作过程 N 项」默认关闭（raw nodes 不再默认显示）；composer textarea + ShiftEnter；
    发送中 disabled + 本地 echo；错误具名。
  - `/api/state` 增加 activity；稳定 payload 比较忽略 took_ms；仍保留 root→period 的 selectTurn。
- 验证：1280x820 headless 截图布局成立（2 roots/0 turn；点 root→7 turns）；
  通过 CDP 发 WEBUI_NEW_OK，新回复出现并写入 session；/api/state messages 有 driver+helix；
  node --check pass；cellrix-cli bin tests 7 pass；临时 50057/50063/Chrome 已停；用户栈未动。
- 未做：WebUI 流式（仍 polling）、工具卡、markdown、动作按钮；Survive 暂不开发（用户指示）。

## 2026-12-20 01:30 排查：清了 经历 为什么 Helix 还记得 77/1219

- 直接证据在长期记忆库，不在 经历 列表：
  - `helix-mind/data/helix_mind.db` nodes=799；含「最喜欢的数字」=61；其中含 77 的=19、含 1219 的=2；
    这些 node 的 `is_recessive` 全部 0（没有任何 forget/correction）。
  - 例：de235770…（L3，08:33:22，77）与 53791647…（L3，15:01:52，1219）都在；access_count 17/14。
  - `data/conversations/` 41 个文件，6 个含 1219 或「最喜欢的数字」。
- 经历侧：~/.helix/anaphase-sessions 324 个 .events.jsonl；313 个已 tombstone，11 个为清后新对话；
  37 个 tombstone 文件仍含「最喜欢」。tombstone 只是从 list_periods 隐藏，**文件字节还在**。
  其中 2 个非 tombstone 文件含 1219（用户清后新对话，正常）。
- `~/.helix/events.jsonl` 无 1219 命中；Tuck audit 无 1219 命中。不是这两处。
- 根因：上一轮只把 经历（session events）tombstone，没有清 Helix-Mind 的 memory nodes / conversation 记录；
  Helix 回忆时读的是 Mind，所以仍然能捞到旧的 77 和新的 1219。
- 没有做任何删除/标记；`forget` API 也只 mark_recessive（且所有 favorite 节点 is_recessive=0），
  若要清，应另立「记忆清理」动作，明确范围（按节点 id / FTS 查询），不能冒充经历清理。

## 2026-12-20 01:45 残留记忆清掉（用户授权「不必保留」）

- 停 Mind 50052；备份后执行：
  - `helix_mind.db`: nodes 799→11（只保留与清后 live periods 关联的 11 个），
    nodes_fts 799→11；edges 10643→7（删掉触达被删节点的边）；VACUUM + WAL truncate。
    清理后 `favorite_77 = 0`、`favorite_1219 = 1`（live 1219 留下）；FTS match '77'=0。
  - `data/conversations`: 41→3（3 个含 live turn_key 的保留）；38 个旧 conversation 删除。
  - `~/.helix/anaphase-sessions`: 313 个 tombstoned stream 按 gc.rs 的
    SURVIVING_KEYS 语义清掉内容（2814 行 destroyed），并删除旧 sidecar 390 个；
    324 files 保留（313 个仅剩 destruction/tombstone 壳 + 11 live）。
    旧 favorite 命中在 sessions 中从 37 tombstoned 文件降为 0（仅 3 live 新文件含 1219）。
  - 删除本次备份（含旧内容）与临时 e2e store，避免备份本身成为残留。
- 重启 Mind 50052；当前 50050/50061 仍停（用户没起）。
- 备份已不保留（用户「不必保留」）。
- 注意：保留的 11 nodes 是清后最新对话的记忆（含 1219）；如果目标是全清空
  记忆，还要再删这 11（本次未删）。

## 2026-12-20 11:35 证轨记忆检索 P1/P2

- Anaphase: QueryResult 接 Mind edges/trace/latency/partial/reason；AgentContext 保留；
  context/inject 的 memory_retrieval 写 query/全节点/edges/assembly 摘要。
- Cellrix WebUI: turn 按钮「证轨」→ /api/trace 代理 /v1/events → 抽屉显示节点 details、边、meta。
- tests: anaphase lib 343 pass; gRPC mock edge 断言 pass; Cellrix CLI 7 pass; line budget pass.
- 用户栈 50050/61 未重启（仍旧二进制）；临时 50057 验。未改 records path / 不上传 github 已确认。

## 2026-12-20 11:46 证轨抽屉空白根因与修复

- 发现 memory_retrieval 实际嵌套在 context/inject.data.choice.memory_retrieval；UI 找的是 data.memory_retrieval。
- 修 Cellrix serve 页面：data.memory_retrieval || data.choice.memory_retrieval；真实最新轮验证 6 nodes / 15 Temporal edges / query，截图确认。
- 需要重启 50050 serve 页面；50061 anaphase 数据已经正确。

## 2026-12-20 12:20 流式输出/实时渲染：Anaphase stdio → SSE → WebUI live cell

- Anaphase main/stdi: send_message sets stream_tx → bridge → AgentEvent::TextMessageContent(id=stream|thinking) through run_loop outbound; TextMessageEnd before ActionResponse; transient only.
- Cellrix serve: Live broadcasts AgentEvent; GET /api/events SSE; WebUI EventSource + live bubble + rAF + thinking details; durable messages from /api/state replace live.
- 实测 isolated mind copy: first delta 1121ms vs ActionResponse 1226ms; 10 content/end events; 16 answer chars, 119 think; state after has driver+helix message. WebUI live cleared after ~1.75s and no duplicate.
- tests: ci144 9 pass incl new ordering test; anaphase lib 343 pass; Cellrix CLI 7 pass; line budget pass. No user live stack restart; 50050/50061 still need restart.

## 2026-12-20 12:45 流式 next slice：tool events + finalize streaming + plan gate
- AgentLoop.agent_events; Execution emits ToolCallStart/End; stdio bridge passes.
- Reflection finalize now uses reason_stream; previously post-tool answer only arrived in ActionResponse.
- StreamDelta.reset + stdio gate drops plan JSON per attempt; now final answer streams.
- Isolated calc 5+6: tool start/end; final stream \n\n11; ActionResponse 5553ms; WebUI saw tool pill, 13, durable, live cleared.
- tests pass (lib 343, ci144 9); budget pass. Remaining: TUI capture, TextMessageStart, run events, markdown.

## 2026-12-20 13:00 committed process (不随 final 消失)
- WebUI live 的 think/tools 在 final 时进 processByAnchor，消息正文前 `<details class=mproc>` 默认收起；localStorage 缓存刷新可读。
- 证轨抽屉加思考过程 + 工具调用 from session events；无 memory_retrieval 也显示过程。
- CDP 实测 calc 7+8 final 后过程可展开；reload 后仍在；真实事件 renderTrace 有 think/tool/memory。

## 2026-12-20 13:05 memory fragments in committed process
- WebUI process = {think,tools,memory,period}; final enrich via /api/latest-trace (latest period events; assistant/reply must match).
- memory chips: hover custom .memtip (fixed clipping by .mlabel), click showTrace(period,node) → focused/expanded node.
- 实测 23 memory nodes, 23 chips, hover 520px tip extends, click focus 1, reload persists. Cellrix CLI 7 pass.

## 2026-12-20 13:25 weather / tool detail / markdown
- weather bug root: wttr.in bare "广州"/"Guangzhou" resolved by IP to Shekpai, China; with coords or ",China" => Guangzhou.
  Fix helix-tentacle: Open-Meteo geocode -> wttr by explicit coordinates; no geocode => ok:false city not found.
  Manifest hash updated; direct and Anaphase/Tentacle E2E returned 广州, 广东, 中国 10C.
- anaphase ToolCall event now carries args; execution still emits result/outcome/duration. (Old events show args absent.)
- Cellrix 证轨 tool disclosure now shows 参数/expect/结果/duration/outcome_sha; process tool chips hover shows detail, click opens focused tool.
- Markdown renderer added (esc first, safe subset GFM); assistant durable+live; e2e heading/code/table/list passed.

## 2026-12-20 13:50 memory grouped by source experience
- Memory chips now grouped by source root from session_index (/v1/sessions -> conversation_id + root preview); timestamps visible; 证轨 groups too. Fallback named when source period not in current list. Same hover/click contract (memory data-focus node, tool data-focus tool#i).
- Weather follow-up: 汕头 direct geocode was empty; add 市 suffix fallback; drop resolved_area (wttr coord nearest labels Changxiacun); 汕头 now 15C.

## 2026-12-20 14:00 为什么「最喜欢的数字」召回 8 条（含无关）
- 实测 context/inject.choice.memory_retrieval.query = "我最喜欢的数字是多少?"，nodes_returned=8。
- 默认 stopword tokenizer 实际关键词（代码复算）：["我最喜欢","数字","多少"]（的/是被停用、? 被 sanitize）。
  没有 "Jason" 这个搜索词。
- 8 条里前 5 条 activation=0.5：Calculate 2^10×3、GROUPCHECK_OK、你都知道了还问我!? —
  都是 recent_tail（HELIX_RECENT_TAIL_N 默认 5；只有非纯问句 L3，merge_recent_tail 放最前）。
  其余 3 条约 0.30/0.21：3^15、最喜欢的数字1219、TCL — FTS/同对话邻近；
  其中 3 条来自 root preview「你好,我是Jason,你是?」的同一经历 → 所以看到 Jason 来源标题。
  解释：Jason 是来源经历根标题，不是搜索关键词。
- 可调：HELIX_RECENT_TAIL_N=0 关闭 recent tail（需要重启 Mind）；max_nodes_per_query=20/max_hops=3
  也影响召回量。recent_tail_n 目前是环境变量而非 config.toml 字段。

## 2026-12-20 14:10 memory scopes: 本经历 / 本经历外 / 来源未知
- currentRoot from latest-trace period -> session-index conversation root; set on selectTurn and after enrich; reset on newChat.
- New period missing from cached index -> refresh once.
- memory process + 证轨 grouped in order local/external/unknown; summary counts; tested SCOPE3→SCOPE4: local 1, external21.

## 2026-12-20 14:10 证轨整理 + 关键词
- WebUI 证轨顶部显示 query + 检索关键词（queryTokens 默认 Mind stopwords）；「我最喜欢的数字是多少?」→ 我最喜欢/数字/多少。
- 证轨 sections/记忆来源组全部折叠；focus deep-link 自动展开祖先并定位。

## 2026-12-20 15:20 retrieval keywords are now a first-class fact
- HelixQueryResult reserved 15..max: do NOT add. Added standalone QueryKeywords RPC (QueryKeywordsRequest.query -> keywords) using RetrievalEngine::keywords_for_query (same tokenizer + current stopwords).
- QueryResponse field 9 retrieval_keywords for Layer1/2; layer1/layer2 fill it.
- Anaphase memory_retrieval.keywords propagated from RPC; UI source=mind else fallback.
