# P2 library：先量再动（2026-12-18 11:20 CST）

按 `next-arc-plan` 准备开 P2（library / 第一张长期主题卡）前，只读实测：

- `helix-mind/data/lodestone`：**0 张 .md 卡**（`anaphase-helix/data/lodestone`、`~/.helix/lodestone` 也为 0）
- `helix-mind/data/conversations/bindings.json`：**不存在**（0 条 conversation→card 绑定）
- 最近 20 个 session events 里唯一一次 `lodestone` tool call 是 **op=list**，结果
  `{"ok":true,"cards":[]}`（`run-9bb59e54382c6e23-p006b24a3f1000000`）；没有 `add_lode`
- 因此 P0（conversation↔card 绑定）与 P1（当前卡 lodes 注入）**尚未在真实会话里被触发**；
  “真实用过一次”只验了收发/续聊，不等于经历过一张卡。

## 结论（JW-Zen：不要先造空架子）

P2 现在没有可枚举的数据；先写 library/index 或建空卡是假进度。
下一个具体动作应是 **在真实对话里落第一张经历卡（op=add_lode，唯一 card 时由现有
conversation append 自动绑定）**，再跑一次 `op=list`/library 枚举。满足后再谈长期主题卡。

本轮不造卡、不新增接口、不改 SA-Core。实测数在此，待真实卡出现后继续 P2。
