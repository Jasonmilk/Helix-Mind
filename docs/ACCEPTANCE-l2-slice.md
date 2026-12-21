# L2 “可用纵向切片”验收记录

> 2026-12-21（Asia/Shanghai）· 供用户验收；未获用户验收前不启动 v2。
> 设计依据：ADR-0046 已 Accepted；claim-shape / formal-grammar v0 已 Accepted。

## 已交付

| 层 | 内容 | 证据/落点 |
|---|---|---|
| 形状 | Claim = name/aliases/formal/symbols/scope/assumptions/slots/authors；SourceRecord；Derived/claim ids | `docs/spec/l2-claim-shape-v0.md` |
| 必填门 | 缺/空 name、scope、slots、retraction_condition 拒绝；无 claim_id/gloss 回退；JSON 缺 name 拒绝 | `l2_claim` tests |
| 署名 | HonorStamp：originator/registrar；L0 hash、Ed25519、canonical content_cid、域分离、旧作者保留 | `8111a9f`、`a2561ec` |
| 数量 | phase 由 ledger 折叠；covered = 不同 slot 数；撤回→降级；不存可写 phase | `56b19f4` 等 |
| 持久化 | `claim_events(seq, prev_hash, event_hash, event_json)`；hash chain；replay 重验签 | `2872b13` |
| 只读 API | `L2ClaimList` / `L2ClaimGet`；默认 Citable；`ClaimCard`；SignerDirectory sidecar | `f643376` |
| Anaphase 注入 | GrpcMindAdapter.l2_claims → MemoryRetrieval → Reasoning prompt 独立 L2 小段；默认 Citable；预算约束 | Anaphase `0d31bb9` |
| 推导验证 | `ClaimLedger.verify_derivation` + RPC `L2VerifyDerivation`；只读、candidate-only、`admitted=false` | `e660118` |
| Anaphase 工具 | builtin `verify_derivation` → Mind RPC；结果作为 evidence | Anaphase `860e681` |
| 真实来源 | 中文维基 oldid=88221924 固定 SourceRecord → 签名 claim → Citable 列表/Get | `87a8bc5`、`docs/spec/l2-wiki-source-fixture.md` |
| 准入/撤回 | green → 显式 admission → target Crystal → 撤回 premise → target Liquid并退出 Citable 搜索 | `cae5557` |
| 准入签名 | `AdmitSigned`；verifier role；edge cid 绑定；签名目录；admitted 才计槽 | `82e0580` |
| UI 预览 | `proof_chain` 文本 + [l2-proof-chain.html](ui/l2-proof-chain.html) 静态渐进披露预览 | `90551b7` |

## 可复跑命令

```bash
# Helix-Mind（核心 / 存储 / API 全套）
cd /Users/jason/Developer/Jasonmilk/helix-mind
cargo test --workspace

# Anaphase
cd /Users/jason/Developer/Jasonmilk/anaphase-helix
cargo test --lib
cargo test --test mind_integration
python3 ci/check_line_budget.py --root .
```

本轮实测（2026-12-21）：

- Helix-Mind `cargo test --workspace`：通过
- Anaphase `cargo test --lib`：355 passed
- Anaphase `cargo test --test mind_integration`：19 passed
- Anaphase line budget：PASS
- Anaphase `cargo test --all-targets` 在 1500s 超时（已输出测试为止无 FAILED；未把它写成“全绿”）

## 尚未完成（不得当作已完成）

- **Cellrix/Anaphase 专用 UI 组件**：已通过既有 TextMessageContent 聊天流内联显示 `proof_chain`（Anaphase 执行后，标注 `admitted=false`），另有静态 HTML 预览；尚无独立 proof widget。
- [已补] 签名 Admission RPC：`L2AdmitDerivation`（verifier 签名、重验证书、持久化）；core `admit_signed` 已由 API 使用。
- [已补] withdraw 事件签名：WithdrawSigned / withdraw_signed，绑定 edge cid+reason+verifier 元数据。
- 真实 LLM 对话全链路的端到端验收。

## 用户验收建议

1. 打开 `docs/ui/l2-proof-chain.html`，确认主行（name/alias/formula）与折叠细节、`admitted=false` 语义。
2. 跑上述命令，确认测试与预算。
3. 若要验收“可引用”：验 `L2ClaimList` 默认仅 Citable、`L2ClaimGet` 返回 source_ids；验 `L2VerifyDerivation` green 仍不写相态。
4. 若要验收“可信署名”：看 `admit_signed`/`AdmitSigned` 测试（伪造签名红、验证通过才 Crystal）。
5. 产品 UI 内联显示已通（existing text stream）；如要独立 proof 卡/展开面板，仍需后续 UI 工作。
