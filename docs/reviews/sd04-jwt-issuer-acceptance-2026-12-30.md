# SD-04 验收 · Tuck `token::verify` 校验 `iss`（2026-12-30）

- **日期**：2026-12-30
- **执行 owner**：db-agent；**验收 / 合入 / 本报告**：lead
- **状态**：`ACCEPTED_AND_MERGED` —— issuer 校验已实现并合入 `Tuck rs@b2389ce`；**未部署、未做 live/真实凭据验证**
- **依据**：SD-01 决策报告 §4.4（选 C 时另立小单，加 `iss` 精确匹配 + 测试，不动其它 claim 语义）；安全债总账 SD-04。
- **基线**：`Tuck rs@7cf8942`（干净）；交付 commit **`b2389ce`**（2 个白名单文件）；**fast-forward 合入 `Tuck rs@b2389ce`**；worktree `.sd04-jwt-issuer` 已移除，分支 `db-agent/sd04-jwt-issuer` 保留。
- **交付 commit（helix-mind）**：`rs@dbf3378`（本报告 + 2 份 `.txt` 证据 + SD 总账/相关报告后续状态更新）；其后仅一个回填本行的元数据提交。
- **未 push**；未改 `anaphase-helix rs@325246f`。

---

## 1. 实现审阅

- `crates/tuck-gateway/src/token.rs`：
  - 新增公开具名常量 `EXPECTED_ISSUER = "tuck"`（与 `Claims.iss` 既有文档、全部既有 token 测试一致）。
  - 新增具名错误 `TokenError::WrongIssuer`，消息 `"token issuer is not this gateway"`；未复用签名/过期错误。
  - `verify` 校验顺序保持不变：HS256 算法钉死 → 常数时间签名校验 → claims 解析 → `exp` 过期判断 → 新增 `claims.iss != EXPECTED_ISSUER → WrongIssuer` → `Ok(claims)`。因此签名/过期/JSON 的错误归属与优先级不变。
  - 缺失 `iss` 仍由 `Claims` 反序列化拒绝为 `BadJson`，不会返回 `Ok`。
  - `verify(token, secret, now)` 签名未变；`issue` 行为未改；`sub`/`scope` 透传、算法钉死与常数时间签名不变。
- `crates/tuck-gateway/tests/audit_query.rs`：
  - 新增 HTTP 回归 `jwt_with_wrong_issuer_is_rejected_while_expected_issuer_succeeds`：同一 `jwt_secret`、相同 claims 仅 `iss` 不同；`iss="other"` 的 JWT 请求 `GET /v1/audit` 返回 `401 unauthorized`，`iss="tuck"` 的对照 token 返回 `200`，证明失败来自 issuer 校验。
  - 原有审计/鉴权断言未改。
- 未改动 `identity.rs`、gate 认证、审计 schema 或其它 claim 语义。

---

## 2. 独立验收读数（lead）

- `CARGO_NET_OFFLINE=true bash tools/verify.sh`：**exit 0 / `TUCK-VERIFY: 全绿`**；17 个测试组通过；K24 四个 crate 通过；`tuck --features gateway` 通过；clippy 存量警告 **3 条**，无新增。日志：[tuck-sd04-lead-verify.txt](assets/sd04-jwt-issuer-acceptance-2026-12-30/tuck-sd04-lead-verify.txt)。
- 定向复跑（日志：[tuck-sd04-lead-focused-tests.txt](assets/sd04-jwt-issuer-acceptance-2026-12-30/tuck-sd04-lead-focused-tests.txt)）：

| 命令 | 结果 | Exit |
|---|---|---|
| `cargo test -p tuck-gateway --all-features --lib` | 57 passed, 0 failed | 0 |
| `cargo test -p tuck-gateway --all-features --test audit_query` | 8 passed, 0 failed | 0 |
| `cargo test -p tuck-gateway --all-features --lib wrong_issuer` | 1 passed, 0 failed; 56 filtered out | 0 |

- 新增单测覆盖：错误 issuer → `WrongIssuer`；空 issuer → `WrongIssuer`；缺失 issuer → `BadJson`；正样本 round-trip 补断言 `iss == EXPECTED_ISSUER`。既有 expiry/wrong secret/tamper/alg pin/deterministic 测试全部保留。
- `verify.sh` 写入的 gitignored `ledger/hits-2026.jsonl` 已复制到 `/tmp` 并从 worktree 清理，未提交。
- 未跑 clean build、bench、release；未启动 live 服务或使用真实凭据。README 的测试计数按本单范围未改（已知历史陈旧项，不属于 SD-04）。

---

## 3. 结论与遗留

- **SD-04 关闭为 FIXED（代码与回归已合入；未部署验证）**；`token::verify` 现在拒绝所有非 `tuck` issuer 的 token，包括空 issuer 与缺失 issuer。
- 未发现除 `tuck` 之外的合法 issuer 证据（db-agent 检索结果与 lead 审阅一致）。
- **SD-03 仍 OPEN**；部署/首次启用与 live 端到端验证仍未做（与 SD-01 的部署验证一起另行安排）。
- **未 push**。

## 4. 证据清单

- [tuck-sd04-lead-verify.txt](assets/sd04-jwt-issuer-acceptance-2026-12-30/tuck-sd04-lead-verify.txt)
- [tuck-sd04-lead-focused-tests.txt](assets/sd04-jwt-issuer-acceptance-2026-12-30/tuck-sd04-lead-focused-tests.txt)
