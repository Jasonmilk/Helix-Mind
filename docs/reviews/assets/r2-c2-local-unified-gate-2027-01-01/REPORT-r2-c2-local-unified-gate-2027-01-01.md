# REPORT · R2-C2 本地收口：Tuck 单链单写者 + Foundation 唯一 Tuck 门（2027-01-01）

- **执行**：db-agent（shared task-3，已 claim）。
- **交付状态**：实现与本地证据已完成，**待 lead 独立验收、分仓提交**；本报告**不签完整 3b**、不签默认切换、不签旧内核归档。
- **写范围**：仅 `Tuck`（基线 `30a3a24`）与 `anaphase-helix`（基线 `6c997f0`）。其余四仓（FlowModus `94d5f22`、helix-tentacle `7c94999`、Cellrix `c970462`、helix-mind `462ee4f`）只读且保持 clean。未 commit / push / merge。
- **基线核对**：开工时六仓 clean 且与各自 `origin/rs` 同步；Tuck/anaphase 无 ADR-0009/0060 残留、无预标 Active 文件。仓外归档 WIP（`assets/r2-c2-self-delegated-wip-2027-01-01/`）未复用。
- **环境**：仅本地回环；未调用真实免费 API、真实模型、真实凭据或真实记忆；未跑 1377s `ci/check_guards.py`、全量 `cargo test --all-targets`、无关 Cellrix。
- **报告路径**：本文件。**原始证据**：[db-evidence](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence)。
- **ADR**：[Tuck ADR-0009](/Users/jason/Developer/Jasonmilk/Tuck/docs/decisions/ADR-0009-audit-chain-single-writer.md) 与 [Anaphase ADR-0060](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0060-foundation-tuck-gate-single-authority.md) 均为 **Draft**；lead 验收后再转 Active。

## 1. 结果摘要

| 项 | 结果 |
|---|---|
| Tuck D1 单链单写者 | `serve_gateway` 单次 `open_chain`，chat/gate 共享同一 `Arc<Mutex<AuditChain>>`；真实 Tuck 并发 chat+gate 2 条测试通过（72 行 / seq 0..71；anchor 47 行 / 23 anchor，seq 0..46） |
| Tuck R1 回归 | `upstream_error_audit` 11、`governance_test` 8、`audit_query` 7、`tuck-gateway --lib` 57、`security_gate_test` 19、`gate_auth_test` 14，全通过 |
| Anaphase D2 唯一门 | Foundation 移除本地 `HttpSafetyAudit`/`SafetyAdapter` 前置；HITL 保留且在前；仅 Tuck `Pass`（`observe_only=false`）permit；无 gate/observed/hard_override/reject/hitl_required/401/403/503/坏响应全阻断 |
| Anaphase 测试 | C2 矩阵 **17 passed / 3 ignored**；真实本地栈（真实 Tuck + Tentacle + Anaphase）**3 passed**；legacy safety-gate/security 单测 **4 + 4 passed** |
| B17 共享链 + anchor | `/v1/health.governance.state = "governed"`；探针 gate 行写入同一链；`--verify-chain` / `--verify-anchors` 通过（chain_rows=3、anchors_verified=1） |
| 副作用前后读数 | 阻断场景 Tentacle `0 -> 0`；成功真实工具链 `local_audit_requests=0->0`、`tentacle_execs=0->1`、`tuck_chain_rows=0->1`、`gate_rows_for_period=1` |
| 行预算 / 静态 | `check_line_budget.py` **PASS**；两仓 `git diff --check` exit 0；新 Tuck 测试 `rustfmt --check` exit 0；ADR 引用 511 处全可解析 |
| 敏感扫描 | 见 [sensitive-scan.txt](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/sensitive-scan.txt)：**0 命中**（证据日志/链/本报告） |
| 仓库卫生 | 仅 Tuck/anaphase 有改动；其他四仓 clean；测试临时目录与测试子进程已清理 |

## 2. 两仓 diff 列表（分开）

### 2.1 Tuck（基线 `30a3a24`）

`git diff --stat`：`crates/tuck-gateway/src/state.rs` +10；`crates/tuck/src/main.rs` +19/-16（2 files, 19 insertions, 16 deletions）。未跟踪（新建）2 项。

- [crates/tuck-gateway/src/state.rs](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/state.rs#L180) `M`：新增 `with_chain_shared(Arc<Mutex<AuditChain>>)`；保留 `with_chain` 兼容包装。
- [crates/tuck/src/main.rs](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/src/main.rs#L236-L248) `M`：`serve_gateway` 只调用一次 `open_chain(&gw)`，包装为一个 `Arc<Mutex<AuditChain>>`，chat 用 `with_chain_shared`，同一 Arc clone 传给 gate（[main.rs](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/src/main.rs#L278-L314)）；去掉 gate 侧第二次 `AuditChain::open`。`audit_path` 为空 = 无链语义与 anchor 行为保持。
- [crates/tuck/tests/audit_single_writer.rs](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/tests/audit_single_writer.rs) 新文件（451 行）：真实 `tuck` 进程并发 chat+gate、链行数/`seq`/验链/ anchor 测试；[并发测试 L443](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/tests/audit_single_writer.rs#L443)、[anchor 测试 L449](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/tests/audit_single_writer.rs#L449)。
- [docs/decisions/ADR-0009-audit-chain-single-writer.md](/Users/jason/Developer/Jasonmilk/Tuck/docs/decisions/ADR-0009-audit-chain-single-writer.md) 新文件（45 行），状态 **Draft**。
- 不改：`AuditRecord` 顶层/冻结字段、`tuck-audit` 链层、`record()`/`append_gate_audit` payload 形状、HTTP 端点/响应/鉴权、`probe_gate_decision` 语义；不新增队列/actor/第二账本/跨进程锁/重试。单写者保证是进程内边界（见 ADR-0009）。

### 2.2 Anaphase-helix（基线 `6c997f0`）

`git diff --stat`：9 files, +750/-56；未跟踪（新建）1 项。

- [src/runtime/control.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/runtime/control.rs#L21-L26) `M`：`ControlChain` 移除 `safety: Arc<dyn SafetyAdapter>`；注释明确 Tuck gate 是 Foundation 唯一策略/审计门。
- [src/foundation_entry.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/foundation_entry.rs#L344-L352) `M`：不再构造/传入 `HttpSafetyAudit`。
- [src/run_cycle/safety_gate.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate.rs#L127-L177) `M`：新增 `admit_hitl_only`（HITL-only，`audit: None`，保留四值闭集与失败关闭）；旧 `admit_detailed` 未改。
- [src/security.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/security.rs#L144-L158) `M`：新增 `permits_as_sole_gate()`（仅 `Pass`）与 `blocked_reason_as_sole_gate()`（`Observed` → `gate_observed_not_enforcement`；`HardOverride` → `gate_hard_override_not_permitted`；其余复用 `blocked_reason()`，保留 `Reject` 规则文本）；旧 `permits()` 未改。
- [src/runtime/main_path.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/runtime/main_path.rs#L170-L217) `M`：Foundation 步骤改为 HITL-only 准入、`safety_checked.audit_outcome = Some("moved_to_tuck_gate")`、严格 permit/阻断；`gate=None` 对所有工具阻断并 journal `presence=gate=none`/`verdict=gate_none`/`permits=false`，原因 `no_security_gate: no Tuck security gate installed for Foundation C2`。
- [tests/foundation_main_path.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs) `M`：适配旧 Foundation 测试；新增 C2 负向/边界矩阵、真实本地工具链测试、B17 共享链+anchor 测试；副作用前后读数输出。
- [ci/pits.toml](/Users/jason/Developer/Jasonmilk/anaphase-helix/ci/pits.toml) `M`：登记 `R2-C2` pit（recorded 2027-01-01）。
- [ci/baseline.toml](/Users/jason/Developer/Jasonmilk/anaphase-helix/ci/baseline.toml) `M`：最小行预算登记（见 §6）；未手改 `ci/ratchet.gen.toml`。
- [docs/decisions/README.md](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/README.md) `M`：索引新增 0060 行（Draft）。
- [docs/decisions/ADR-0060-foundation-tuck-gate-single-authority.md](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0060-foundation-tuck-gate-single-authority.md) 新文件（127 行），状态 **Draft**。

## 3. 实际命令与退出码

所有最终日志均在 [db-evidence](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence)。`PATH` 使用 `$HOME/.cargo/bin` 与 stable toolchain。

| # | 命令（工作目录） | 退出码 | 结果 / 日志 |
|---|---|---|---|
| 1 | `cargo build -p tuck --bin tuck --features gateway,access,audit_chain,anchor`（Tuck） | 0 | 构建成功；[static-checks.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/static-checks.log) |
| 2 | `TUCK_R2_EVIDENCE_DIR=<db-evidence> cargo test -p tuck --features gateway,access,audit_chain,anchor --test audit_single_writer -- --nocapture --test-threads=1`（Tuck） | 0 | **2 passed**；[tuck-r2-d1-test.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/tuck-r2-d1-test.log) |
| 3 | `cargo test -p tuck-gateway --all-features --test upstream_error_audit`（Tuck） | 0 | **11 passed**；[tuck-r1-regressions.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/tuck-r1-regressions.log) |
| 4 | `cargo test -p tuck-gateway --all-features --test governance_test --test audit_query`（Tuck） | 0 | **8 + 7 passed**（含 `/v1/audit`、`/v1/stats`）；[tuck-r1-regressions.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/tuck-r1-regressions.log) |
| 5 | `cargo test -p tuck-gateway --all-features --lib`（Tuck） | 0 | **57 passed**；[tuck-r1-regressions.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/tuck-r1-regressions.log) |
| 6 | `cargo test -p tuck-gateway --all-features --test security_gate_test --test gate_auth_test`（Tuck） | 0 | **19 + 14 passed**（401/403/200、审计行不含密钥）；[tuck-gate-integration.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/tuck-gate-integration.log) |
| 7 | `env -u ANAPHASE_* -u HELIX_TUCK_CONFIG -u TUCK_HOME -u *_PROXY cargo test --test foundation_main_path -- --nocapture --test-threads=1`（anaphase-helix） | 0 | **17 passed / 3 ignored**；[anaphase-r2-c2-final-cleanenv.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/anaphase-r2-c2-final-cleanenv.log) |
| 8 | 同上 `-- --ignored --nocapture --test-threads=1`（anaphase-helix） | 0 | **3 passed**（旧 real E2E + 新真实工具链 + B17）；[anaphase-r2-c2-final-cleanenv.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/anaphase-r2-c2-final-cleanenv.log) |
| 9 | `cargo test --lib safety_gate`；`cargo test --lib security::tests`（anaphase-helix） | 0 / 0 | **4 passed / 4 passed**（legacy `admit_detailed` 与 `permits()` 未回归）；[anaphase-r2-c2-legacy-lib.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/anaphase-r2-c2-legacy-lib.log) |
| 10 | `python3 ci/check_line_budget.py --root .`（anaphase-helix） | 0 | **PASS**（444 long lines 为既有 advisory）；[static-checks.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/static-checks.log) |
| 11 | `python3 ci/check_adr_refs.py`（anaphase-helix） | 0 | 511 处引用全可解析（本仓 364 / 带仓名 147 / 裸跨仓 0 / 悬空 0）；[static-checks.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/static-checks.log) |
| 12 | `git -C Tuck diff --check`；`git -C anaphase-helix diff --check` | 0 / 0 | clean；[static-checks.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/static-checks.log) |
| 13 | `rustfmt --edition 2021 --check crates/tuck/tests/audit_single_writer.rs`（Tuck） | 0 | clean；[static-checks.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/static-checks.log) |

干净环境变量（#7/#8 实际清除）：`ANAPHASE_RUNTIME`、`ANAPHASE_SAFETY_AUDIT_URL`、`ANAPHASE_SECURITY_GATE_URL`、`ANAPHASE_SECURITY_GATE_TOKEN`、`ANAPHASE_TUCK_CONFIG`、`ANAPHASE_TENTACLE_CALLER_KEY`、`ANAPHASE_TENTACLE_CALLER_KEY_FILE`、`ANAPHASE_CAP_HTTP_ALLOW_UNAUTHENTICATED`、`ANAPHASE_CAP_HTTP_BIND`、`HELIX_TUCK_CONFIG`、`TUCK_HOME`、`HTTP_PROXY`、`HTTPS_PROXY`、`ALL_PROXY`（及小写变体）。真实栈测试不再继承 ambient 环境。

**未运行**：`ci/check_guards.py`（约 1377s）、全量 `cargo test --all-targets`、Cellrix 全量；按卡仅跑受影响专项与必要构建。

## 4. Tuck D1 证据（单链单写者）

### 4.1 实现

- [main.rs L236-L248](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/src/main.rs#L236-L248)：`shared_chain = None`；`audit_path` 非空时只 `open_chain(&gw)?` 一次，构造 `Arc<Mutex<AuditChain>>`；`state.with_chain_shared(shared.clone())`；同一 Arc 存回 `shared_chain`。
- [main.rs L278-L314](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/src/main.rs#L278-L314)：`let gate_chain = shared_chain;` 传给 `mount_security_gate_with`（access / non-access 两个 cfg 分支）；不再有 gate 侧 `AuditChain::open`。
- [state.rs L180](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/state.rs#L180)：`with_chain_shared`；原 `with_chain` 保留。
- anchor：`open_chain` 返回的 anchor-enabled 链实例被共享；没有 anchor 时 chat/gate 也不产生 anchor 行。

### 4.2 并发 chat + gate 结果（真实 Tuck 进程）

日志：[tuck-r2-d1-test.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/tuck-r2-d1-test.log)；链文件：[audit-shared-chain-concurrent.jsonl](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/audit-shared-chain-concurrent.jsonl)、[audit-shared-chain-anchor.jsonl](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/audit-shared-chain-anchor.jsonl)。

| 场景 | 总行数 | payload | chat request | chat response | gate | anchor | seq | 验证 |
|---|---:|---:|---:|---:|---:|---:|---|---|
| 并发 24 chat + 24 gate（无 anchor） | **72** | 72 | 24 | 24 | 24 | 0 | **0..71 连续唯一** | 库 `tuck_audit::verify_chain` ok；CLI `tuck --verify-chain` ok；无丢失/重复 |
| 并发 8 chat + 8 gate（anchor_every=1） | **47** | 24 | 8 | 8 | 8 | **23** | **0..46 连续唯一** | 库 `tuck_audit::verify_chain` ok；CLI `--verify-chain` ok；CLI `--verify-anchors` ok（anchors=23） |

期望总行数 = chat 2 行/次（request+response）+ gate 1 行/次 + anchor 行；两条测试均逐项断言。`--verify-anchors` 用 `tuck --init` 在临时 `TUCK_HOME` 生成的临时 anchor key，非真实凭据。

### 4.3 R1 与 gate/audit 回归

- `upstream_error_audit` **11 passed**（R1 上游失败审计 11 条保持）。
- `governance_test` **8 passed**；`audit_query` **7 passed**（`/v1/audit` 查询与 gate auth `/v1/stats` 用例在 `gate_auth_stats_tests` 中）。
- `tuck-gateway --lib` **57 passed**。
- `security_gate_test` **19 passed**：含 `missing_or_non_bearer_credential_is_401_auth_missing_before_table`、`bad_bearer_credentials_return_identical_401_and_audit_reason`、`scope_outside_allowed_or_ambiguous_empty_is_403`、`valid_credential_with_allowed_scope_and_allow_rule_passes`、`every_verdict_leaves_a_row_in_the_audit_chain`、`audit_rows_have_all_fields_and_never_contain_secrets` 等。
- `gate_auth_test` **14 passed**：认证配置/验证/bind scope 等。
- 未改 `probe_gate_decision` 的“任一有效 verdict 即认证成功”语义；B17 用真实共享链 + anchor 验证（见 §5.4）。

### 4.4 链内容

链只含 audit payload：chat 行有 `api_key_id="system"`、gate 行有 `key_id="anaphase-e2e"`、`auth_result="ok"` 等标识；没有请求/响应原文、Authorization 头、URL、真实/合成凭据值、anchor 私钥。完整扫描见 [sensitive-scan.txt](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/sensitive-scan.txt)。

## 5. Anaphase D2 证据（Foundation 唯一 Tuck gate）

### 5.1 实现与判定

- **单一门**：`ControlChain` 无 `safety` 字段；`foundation_entry.rs` 不再构造 `HttpSafetyAudit`；Foundation 步骤先调用 `admit_hitl_only`（只做 HITL），再调用 Tuck `/v1/security/gate`，非 permit 在 `kernel.start_step`/Tentacle 前阻断。
- **HITL 顺序与闭集**：`admit_hitl_only`（[safety_gate.rs L127](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/run_cycle/safety_gate.rs#L127)）保留 `AllowedOnce`/`Rejected`/`Cancelled`/`Unavailable`；只有 `AllowedOnce` 继续，其余阻断且不调用 Tuck gate、不执行 Tentacle。Tuck pass 不能覆盖 HITL 拒绝。
- **严格 permit**（[security.rs L144-L158](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/security.rs#L144-L158)）：仅 `GateVerdict::Pass` 放行；`Observed` → `gate_observed_not_enforcement: <reason>`；`HardOverride` → `gate_hard_override_not_permitted`；`Reject`/`HitlRequired`/`AuthFailure`/`GateUnavailable` 复用既有具名 `blocked_reason()`（`Reject` 保留 Tuck 的 `gate=installed; effect=Deny rule=... observe_only=false` 全文）。旧 `permits()` 与 `admit_detailed` 不改。
- **无 gate**：`control.gate=None` 时对低风险也阻断；不回落本地 audit、不构造常量 allow/Noop。
- **journal**：`safety_checked` 保留 `high_risk`/`hitl_outcome`/`cleared`/拒绝原因；`audit_outcome` 固定 `moved_to_tuck_gate`；`security_gate_checked` 保留 `presence`/`verdict`/`permits`/`reason`。`Reject` 原因不丢规则 id。
- **策略配置**：沿用 Tuck 现有 access 表；真实工具链测试配置为 `access_observe_only = false`、规则 `allow-numbers-anaphase`（scope `anaphase`、tool `numbers`）、其余默认拒绝；`up` 不生成 access 配置（未改）。门在 observe_only 或缺失/非法 access 时由既有 Tuck 语义返回 `Observed`/`gate=none`/错误，Foundation 严格 permit 一律阻断。

### 5.2 负向/边界矩阵（本地 mock，干净环境最终日志）

日志：[anaphase-r2-c2-final-cleanenv.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/anaphase-r2-c2-final-cleanenv.log)（含每条 `gate_calls=before->after` / `tentacle_calls=before->after` 读数）。测试文件：[foundation_main_path.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs)。

| 测试（行号） | 场景 | gate 调用 | Tentacle 调用 | 实际失败原因 / 断言 |
|---|---|---:|---:|---|
| [hitl_rejected_blocks_before_tuck_gate](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1505) | HITL 拒绝（高风险） | 0→0 | 0→0 | `blocked: hitl_rejected: a human refused`；safety `hitl_outcome=rejected`、`audit_outcome=moved_to_tuck_gate` |
| [hitl_unavailable_blocks_before_tuck_gate](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1517) | HITL 无通道 | 0→0 | 0→0 | `blocked: hitl_unavailable: no channel could answer`；不请求 Tuck gate |
| [tuck_reject_reason_preserves_rule_id](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1527) | Tuck reject | 0→1 | 0→0 | `blocked: gate_reject: gate=installed; effect=Deny rule=deny-numbers observe_only=false`；journal reason 含 `rule=deny-numbers` |
| [tuck_gate_hitl_required_blocks](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1540) | Tuck `hitl_required` | 0→1 | 0→0 | `blocked: gate_hitl_required: mock hitl required` |
| [gate_observed_not_permission_blocks](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1550) | 纯方法单测 | — | — | `Observed.permits_as_sole_gate()==false`、`HardOverride` false、`Pass` true；legacy `permits()` 仍为 true |
| [gate_observe_only_true_blocks](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1565) | `decision=pass` + `observe_only=true` | 0→1 | 0→0 | `blocked: gate_observed_not_enforcement: pass|Allow|mock observe-only pass` |
| [hard_override_not_accepted_in_c2](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1575) | `HardOverride` | 0→1 | 0→0 | `blocked: gate_hard_override_not_permitted` |
| [no_gate_blocks_even_low_risk](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1585) | 无 gate（低风险 `numbers`） | 0→0 | 0→0 | `blocked: no_security_gate: no Tuck security gate installed for Foundation C2`；journal `presence=gate=none`、`verdict=gate_none`、`permits=false` |
| [tuck_gate_401_403_blocks](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1598) | 401 / 403 | 0→1（各） | 0→0 | `gate_auth_failed: missing or bad credential`；`gate_insufficient_scope: caller lacks scope` |
| [tuck_gate_unavailable_blocks](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1613) | 503 | 0→1 | 0→0 | `blocked: gate_unavailable: security gate returned HTTP 503` |
| [tuck_gate_malformed_response_blocks](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1623) | 非 JSON 2xx 响应 | 0→1 | 0→0 | `blocked: gate_unavailable: security gate response is not parseable: ...` |
| [safety_audit_url_unset_or_set_cannot_permit_foundation_tool](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1633) | env 设置/缺失 × Tuck reject/pass | — | 断言 | env 指向本地 allow 审计：Tuck reject 阻断、Tentacle 不变、`audit_requests==0`；Tuck pass 才执行且 `audit_requests==0`；env unset + Tuck reject 仍阻断 |

`assert_blocked_before_tentacle`（[L1487](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1487)）要求 `JobStatus::Failed`、`tentacle_after == tentacle_before`、journal 含 `step_blocked` 且**无** `step_started`/`step_finished`；所有负向用例均通过。

### 5.3 成功/真实本地栈证据

- [foundation_local_tuck_tentacle_toolchain_requires_hitl_and_gate_pass](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L2034)：真实 Tuck gate（`access_observe_only=false` 的临时配置）、真实 Tentacle（`helix-tentacle/target/debug/tentacle`）、真实 Anaphase（`CARGO_BIN_EXE_anaphase --runtime foundation`），Mind/LLM/FlowModus 为本地回环夹具；`numbers` 工具，HITL 通过 + Tuck allow 才执行。最终日志原文读数：

  `REAL C2 toolchain: local_audit_requests=0->0 tentacle_execs=0->1 tuck_chain_rows=0->1 gate_rows_for_period=1 verify_ok=true`

  断言：日志中 `execute tool=numbers` 前 0 后 1；本地 safety-audit 请求前 0 后 0；Tuck 链前 0 后 1，且期间恰有 1 条 `source=security_gate`、`job_id=period_id`、`decision=pass`、`tool=numbers` 的行；journal 中 `safety_checked` 为 `high_risk=false`、`hitl_outcome=allowed_once`、`cleared=true`、`audit_outcome=moved_to_tuck_gate`，`security_gate_checked` 为 `verdict=pass`、`permits=true`，并有 `step_finished`/`job_completed`；`tuck --verify-chain` 通过；日志/配置/链无 secret、无 `Bearer `。
- 既有 [foundation_http_chat_real_tentacle_caller_key_and_real_tuck_gate](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L1866) 保持通过（同一真实三进程栈，含缺失 key/Tuck 行数不变等回归）。
- 旧 `foundation_main_path` 成功/续轮/身份/审批断言也已适配 C2 并通过（矩阵 17 passed）。

### 5.4 B17 探针（共享链 + anchor，语义未改）

[b17_probe_remains_governed_with_shared_chain](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_main_path.rs#L2192)：`tuck --init` 生成临时 anchor key；真实 Tuck 配置 `audit_anchor_every=1`、`access_observe_only=false`、`audit_path` 同一链；真实 Anaphase 启动；`GET /v1/health` 的 `governance.state` 为 `governed`。最终日志原文：

`B17 shared-chain anchor: governance_state="governed" chain_rows=3 anchors_verified=1 verify_ok=true`

测试同时断言：共享链中存在 `job_id=b17-governance-capability-probe` + `source=security_gate` 的探针行；`tuck --verify-chain` 成功；`tuck --verify-anchors --anchor-pubkey <temp>` 成功且 `anchors=1`。探针判据仍为“认证 POST + 同一 `audit_path` 实际增长”，`probe_gate_decision` 未改。

### 5.5 legacy 语义保持

- `cargo test --lib safety_gate` **4 passed**（`admit_detailed` 的 HITL + 安全审计旧语义、`an_unavailable_audit_is_a_failure_not_a_success` 等）。
- `cargo test --lib security::tests` **4 passed**（`verdict_permission_semantics`、`hard_override_is_not_folded_into_pass_at_the_verdict_level` 等；旧 `permits()` 未改）。
- `Tuck` 侧未改 `AuditRecord`/gate HTTP/认证；`admit_detailed`/`SafetyAdapter`/`HttpSafetyAudit` 类型保留供 legacy，仅 Foundation 不再构造/调用。

## 6. 行预算、静态门与清理

### 6.1 行预算（Anaphase）

命令：`python3 ci/check_line_budget.py --root .` → **PASS**，exit 0；日志 [static-checks.log](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/static-checks.log)。444 条 >120 字符为 advisory（既有）。

最小登记（先登记 pit，后登记窗口；未手改 `ci/ratchet.gen.toml`）：

- [ci/pits.toml](/Users/jason/Developer/Jasonmilk/anaphase-helix/ci/pits.toml)：新增 `[[pit]] id="R2-C2" recorded="2027-01-01"`，说明 Foundation 单一 Tuck 门/严格 permit/HITL-only 与行预算登记，不把本卡描述为独立无关缺陷。
- [ci/baseline.toml](/Users/jason/Developer/Jasonmilk/anaphase-helix/ci/baseline.toml)：
  - `src/security.rs`：`split_window` allowance `22 -> 33`（fix cap 47 已是 68 行基线的上限；新增严格 permit helpers 使 137 -> 148，+11）。
  - `src/run_cycle/safety_gate.rs`：`fix_window` cap `26 -> 47`（57 行基线上限 `max(47, int(57*40%))=47`），`k_id` 增加 `R2-C2`；新增 `split_window` allowance `26`（measured 57 -> 130，+73 = 47 + 26）。
  - `src/` 目录：`split_window` allowance `3045 -> 3054`（D2 净增 +51：security +11、safety_gate +47、foundation_entry -2、control -2、main_path -3 → 直接 src/ 总 NOCL 7951；原额度上限 7942，短 9）。
- 额度恰好落在新上限：`68+47+33=148`、`57+47+26=130`、`4792+3054+105=7951`。

### 6.2 diff / 格式 / 新文件

- `git -C Tuck diff --check` → exit 0；`git -C anaphase-helix diff --check` → exit 0。
- 新 Tuck 测试 `audit_single_writer.rs` 已 `rustfmt --edition 2021`，`rustfmt --check` exit 0。
- **未做无关全量 rustfmt**：Tuck 两个既有生产文件存在 27 处既有格式漂移（`rustfmt --check` 会报告既有 import 排序/缩进差异），本次未整文件重排；Anaphase 既有文件也未批量格式化。
- Anaphase 未新增 `src/` 文件，因此无需新 `[[seed]]`；Tuck 新测试文件不参与 Anaphase 行预算。`ci/ratchet.gen.toml` 未被手改（最终 git 状态未显示其修改）。
- `python3 ci/check_adr_refs.py` → exit 0（511 处引用全部可解析）。

### 6.3 测试清理与环境

- 真实栈测试均在结束时 `kill` + `wait` Tuck/Tentacle/Anaphase 子进程并删除临时目录；Tuck D1 测试通过 `Drop` 清理。
- 收尾复核：`/tmp/anaphase-mainpath-*` 与 `/tmp/tuck-r2-*` 无残留；未发现本轮测试启动的 tuck/anaphase/tentacle 子进程残留（系统上有一个用户既有 `tentacle --grpc-port 50051` 进程，非本轮测试启动，未触碰）。
- 测试使用临时配置与临时随机端口；真实栈 Tuck 配置中的上游 API key 为临时合成值（`synthetic-api-<uuid>`），Tuck 链中不含该值；未打印密钥。
- 最终测试命令显式清除了 ambient ANAPHASE/HELIX/TUCK/代理变量（见 §3），临时 config 不进入仓库。

## 7. 敏感/密钥扫描

扫描范围：`db-evidence/` 全部日志与链文件 + 本报告（不含扫描脚本自身）；扫描脚本/规则与结果写入 [sensitive-scan.txt](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/sensitive-scan.txt)。规则覆盖：

- 原始 `Authorization` 头值、`Bearer <credential>`；
- 常见真实 API key 前缀（`sk-*`、`sk-ant-*`、`gsk_*`、`AIza*`、`ghp_*`、`xox*-*`、`AKIA*`）；
- 引号包裹的 `api_key`/`access_token`/`secret`/`password` 赋值；
- `-----BEGIN ... PRIVATE KEY-----` 私钥块；
- 测试合成凭据 sentinel（`synthetic-r2-*`/`synthetic-api-*`）与 `anaphase-e2e.<secret>` gate token 前缀。

结果：**0 命中**。Tuck 链中出现的唯一鉴权相关字段为标识符/状态（`caller.api_key_id="system"`、`key_id="anaphase-e2e"`、`auth_result="ok"`、`auth_reason=null`），不包含密钥值；详见扫描输出的链元数据检查。具体测试合成凭据值不出现在证据/报告中；报告 §6.3/§7 出现的 `synthetic-*` 仅为描述性占位符（扫描输出的 synthetic 前缀复核也显示仅本报告有 3 处占位符、证据日志与链为 0）。

## 8. 残余与未验证项

1. **完整 3b 未签**：本卡只完成 R2-C2 本地收口；真实免费 API 冒烟（≤10 次、失败计数、具名记录）必须在合入后另卡执行。本卡未调用真实模型/外网。
2. **默认 runtime / 旧内核归档未签**：只改显式 `--runtime foundation` 的工具路径；legacy runtime、`run_cycle`/`pipeline` 默认路径不改；不签默认切换或旧内核归档。
3. **真实栈覆盖边界**：真实二进制仅 Tuck/Tentacle/Anaphase（+本地 TLS/回环 mock 的 Mind/LLM/FlowModus）；未用真实 FlowModus 服务、真实模型或真实记忆。真实本地工具链仅验证 `numbers` 允许规则与默认拒绝语义。
4. **生产配置前提**：Foundation C2 要求 Tuck 配置提供 `access_observe_only=false` 且非空、默认拒绝的 access 表；`up` 按现状不生成该配置，需部署方显式提供。若缺失/空/非法/observe-only，Tuck 既有语义返回 `gate=none`/`Observed`/错误，Foundation 会 fail-closed 阻断（不是放行）；本卡未在真实长期部署实例上验证该配置流程。
5. **进程内单写者**：ADR-0009 明确保证同一进程内一个 `AuditChain`；多个 Tuck 进程共享同一 `audit_path` 仍需另行设计（跨进程锁未做，按卡禁止新增）。Tuck 已提醒 `gate_auth_key` 无 `not_after` 的既有 warning，未改。
6. **ADR 状态**：ADR-0009 与 ADR-0060 均为 Draft，需 lead 独立验收后转 Active；本报告不替代验收记录。
7. **既有格式/告警**：Tuck 生产文件既有 rustfmt 漂移未批量修；Anaphase 测试文件保留既有 `unused_mut` 告警等非阻塞告警；未跑全量 all-targets/guard/Cellrix。最终测试日志显示测试通过；证据文件时间戳/权限等不影响语义。

## 9. 结论

- Tuck D1 与 Anaphase D2 均按目标卡实现并留下本地回环证据：并发 chat/gate 单链、seq 连续、库/CLI 验链（含 anchor）；B17 governance 仍 governed；Foundation 唯一 Tuck 门严格 permit、HITL 前置、无 gate 全阻断、Tuck reject rule 保留、journal `moved_to_tuck_gate`；真实 Tuck/Tentacle/Anaphase 工具链仅执行一次且无本地安全审计调用；行预算与静态检查 PASS；证据/报告敏感扫描 0。
- **未完成/不签**：真实免费 API 冒烟、完整 3b、默认切换、旧内核归档。待 lead 分仓验收/提交并决定是否将 ADR 从 Draft 转 Active。
