# SD-01 第 3 单验收 · 撤除 Tuck gate 认证临时 opt-out（2026-12-30）

- **日期**：2026-12-30
- **执行 owner**：db-agent（实现）；lead（独立验收、修正、合入、本报告）
- **状态**：`ACCEPTED_AND_MERGED` —— opt-out 已撤除并合入 `Tuck rs@7cf8942`；**未部署、未做 live/真实凭据端到端验证**
- **批准依据**：Accountable 批准 C 案 + **B 变体迁移顺序**（不需要 opt-out）；[SD-01 实现验收报告](sd01-implementation-acceptance-2026-12-30.md) §4 后续 1；批准契约 §3.1.4 的移除节点。
- **基线**：`Tuck rs@427e0a1`（干净）
- **交付**：db-agent commit `23e440a`（11 个文件）+ lead 修正 commit `7cf8942`；**fast-forward 合入 `Tuck rs@7cf8942`**；worktree `.sd01-remove-opt-out` 已移除，分支 `db-agent/sd01-remove-opt-out` 保留。
- **交付 commit（helix-mind）**：`rs@31d730d`（本报告 + 4 份 `.txt` 证据 + SD 总账/决策报告后续状态更新）；其后仅一个回填本行的元数据提交。
- **未 push**；未动 `anaphase-helix rs@325246f`。

---

## 1. 本单完成内容

**撤除（按交接单）**

- 配置层：删除 `gateway.gate_auth_enforce`、`gateway.gate_auth_opt_out_sunset` 字段及默认值/注释；删除环境变量覆盖 `TUCK_GATEWAY__GATE_AUTH_ENFORCE`、`TUCK_GATEWAY__GATE_AUTH_OPT_OUT_SUNSET`；删除只为 opt-out 服务的 `gate_now_unix`；`validate_gateway_auth` 简化为无条件规则（启用 gateway 时 `gate_auth_keys` 必须非空且合法）。`not_after` 的解析/校验保留，`GatewayConfig` 恢复 `derive(Default)`。
- 运行时：删除 `GateAuthMode`、`Sunset`、`expired_logged`、`opt_out_sunset` 字段与访问器、`GateAuthConfig::compile/compile_at`、`is_enforced`、`mode_at`；`GateAuthConfig` 只剩 `keyring` + `unavailable`，提供 `default()`（空表强制）、`enforced(keyring)`、`unavailable()`。
- Handler：删除 opt-out 分支、启动到期 ERROR、每请求 WARN；`security_gate` 只有一条认证路径（503 兜底之外：Missing → 401、Invalid → 401、Authenticated → scope 绑定 → 403 或 200）。`main.rs` 用 `GateKeyring::compile` + `GateAuthConfig::enforced` 无条件装配。
- 审计：新行不再写 `opt_out_sunset` 字段，不再产生 `auth_result="opt_out"`；`GateAuditRow`/payload 同步删除该字段。
- 测试：删除 opt-out 行为测试；新增/改造负向回归：
  - `legacy_opt_out_keys_are_ignored_and_cannot_disable_auth`：旧 TOML 键被忽略；无 key 启用 gateway 仍拒绝启动。
  - `removed_opt_out_env_overrides_cannot_disable_gate_auth`：旧环境变量不生效，无 key 仍拒绝。
  - `enforced_requests_never_emit_opt_out_auth_result_or_sunset_field`：新请求只产生 missing/invalid/insufficient_scope/ok，不含 opt_out 与 old field。
  - `historical_opt_out_fixture_stays_queryable_and_new_requests_never_emit_it`：旧式 `auth_result=opt_out` 行仍可查、仍计入 `/v1/stats`；新请求不产生。
- 文档：README 中英、`config.example.toml` 删除 opt-out 说明与字段；写明始终强制、无服务端/请求级开关；旧配置残留键按未知键忽略，应删除；历史 opt-out 行仍兼容。

**保留并复核**

- 401/403/503/200 的判定顺序与失败语义未变；503 `gate_auth_unavailable` 兜底保留。
- 密钥表、SHA-256 只存哈希、常数时间比较、未知 key 的固定成本伪比较、`scope` 绑定（空 scope 仅单 allowed）、`not_after`/`revoked`、统一 `invalid_token` 细因仅审计、`observe_only` 仅策略层均未变。
- `token.rs` 未改；`token::verify` 的 `iss` 问题仍另行登记为 SD-04（后续已由 SD-04 小单关闭，见 [SD-04 验收报告](sd04-jwt-issuer-acceptance-2026-12-30.md)）。

---

## 2. 独立验收读数（lead）

### 2.1 全量自证

命令：在交付 worktree（最终树）运行 `CARGO_NET_OFFLINE=true bash tools/verify.sh`。

- **exit 0**，`TUCK-VERIFY: 全绿`；workspace tests **17 个测试组绿**；K24 **4 个 crate** 各自 `--all-features` 编译通过；`tuck --features gateway` 通过；clippy 存量警告 **3 条**，无新增。
- 原始日志：[tuck-step3-lead-verify.txt](assets/sd01-opt-out-removal-2026-12-30/tuck-step3-lead-verify.txt)。
- `verify.sh` 写入的 gitignored `ledger/hits-2026.jsonl` 已复制到 `/tmp` 并从 worktree 清理，未提交。

### 2.2 定向测试与构建

| 命令 | 结果 | Exit |
|---|---|---|
| `cargo test -p tuck-core --all-features` | 322 passed（另 3 + 11 passed；8 ignored） | 0 |
| `cargo test -p tuck-gateway --all-features --test security_gate_test` | 19 passed, 0 failed | 0 |
| `cargo test -p tuck-gateway --all-features --test gate_auth_test` | 14 passed, 0 failed | 0 |
| `cargo test -p tuck-gateway --all-features --test audit_query` | 7 passed, 0 failed | 0 |
| `cargo test -p tuck-gateway --no-default-features --test gate_auth_test` | 14 passed, 0 failed | 0 |
| `cargo build -p tuck-gateway --no-default-features` | Finished | 0 |
| `cargo build -p tuck-gateway --features access` | Finished | 0 |

- 定向日志：[tuck-step3-lead-focused-tests.txt](assets/sd01-opt-out-removal-2026-12-30/tuck-step3-lead-focused-tests.txt)；两次构建：[build-no-default.txt](assets/sd01-opt-out-removal-2026-12-30/build-no-default.txt)、[build-access.txt](assets/sd01-opt-out-removal-2026-12-30/build-access.txt)（在合入后的 Tuck 主树复跑）。
- **历史兼容测试**：`audit_query` 的 `historical_opt_out_fixture_stays_queryable_and_new_requests_never_emit_it` 通过——旧式 opt-out 行仍可由 `/v1/audit` 查回并计入 `gate_auth_results.opt_out`，两个新请求分别产生 missing / ok，均不含 `opt_out` 或 `opt_out_sunset`。

### 2.3 残留引用检查

- 生产代码（`crates/*/src` 的非测试部分）与 `config.example.toml`：`gate_auth_enforce`、`gate_auth_opt_out_sunset`、`TUCK_GATEWAY__GATE_AUTH_*`、`GATE_AUTH_OPT_OUT`、`GateAuthMode::OptOut` **无匹配**。
- 仍有匹配的只是测试代码中的历史 fixture 字面量（`crates/tuck-core/src/config.rs` 测试模块、`crates/tuck-gateway/tests/security_gate_test.rs`）以及审计兼容测试里的旧 `opt_out` 数据——为避免 grep 误报而改写的运行时拼接已由 lead 恢复为清晰字面量（见 §3）。

---

## 3. Lead 修正（`7cf8942`）

在验收中发现两处需要修正（仅文档与测试可读性，**未改运行时代码/判定逻辑**）：

1. 三份文档（`README.md`、`README.zh-CN.md`、`config.example.toml`）原写“从 `427e0a1` 之前版本升级时应删除旧 opt-out 字段”；方向错误——opt-out 是在 `427e0a1` 那版才加入的，之前版本没有这两个字段。改为按配置内容表述：“如果配置里仍残留已撤除的 opt-out 字段，请删除；它们会按未知键忽略，不会改变行为。”
2. db-agent 为了让 grep 清零，在测试里用 `concat!` / `join("_")` 在运行时拼旧字段名与环境变量名；这降低了测试可读性且没有必要。Lead 改回字面量并注明是历史配置/fixture；grep 的结论改为“生产代码与示例配置零残留，测试 fixture 保留历史字面量”。同时补上 `gate_auth_test.rs` 与 `security_gate_test.rs` 的文件尾换行。

修正后：`cargo test` 定向读数与 `verify.sh` 均重新通过（见 §2）。

---

## 4. 未验证 / 限制 / 后续

- **未验证**：live 服务/端口/数据库、真实凭据、部署与端到端 Anaphase 联调；clean build、bench、release；启动日志订阅抓包（无 `not_after` 的启动 WARN 代码路径仍保留）。
- **SD-04 已关闭**：`token::verify` 的 `iss` 校验由 SD-04 小单补齐并合入 `Tuck rs@b2389ce`（见 [SD-04 验收报告](sd04-jwt-issuer-acceptance-2026-12-30.md)）；本单未修改 `token.rs`。
- **审计 schema 历史说明**：新行不再写 `opt_out_sunset`，旧行保留；契约 §4.1 的 `opt_out_sunset`/`opt_out` 现只作为历史兼容口径（决策报告已加后续附注）。
- **没有部署动作**：本单是代码收口；部署/首次启用由 Accountable/运维另行决定，B 变体迁移顺序仍要求 Anaphase 先带凭据。
- **未 push**：合并仅在本地 `Tuck rs`；远端未更新。

## 5. 证据清单

- [tuck-step3-lead-verify.txt](assets/sd01-opt-out-removal-2026-12-30/tuck-step3-lead-verify.txt)
- [tuck-step3-lead-focused-tests.txt](assets/sd01-opt-out-removal-2026-12-30/tuck-step3-lead-focused-tests.txt)
- [build-no-default.txt](assets/sd01-opt-out-removal-2026-12-30/build-no-default.txt)
- [build-access.txt](assets/sd01-opt-out-removal-2026-12-30/build-access.txt)
