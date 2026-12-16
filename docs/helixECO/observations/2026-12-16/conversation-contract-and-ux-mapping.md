# conversation 协议契约 + Cellrix 读取侧（2026-12-16）

> 依据：owner 2026-12-16 确认写方 **A**（Mind 写内容，anaphase 原样转运）。
> 本轮只做契约与读取侧；**Mind 的真实写方产出尚未做**，不在本轮宣称完成。

## 做了什么

### 1. 协议（Cellrix `protocol`，`6102d8b`）

`SemanticSnapshot` 增一个可选字段：

```rust
conversation: Option<ConversationView>
```

- `ConversationView { entries: Vec<ChatEntry>, as_of_seq: u64, has_more: bool }`
- `ChatEntry { seq: u64, role: ChatRole, text: String }`
- `ChatRole`: `driver | helix | system | unknown`（未知值降级，不炸）。
- `Option` + `#[serde(default)]` + `skip_serializing_if = "Option::is_none"`：老上游无字段 → `None` → 界面仍是诚实 `[chat:unprojected]`。
- 不升 `SAP_VERSION`（分帧版本与字段无关）。
- 测试：新字段可反序列化并往返；无字段正常；未知角色降级为 Unknown。
- `docs/hash-domain.md` 已补 `SemanticSnapshot.conversation` 归类（域内；视图需随对话变化重绘）。

### 2. anaphase 只做原样转运（`8c95e05`）

`ci144/mod.rs` 的 vendored `SemanticSnapshot` 增同名字段，但类型是
`Option<serde_json::Value>`（**不复制 conversation 的类型定义**）。原因：

- 写方是 Mind，身体不改写/不解释；opaque carrier 正是这个意思。
- 之前一份 conversation schema 只在 protocol；anaphase 不再持有第二份 schema。
- 原 `project_snapshot` 填 `None`，旧链行为不变。

同时修 K18 的读形器（`tests/ci144_vendored_consistency.rs`）：P0d 把 protocol 字段私有化后，
旧读形器只读 `pub ` 字段 ⇒ 会把已一致的形状读成漂移。现在**私有字段也算**；本仓 14 个
vendored 类型对齐。K18 只对字段名/顺序负责；conversation 的 schema 在 protocol，anaphase 的
opaque 字段由字段名参与一致性。

### 3. Cellrix 读取侧（`3f2106b`）

- `presentation::conversation_from_projection()` 不再恒返回空：把 `seq/role/text` 映射到本地
  `ChatEntry`；显示锚点用 `#seq`（不是编造时间戳）；`ChatWho` 增 `System`/`Unknown` 两种身份标签。
- 返回 `Vec<ChatEntry>`；TUI 渲染拿到局部绑定，Web 面 `serve.rs` 也直接读投影。
- `[chat:unprojected]` 三态不变：投影有内容不标；本地有、投影无才标；两边都无则空白。
- `s1_removal_loses_no_conversation` 解除 ignore（字段已存在，前提判据转绿）；S1 临时桥本身
  和后续 2.x 判据未拆，留给下一步（不把"字段在"冒充"桥已拆"）。
- 文档补记：`after-helixmind-lands.md`、`S1-CI144-conversation-field-proposal.md`。

## 由 CI 抓到的旧红（已在本轮翻正并具名）

1. `mind_integration` mock 缺 `assemble_context`/`need_arbitration`（`08e2386`）。
2. G3-2「卸盲折叠」后，两个整合测试仍断言旧截断行为 ⇒ 按新契约翻成
   "anaphase 不再按预算截断，Mind 拥有预算"（`2a7aa85`）。
3. `run_cycle_snapshot` golden 的 `context/inject` 缺新的 `fold_report` 字段：
   新行为 `{"source":"anaphase_degrade","reason":"mind_unavailable","injected_chars":0}` 是 G3-2 的
   具名降级，不是纯搬家。golden 已重生成并写明原因（`e117562`）。
4. Cellrix 的 `hash-domain` 归类门因新字段未归类而红 ⇒ 补归类行。

## 证据

- anaphase CI（`e117562`）：**success**（含 K18、memory_budget、run_cycle_snapshot）。
- Cellrix CI（`3f2106b`）：**success**（补归类后；`6102d8b` 的 hash-domain 红已关闭）。
- helix-mind CI（`6bf00e9`）：**success**。
- 本地：`cargo check -p cellrix-ui --tests` rc=0（17m19s，冷编译）；
  `cargo test --all-features --test run_cycle_snapshot a_whole_cycle_matches_the_snapshot` rc=0。
- 合拢屏复跑（Cellrix `3f2106b` · helix-mind observation 前头）：**rc=0**；未闭合段 0；本轮不改签收、不重开合拢段。

## 尚未做 / 具名缺口

- **Mind 写方**：仍没有 conversation 的真实产出；当前 `conversation` 恒 None ⇒ 屏仍走 `[chat:unprojected]`。
- **MessagePack 端到端**：anaphase opaque value 与 protocol `ConversationView` 的 rmp 往返尚未由真链覆盖
  （JSON 反序列化已测；K18 只对齐字段名；等 Mind 产出后必须补真链）。
- **S1 拆除 / 2.x 判据 / 流式接入 / 证轨白盒**：未做。
- **读取成本**：`conversation_from_projection` 目前每次调用建一个短 Vec（尾窗有界）。先按需，待实测再谈缓存；
  不先造缓存层。

## 下一步

1. Mind 侧按 A 产出真实 `conversation`（由 Mind 自己决定内部形状；Cellrix 不窥探）。
2. 首链注入后，用真链验证 rmp/JSON 两端与两面（TUI/Web）同源。
3. 再接 `AgentEvent` 的现有 delta 流，替掉 Web 的定时 `/api/state` 重取（不加新端口；若需新 route，按链-6 签）。

只借结构，不抄名称/文案/代码；本轮的协议词都是项目自己的词（conversation / seq / 水位 / 尾窗）。
