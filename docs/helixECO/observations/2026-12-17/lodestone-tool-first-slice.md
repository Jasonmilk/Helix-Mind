# Lodestone 工具 · 第一刀（Mind 侧最小契约 + 自签事件）· 2026-12-17

> 对应 owner 2026-12-17 收口：`CONCLUSION-lodestone-conversation-2026-12-17.md`
> + 台账 C-092/C-093。下一步先接 anaphase 工具调用，不是重造 parser。

## 落了什么

- `crates/helix-mind-storage/src/lodestone.rs`（新）：
  - 卡 = 相对 `.md` 路径（稳定 id/path，拒绝 `..`/绝对路径）；根目录 `storage.lodestone_dir`；
  - 用 **mddag v2.0-draft 参考实现**（git 依赖，pin 到 `b1206df…`，未改 lodestone 两仓）；
  - 读：`depth=lodes` / `lode` / `body`（带 diagnostics；**Lodestone 读深，不是 Helix 的
    L0-L3 记忆层**）；列卡 `list_cards`；
  - 写：`add_lode` / `absorb` / `converge` / `self_sign` / `compress` / `move_pointer`；
  - `self_sign` 只允许 `converged → aligned`；`signer` 缺省/只接受 `helix`（人类补签是以后另一条 action path，
    防止模型伪造 human 签名）；成功会写一个 **`lodestone-events.jsonl` 事件**（含 signer/reason）；
  - 指针在 `pointers.json`（Mind 层），**不在 Lodestone 文档**；`move_pointer` 要求目标片 `aligned`；
  - 所有成功 op 都进 journal（含 `seq` / audit / card / slug / topic），供后续阈值/证轨。
- `crates/helix-mind-api/proto/helix_mind.proto`：既有 HelixMind 服务追加 3 个 RPC：
  `LodestoneList` / `LodestoneRead` / `LodestoneApply`（+ 消息类型）。**没有新端口**。
- `crates/helix-mind-api/src/lodestone_api.rs` + `server.rs`：映射 gRPC 到 store；
  `HelixMindServiceImpl` 多一个 `lodestone: Arc<LodestoneStore>`。
- `StorageConfig.lodestone_dir`（default `./data/lodestone`；`config.toml.example` 同步）；
  `ensure_dirs` 创建。
- Cargo.lock 加上 `mddag` git source。

## 证据

- `cargo test -p helix-mind-storage lodestone -- --nocapture` → **2 passed**（自签/压缩/指针/journal；
  未签名指针拒绝/坏路径拒绝）。
- `cargo check -p helix-mind-api --tests` → rc=0；`cargo check --workspace --tests` → rc=0。
- 测试里的是 **storage 级**；**gRPC 端到端还没跑**（本刀只到契约/handler 编译）。
- **未改 anaphase 的 vendored proto**；工具还没被告知给 Helix ⇒ “像 numbers 那样调用”还没接。
- **未做**：人类补签 action path、阈值计数/自动提示、跨会话 `library`/index、跨 doc 读、卡目录分类。

## 下步（不改结论）

1. 同步 anaphase 的 proto；加一个 builtin（或 tentacle 工具）把 Helix 的 tool call 转到
   `LodestoneRead` / `LodestoneApply`；tool call 仍走 `tool/call`/`tool/result`。
2. 再让 Helix 实际读 `lodes`/`lode`/`body` → absorb → converge → self_sign → move_pointer 一条真链。
3. 之后再谈门槛阈值、长期主题卡、跨会话目录；接口已经按 card id/path 泛化。

> **同日第二刀（anaphase）**：vendored proto 已同步 3 个 RPC，`MemoryAdapter::lodestone`
> 与 `Pipeline` 的 `lodestone` builtin 已接；记录见
> `anaphase-helix/docs/observations/lodestone-tool-wiring-2026-12-17.md`。
> 以上“未改 anaphase”只指第一刀当时；真实 Mind→Tentacle 端到端仍未跑。

## 同日追加：真 gRPC 链（2026-12-17）

- 新测试 `crates/helix-mind-api/tests/lodestone_grpc_chain.rs`：起真实
  `HelixMindServer` + 生成的 `HelixMindClient`，经 gRPC 做完整一条：
  `LodestoneList`（空）→ `add_lode` 话题/片 → `read depth=lodes` → `absorb` →
  `converge` → `self_sign`（helix）→ `compress` → `move_pointer` →
  `read depth=lode` / `body`，并读 `lodestone-events.jsonl` + `pointers.json`。
  **1 passed**。这条覆盖了真实 handler / 真实 `mddag` store / 真实 journal。
- 为此补了模型可用的两个返回字段：`LodestoneApplyResult.slug = 6`（`add_lode`
  解析出的 slug，不必从 audit 猜）；`LodestoneReadResult.slugs = 3`（`depth=lodes`
  与 text 同序，供下一步 `lode`/`body` 用）。
- 上文“gRPC 端到端还没跑”是当时状态；**已由本测试补上**。
  **真实 LLM 回合**随后已跑（2026-12-17 01:58 CST，`coder-3b`；计划由 prompt 给定）：
  见 `live-lodestone-turn.md`。**自主决定计划仍未验证**。
