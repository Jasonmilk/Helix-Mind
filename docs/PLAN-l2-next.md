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

### C. 真实全链路验收（未执行；待隔离环境）
- 2026-12-21：环境有 `~/.helix/anaphase-live.toml` 的真实 endpoint/key，也跑着 Mind/Anaphase/Cellrix live 进程；
  但 live Mind 进程启动于 17:36，早于 23:28 的新二进制（无新 L2 RPC）。**未杀 live 进程、未重启 Cellrix 会话、未拿 live key 做测试调用。**
- 还没有隔离端口 + 临时 DB + 可控会话的 real-LLM 全链路；本轮没有发真实模型请求。
- 出口：一条可复核的真实验收记录；在此之前不把 mock/静态预览说成真实全链路。

## 红线

- 不改旧 ADR / 不启动 v2；不把静态预览或 mock 说成真实 LLM。
- 不扩大证据面：切到 B/C 前 A 必须闭；若 B 触雷，记录并只做可验证的最小增量。
