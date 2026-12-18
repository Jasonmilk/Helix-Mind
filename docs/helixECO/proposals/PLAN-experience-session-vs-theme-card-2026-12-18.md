# 计划 · 经历是会话；主题卡才是 Helix 的笔（2026-12-18）

> Owner 2026-12-18 纠正：**没有选中会话就是新会话（新经历）；选择经历才是继续**。
> 经历卡不该由 Helix 自己调工具创建；Helix 自己维护的是长期主题卡（自画像、人物、工作、爱好……），
> 它觉得值得时才建。本页只做计划，不改代码。
> 本页修正 2026-12-17 `CONVERSATION-LODESTONE` §5 里「两种卡同一种 Lodestone 文档形态」中关于经历卡的部分：
> 经历以会话为事实源，不再另存一份 `.md` 副本；主题卡仍是 Lodestone 文档。

## 定盘星

| | 经历（experience） | 长期主题卡（theme card） |
|---|---|---|
| 本体 | 一次会话的 conversation 记录（lineage root） | 一份 Lodestone 文档（稳定 id/path） |
| 谁产生 | 运行时：新会话 / 选中的旧会话 | **Helix 自己**：觉得某个人/主题值得记时 |
| 何时 | 新会话第一句就会产生；无需模型调用工具 | 跨会话、按需；不是每轮、不是每个人 |
| 事实源 | Mind conversation（+ session events 的 period 链） | 它自己的文档；片可链回经历 id/period |
| 界面 | 新会话 / 经历列表（会话列表）/ 选中即继续 | 主题卡库；可看、可改、可溯源 |
| 生命周期 | 真会话为一条经历；可改名/归档 | 长期存在、可自签/更新、旧片留历史 |

**恒等关系**：`experience_id = conversation_id = period lineage 的根`。
经历条目的标题用现有会话名/首句；时间取 period 的 first/last；不另造 id，不复制正文。

**默认规则**：打开窗口没有选中任何经历 → **新会话**。只有显式选中某条经历 → 继续同一条
`conversation_id`（载入 tail + resume period）。「继续上次」只能是显式入口，不能是默认。

## 当前实现里要拆掉的两处（不是加新层）

1. **`record_conversation_turn` 的「本轮恰好碰过一张 lodestone 卡 → 把它 bind 成
   conversation 的 card」**：这回答的是“这轮用了哪张主题卡”，不是“这段经历是谁”。
   经历的身份不能再由模型工具调用决定。`bindings.json` 保留为历史数据、不删除；
   经历路径不再读/写它。`ConversationCard` 不再作为经历卡入口。
2. **`run_stdio_mode` 启动时 `resume_last_conversation()` 自动接最新一段**（2026-12-18 上午刚加）：
   违反「没选中 = 新会话」。改为默认新会话，恢复能力留给「选中经历」这条显式路径。
   `resume_last_conversation` 可改作显式「继续上次」或移除；不能静默执行。

## 已有底座（只读核对）

- `conversation_id` 已由 period lineage 根导出；conversation append/tail 在 Mind；重启无状态。
- anaphase HTTP 已有 `GET /v1/sessions`（period 摘要、root 闭包）与 `/v1/sessions/rename`（会话名）；
  `/v1/chat` 已能凭 `job_id` 显式续接。stdio 的 `send_message` 走的是 `run_cycle_gated`，
  尚未接「显式选经历」。
- TUI 侧还留着**休眠的** `sessions` 侧栏：读快照节点 `sessions.branches`、`session_sel`、
  `resume_session` 动作壳；但 anaphase 的 snapshot 没产出该节点、manifest 没声明该 action，
  实际不可达。可复用形状，不能当作已完成。
- 真实 `data/lodestone` 里 0 张卡、无真实 bindings（theme card 尚未开始；不要造空卡）。
- 现在 TUI 有对话续接（`conversation_tail` + `context.conversation` + `resume_period`），
  这是 Step 0 要改默认的代码，而不是新体系。

## 实施步骤（一次一件；每步先有能红的判据）

### Step 0 · 先把语义改对（不增接口）
- 取消 stdio 启动自动续最新；默认空（新会话）。有旧历史也不带进首帧。
- 新会话第一次发言后 → 新 `conversation_id`；再次发送 → 同一条。
- conversation record 不再把 lodestone 工具碰过的卡当作经历卡；0 次工具调用也要有经历记录。
- 判据：带旧 conversation 的临时库启动新 TUI → 画面不显示旧消息，发送后产生新 root；
  无任何 lodestone 工具调用的两轮也有 conversation；原有工具卡绑定不影响经历 id。

### Step 1 · 经历列表 + 选择恢复
- 读模型：从 session events 按 `conversation_id` 聚合出最近经历（id、标题、last_active、预览）；
  只读、派生，不建索引库。标题沿用会话名/首句；人可改名用已有 rename 路径。
- TUI：把休眠的 `sessions` 侧栏接起来（快照节点给它真实来源；动作按稳定的
  `conversation_id`，不用易漂移的 index）。增加 `新会话` 入口（键盘动作）+ 选中即恢复。
- Web：同一读模型/同一动作（不另造语义）；顶端就有「新会话 / 经历列表」。
- 选中：用 `conversation_id` 取 tail、恢复 `resume_period`，之后 append 同 root；
  新会话：清 `conversation/period/resume_period`，不继承。
- 判据（两轮以上）：列表两条 → 选旧一条 → 旧消息显示 → 发送后旧 root 的 seq 递增；
  再选「新会话」→ 发送 → 新 root，旧会话不变。无选中/重启默认新会话。
- 顺序：先读模型 + 快照节点，再 TUI 动作，再 Web；不要先造新存储/新端口。
  何时把 `/v1/sessions`（period 级→conversation 级）改成共用读模型，作为 Step 1 第一个判据。

### Step 2 · 主题卡（Helix 自己的长期生活）
- 保留现有 `lodestone` 工具写路径（add_lode/absorb/converge/self_sign…）；**不由系统自动
  每会话/每人创建**。模型自行决定，可先 draft；价值判断由它自己。
- 约定主题卡与经历的区别：稳定 path/id，跨会话；在文中链回来源经历
  （conversation_id/period_id），不复制对话正文；更新/自签/旧片留历史沿用 Lodestone。
- 第一张可从 Helix 明确感到值得的主题开始（自画像/工作/爱好/人物之一）；没有就不建。
  不预造空卡、不为了填列表建卡。工具现有 `op=list` 返回的是全部 Lodestone 文档，
  先不要把它当“经历列表”。
- 判据：一次真实对话里模型调用一次 `lodestone add_lode` 建主题卡 → 该卡出现在主题卡列表，
  且不改变任何 conversation 的 identity/experience 列表；没有调用时主题卡为 0。

### Step 3 · library（只读门面）
- 两张清单永远分开：**经历列表**来自 conversation/session_events；**主题卡列表**来自
  Lodestone store。不要用一个 `cards` 数组混装两种生命周期。
- 都是按需读取，不建第二份索引；选择经历=继续（Step 1），选择主题卡=直接读它的
  `lodes`/`lode`/`body`（人选优先，无 SA-Core 权重）。
- 判据：两条列表都可从真实数据生成；0 张卡时主题卡区是空态而不是伪造条目；
  选经历与选主题卡走不同路径、不混淆。

## 不做／暂缓

- 不做自动会话摘要/自动主题卡（省 token，也防止伪造经验）；不强迫模型每轮写卡。
- 不建新存储、新端口、新第五层；不复制会话正文做“经历卡文件”。
- 不恢复 SA-Core 熟路/召回权重；不把 library 当新检索框架。
- 历史 bindings 不删、不迁移（当前实际 0 条）；旧 `ConversationCard`/`bindings` 路径冻结，
  不再当经历的来源。

## 停点

Step 0 改默认 + Step 1 经历列表/选择完成为止，是这条线的第一个可验收闭环；
在那之前不启动长期主题卡和 library 的实现。若 Step 1 需要新 RPC/新快照字段，
先量现有 `sessions` 契约与 `/v1/sessions` 能否复用，避免造第二套。

## 执行记录（2026-12-18 12:10 CST）

- **Step 0 已落（anaphase `657349d`）**
  - `run_stdio_mode` 去掉启动 `resume_last_conversation()`：默认新会话。
  - `run_cycle_continued` 不再把本轮碰过的唯一 Lodestone 卡传给 conversation append
    （统一传 None）；测试改为 `a_turn_using_one_theme_card_does_not_set_the_experience_card`。
  - 真链路：带旧 history 的临时库启动新 TUI → 首帧无旧消息；发 `STEP0_NEW_SESSION` 后
    `conversations/*.jsonl` 7→8，新建 root。
- **Step 1 已落（anaphase `1d23411`, Cellrix `c35a6f4`）**
  - 读模型：从 session events 按 conversation_id 分组（`group_into_conversations`）取最近 8 条；
    快照塞入既有 `sessions` 节点：`branches`（显示）+ `conversation_ids`（与 branches 同序）。
    `＋ 新会话` 是 branch 0 / conversation_id 空串。
  - manifest 增声明 `resume_session(conversation_id)`；stdio handler 用稳定 id，
    `select_experience("")` = 清 conversation/period/resume + 清本会话瞬态；
    非空 = 从该 conversation 的 tail + 最新 period 恢复 `conversation/resume_period`。
  - TUI：既有休眠 `sessions` 侧栏接上；`send_resume_session` 改发 **conversation_id**
    （不再发 index）；初次按 alt+j 从 0 开始选，不再跳过第一项。
  - Web：`/api/state` 的同一节点 → 顶部 `<select id=exp>`；选 `＋ 新会话` / 旧经历都走
    同一 `POST /api/action {action_id:"resume_session", parameters:{conversation_id}}`。
  - 真链路（同一临时库）：
    - TUI 启动：新会话空、经历列表显示 5 条旧经历；Ctrl+B×2 → alt+j×2 → alt+r 选中旧
      conversation，顶部显示 `STEP0_NEW_SESSION`（旧 driver+reply）。
    - Web `/api/state` 初始 unprojected=true items=0；`resume_session` 旧 id → items=2；
      再发 `RESUME_NEXT_OK` → items=4，conversation 文件 seq 1..4 同一 root（无新 root）。
      `resume_session("")` → unprojected=true items=0（新会话）。
  - 自动化：ci144_transport 7 passed；run_cycle_pipeline 22 passed；cellrix-ui lib 238 passed；
    serve_is_loopback_read_only 12 passed；line budget rc=0。
- 未做（仍 Step2/3）：主题卡写入/自画像卡、library 双清单界面；不碰 SA-Core。
- Step 0 CI：Anaphase **#182 success**（`657349d`）。
- Step 1 CI：Anaphase **#183 success**（`1d23411`）· Cellrix **#579 success**（`c35a6f4`）。

## 更正（2026-12-18 12:32）· 8 条上限没有依据，已删

Owner 指出 Step 1 实现里的 `out.truncate(8)` 是武断上限。它没有数据依据，是为了塞进侧栏高度的
临时妥协——违反「不静默截断」。已改：
- **数据层不再截断**：`experience_rows` 返回全部分组（只保留显示用的 80 字标签截取，不丢记录）；
  snapshot 的 `branches`/`conversation_ids` 全部对齐；Web `<select>` 全量。
- **TUI 显示层做滚动**，不是数据上限：`sessions` 节点不再走可复用缓存（选择变化必须重画），
  当 `session_sel` 超过可见行数时把视图滚动到选中项，整行选中标记同步。
- 实测：在 temp session 造 11 个 conversation root（共 12 行含“＋新会话”）：
  旧实现只能看到前 8 行；现在 `session_sel` 走到最后一行时显示
  `NO_TUCK_CHECK / KNOWN_GOOD_CHECK`，`▶` 落在选中行，`session:12`。
  TUI UI lib 238 passed；synthetic fixtures 已从 /tmp 删除。
- commits：anaphase `1a6a43c`（删 cap）· Cellrix `c5f71f9`（滚动 + 强制重画）。
- 删 8 条上限 + 滚动修复 CI：Anaphase **#184 success**（`1a6a43c`）· Cellrix **#580 success**（`c5f71f9`）。

## 修 · 选中经历后输入不发送（2026-12-18 12:48）
- 现象（owner）：鼠标选中经历 → Enter 打开旧对话 → 输入内容 → Enter 没有任何反馈。
- 根因：点选/选经历时 `focus_domain = Sidebar`；Enter 先命中「侧栏 Enter = 恢复所选经历」，
  **复用后没有把焦点送回 Main**。输入的字虽然进 buffer，但 Enter 再次被当成 resume_session，
  永远不会进 `send_message`。
- 修（Cellrix `ffdbe97`）：三处选中经历后（侧栏 Enter / alt+r / 鼠标双击）调用
  `send_resume_session` 后把 `focus_domain` 设回 `Main`；修改 3 行。
- 实测：Ctrl+B×2 → alt+j 选旧经历 → Enter 恢复 → 输入 `ENTER_RESUME_TYPE` → Enter；
  屏幕出现消息 + `[chat:reply]`，无 ✗；alt+r 路径同样通过（`AFTER_RESUME_TYPE_EXTERNAL`）。
- 回归：cellrix-ui lib 238 passed。
- 焦点修复 CI：Cellrix **#581 success**（`ffdbe97`）。

## 修 · 经历列表的键盘/滚轮（2026-12-18 13:08）
- Owner：alt+J/K 无法操作，经历也不滚动；记忆里"只支持鼠标"。
- 真因：`alt+j/k` 是现有 keymap，但 macOS Terminal 的 Option 键默认可能发 `∆/˚` 而不是
  Meta 组合；pty 发 `ESC j` 时可通，真实键盘不通。旧状态栏只提示 alt+j/k，没提示已存在的
  **↑/↓ 选择**（只要侧栏焦点）；鼠标滚轮也没接处理。
- 修：`ui/src/app.rs`（待 CI 读数）
  - 鼠标在经历区域滚轮上/下 → `session_sel` 移动并滚到可见行（复用滚动逻辑）；
  - 状态提示改为 `点击或 ↑↓/alt+j/k 选 · Enter 继续`。
- 实测：12 行 synthetic 会话，鼠标滚轮 12 下 → 选到最后一行、滚动到 `KNOWN_GOOD_CHECK`、
  `session:12`；Ctrl+B×2 后 ↑/↓ 12 下同样滚到末行。alt+j/k pty（ESC j）也可用。
- 未改：其他区域不响应滚轮导航（目前滚轮只作用于经历列表）；不改已有 keymap。

## 追修 · 鼠标选经历后输入框仍是「Send message」而非「输入中」（2026-12-18 13:18）
- 上一条只把 `focus_domain` 调回 Main；但鼠标点击经 `InputHandler::handle_mouse` 把
  `focus_user_set=true`、焦点管理器 active=sessions。`FocusManager::rebuild` 会保留
  "仍合法" 的旧焦点 ⇒ 清 focus_user_set 也不足以回到输入框；输入能用但 UI 不显示
  「输入中」，和用户看到的不一致。
- 修：`focus_chat_input()` 在三条选经历路径（Enter/alt+r/双击）调用，显式把
  focus_manager.active_focus_id 指回带 needs_input 的 action node；同时清 focus_user_set。
- 实测（鼠标 SGR 点击真实经历行 → Enter）：屏幕变「Send message · 输入中」，发送
  `AFTER_MOUSE_FOCUS_FIX` + Enter → marker + `[chat:reply]` 均出现。
- 回归：cellrix-ui lib 238 passed。
- 滚轮/箭头修复：Cellrix `607162e`，CI **#582 success**。
- 输入焦点显式回落修复：Cellrix `1d21579`，CI **#583 success**。

## 修 · 选旧经历却是空白：补 legacy conversation（2026-12-18 13:30）
- Owner：选择经历后应加载之前经历。实测真实 session_events 有 **221 个 conversation root**，
  但 Mind conversation store 只有 **4 个文件**（10 个文件含测试 id）；今天之前的 217 个经历
  (user/message + assistant/reply) 从未写 conversation writer ⇒ 选中后 tail=[]，界面空白。
- 修（anaphase `b0cc15e`）：`select_experience` 发现 `conversation_tail.entries` 为空时，
  按该 conversation 的 period 顺序 `read_period`；`user/message`→driver、
  `assistant/reply`→helix，用 `turn_key=period_id` 幂等 `conversation_append` 回填 Mind，
  再取 tail。已有 conversation 的不动；0 条也不造。
- 真链路：新造一个只有 session events、无 Mind conversation 的 `run-feedface…` 根 →
  `resume_session` → `/api/state` `items=2, unprojected=false`（旧 `STEP0_NEW_SESSION` + 回复），
  并出现对应 conversation 文件；测试后删除临时 root/conversation。
- 回归：ci144_transport 7 passed；run_cycle_pipeline 22 passed；line budget rc=0。
- legacy backfill CI：Anaphase **#185 success**（`b0cc15e`）。

## 修 · 鼠标选经历后视图跳、无滚动条/对话不能滚（2026-12-18 14:18）
- 现象：滚到下面后点可见经历会跳到"可见最后一行"；经历卡无滚动指示；对话页无滚动条、滚不动。
- 根因 1：`sessions_scroll` 每帧按 `sel` 重算 `sel+1-inner`（不管当前视口）⇒ 滚动后再点任意可见行就重对齐。
  改：保留当前 scroll，仅在 sel 在窗口外时最小滚动（向上/向下各一步）。
- 根因 2：聊天 `scroll` 原以「条数」计并 clamp 到 `len - record_rows`；10 条长回复折行可超屏，但条数 < 行数
  ⇒ clamp=0，PgUp/滚轮没反应，也没滚动条。改：**按行滚动**，全部消息先折行，再取
  `[len-scroll-record_rows, len-scroll)` 窗口；`scroll_max` 单元格把真实最大行数回馈给 App 夹紧。
  设 `scroll=0` 于选中经历/发出消息；`scroll_back` 按 5 行。
- 根因 3：history 命中 `node_content_hash` 缓存（scroll 不在 hash）⇒ PgUp 改了状态但不重画。
  改：history 不参与复用（sessions 已如此）；`scroll_max` 不被 input_only 的 send_message 副本清零。
- 加：经历列表右边框滚动条（thumb 按 scroll/total）；对话记录区右边框滚动条；
  鼠标在对话区滚轮（up=+1 行，down=-1 行）。
- 实测：10 条真实长对话 `run-a672…` 渲染 36 行、可视 ~25 行、max=11：选定后贴底；
  PgUp 后顶行从旧区段换到 `你 #5`，再滚轮向上继续变化（此前均 no-op）。
  12 条 synthetic 经历：箭头/滚轮滚到底，点击可见中间行后视口不跳、点击行仍是选中；`█` 出现。
- 回归：cellrix-ui lib 238 passed；受影响 7 个 integration files（errors_live、expanded_thinking、
  history_text、think_summary、thinking_max_rows、verbose、assembly_cost_ignored）均 pass。
- 修：Cellrix `43209b6`（待 CI 读数）。
- CI：Cellrix #584 failure——`cli/tests/no_byte_slices_on_text` 判 `lines[visible_start..visible_end]` 为文本字节切
  （假阳性但必须遵门）；改 `lines.get(range).unwrap_or(&[]).to_vec()`，Cellrix **#585 success**（`9914790`）。
