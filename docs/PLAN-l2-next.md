# PLAN — L2 next（成立后的增量；v2 仍不启动）

> 2026-12-21 后半；前置：`PLAN-l2-usable.md` 已标工程完成，待用户验收。
> 原则：一次只推一段；每段先测试后提交；不把未验证的 UI/LLM 链路写成绿。

## 现状（已完成，不重做）

形状/必填门、HonorStamp+Ed25519、持久化 hash chain、只读 API、Anaphase Citable 注入、
`verify_derivation` 工具 + `proof_chain`、签名准入 RPC、签名撤回、真实 wiki oldid 基例、静态 UI 预览。

## 三段计划（按顺序）

### A. 形状补齐：`language` + `claim_kind`（done）
- [x] ClaimVersion 新增必填 `language`（如 zh/en）与 `claim_kind`（law/model/definition/observation/derived）。
- [x] 必填门同步；缺 language 空串、缺/非法 claim_kind JSON 均拒；现有 fixtures 带上。
- [x] L2ClaimSummary 增加 language / claim_kind。
- 出口：`cargo test -p helix-mind-core l2_claim` + API/storage l2 tests 全绿；contract 文档更新。

### B. Cellrix 专用推导链 UI（done）
- [x] 复用 TextMessageContent；`l2-proof#*` 消息在 Cellrix 路由为 `Block::Proof`，不再混入模型正文。
- [x] 默认折叠一行；已有 `alt+t` 展开状态可展开完整链（包括完成后）。
- [x] `Block::Proof` 不进入 `Blocks::text()`；新增 Blocks 单测；`cellrix-ui --lib` 239 passed。
- 出口：Cellrix UI 专用 Proof 块完成；Anaphase 仍默认 `admitted=false`，无自动准入。

### C. 真实全链路验收（done, isolated）
- [x] 隔离 Mind（50152，临时 SQLite/种子）+ 隔离 Tentacle（50151）+ 真实模型 `agnes-2.5-flash` 的 one-shot。
- [x] 模型看到 2 条 Citable L2 claim，生成 `verify_derivation` calls；工具返回 green / used [0,1] / admitted=false；模型正确作答。
- [x] 证据：`docs/evidence/l2-real-run-2026-12-21.md` + `.events.jsonl`（sha256 d3b344…）。
- [x] 实跑暴露并修复：Tentacle 不可达隐藏内置工具、空 endpoint 导致 pipeline 未绑定、`version:"v1"` 解析、整句 query 不命中 claim。
- 未做：真实模型的签名准入（这次只 verify）；UI 现场截图。live 进程未动；临时 key 配置已删除。

## 红线

- 不改旧 ADR / 不启动 v2；不把静态预览或 mock 说成真实 LLM。
- 不扩大证据面：切到 B/C 前 A 必须闭；若 B 触雷，记录并只做可验证的最小增量。


## 追加：live 接通（2026-12-22）

- [x] 最新二进制+真实 wiki claims 已接入 live（独立受控栈），并重启到正常配置。
- [x] live `context/inject.choice.l2_claims=3`，实际 prompt 含 `[L2 claims]` block（trace len 4155）。
- [x] live `verify_derivation`: green / used [0,1] / admitted=false。
- 证据：`docs/evidence/l2-live-2026-12-22.md`。
- 遗留：模型最终表格把 ideal_gas 误写成 c2（同轮 pre-tool 文本正确）；纠正 follow-up 触发 raw tool receipt fallback。见证据文档。
