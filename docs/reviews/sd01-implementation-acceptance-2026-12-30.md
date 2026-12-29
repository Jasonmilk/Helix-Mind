# SD-01 实现验收 · Anaphase 适配 + Tuck 调用方认证（2026-12-30）

> **后续状态（2026-12-30，第 3 单已验收）**：临时 opt-out 已由第 3 单撤除并合入 `Tuck rs@7cf8942`（db-agent `23e440a` + lead `7cf8942`），见 [第 3 单验收报告](sd01-opt-out-removal-acceptance-2026-12-30.md)。本报告 §4 的“后续 1”已完成；SD-04（`token::verify` 的 `iss`）随后已由单独小单关闭（`Tuck rs@b2389ce`，见 [SD-04 验收报告](sd04-jwt-issuer-acceptance-2026-12-30.md)）；live/部署验证仍未做。

- **日期**：2026-12-30
- **执行 owner**：db-agent（第 1、2 单实现）；lead（独立验收、行预算登记、合入、本报告）
- **状态**：`ACCEPTED_AND_MERGED` —— 两单代码与功能验收通过并已合入 `rs`；**未部署、未做 live/真实凭据端到端验证**
- **批准依据**：Accountable 2026-12-30 批准 **C 案**（每调用方独立高熵密钥表）与 **B 变体迁移顺序**（Anaphase 先带凭据并拆分结果 → Tuck 切默认强制）；并明确**行预算不是硬指标**，不得为凑行数写不优雅代码。
- **批准契约**：[SD-01 决策与两仓契约](sd01-tuck-auth-decision-and-contract-2026-12-30.md)（§1.5 / §2 / §3 / §4 + 三条 note）；实施单见 [第 1 单](</Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-sd01-step1-anaphase-adapter-2026-12-30.md>)、[第 2 单](</Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-sd01-step2-tuck-auth-2026-12-30.md>)。
- **交付 commit**：`helix-mind rs@44a2c0f`（本报告 + SD 总账/后续状态更新）；证据日志在后续证据补入提交中以 `.txt` 名跟踪（仓库 `.gitignore` 忽略 `*.log`）。
- **不碰**：live 服务/端口/数据库、真实凭据、私有资料、`main` 拆分、`ci144 ↔ run_cycle`、P3；未 push。

---

## 验收摘要（一屏）

| 项 | 值 |
|---|---|
| 第 1 单（Anaphase） | db-agent commit `5f5c60d`（8 个白名单文件）；lead 行预算 commit `325246f`；**fast-forward 合入 `anaphase-helix rs@325246f`** |
| 第 2 单（Tuck） | db-agent commit `c521b33`（12 个白名单文件）；lead 文档/输出修正 `427e0a1`；**fast-forward 合入 `Tuck rs@427e0a1`** |
| 主工作树 | `anaphase-helix`、`Tuck`、`helix-mind` 收尾均干净；两个临时 worktree 已移除；分支 `db-agent/sd01-anaphase-adapter`、`db-agent/sd01-tuck-auth` 保留供追溯 |
| 第 1 单独立复跑（lead） | `cargo test --lib` 366、`--test security_gate` 15、`--test tuck_gate` 3、`--test run_cycle_pipeline` 24；全部 exit 0 |
| 第 1 单合入后复核（lead，主树） | `check_line_budget.py` exit 0 / PASS；`cargo test --lib` 366、`--test security_gate` 15；均 exit 0 |
| 第 2 单独立复跑（lead） | `bash tools/verify.sh` exit 0 / `TUCK-VERIFY: 全绿`；定向测试见 §3；`--no-default-features`、`--features access` 构建 exit 0 |
| 交付范围 | 两单合计只改白名单文件；无新增依赖；未改 `helix-mind`；未动 Tuck 旧 `api_key`/JWT 认证契约（gate 除外） |
| 未验证 | live / 真实凭据 / 部署；clean build、bench、release；Anaphase 全量 `--all-targets`；Tuck opt-out 每请求 WARN 的 tracing 抓包（opt-out 已在第 3 单撤除，该项不再适用） |
| 后续 | opt-out 已按第 3 单撤除（`Tuck rs@7cf8942`）；`token::verify` 的 `iss` 缺口已由 [SD-04 验收报告](sd04-jwt-issuer-acceptance-2026-12-30.md)关闭（`Tuck rs@b2389ce`）；Anaphase `security_gate.rs` 的 bounded rewrite window 到期日 **2027-06-30** |

---

## 1. 第 1 单 · Anaphase 适配验收

**结论：通过（功能与代码均无返工项）。**

### 1.1 代码审阅要点

- `src/security.rs` 新增 `GateAuthFailureKind { Unauthenticated, InsufficientScope }`、`GateVerdict::AuthFailure`、`GateVerdict::GateUnavailable`；`permits()` 仍只放行 `Pass | HardOverride | Observed`。
- `src/adapters/security_gate.rs`：401/403 状态码先判且不解析凭据；其它非 2xx、传输错误、超时、不可解析体、未知 `decision` → `GateUnavailable`；仅显式 `hitl_required` → `HitlRequired`；可选 `ANAPHASE_SECURITY_GATE_TOKEN` 通过 Bearer 头发送，未设置不发头；Debug/错误文案脱敏。
- `src/pipeline/mod.rs`：401/403/不可用/策略拒绝/HITL 分别具名 `gate_auth_failed`、`gate_insufficient_scope`、`gate_unavailable`、`gate_reject`、`gate_hitl_required`；保留既有 blocked 前缀与账本行为。
- `src/main.rs`：只从环境读取 token，不新增配置字段、不打印凭据；README 补充环境变量说明。
- 旧测试改动已逐条检查：非 2xx/不可解析的旧断言按新契约改为 `GateUnavailable`，blocked 原因前缀改为具名形式；安全/账本断言没有被删除或弱化。

### 1.2 独立测试读数（lead，在隐藏 worktree 内）

日志：[anaphase-step1-lead-verify.txt](assets/sd01-implementation-acceptance-2026-12-30/anaphase-step1-lead-verify.txt)

| 命令 | 结果 | Exit |
|---|---|---|
| `cargo test --lib` | 366 passed, 0 failed | 0 |
| `cargo test --test security_gate` | 15 passed, 0 failed | 0 |
| `cargo test --test tuck_gate` | 3 passed, 0 failed | 0 |
| `cargo test --test run_cycle_pipeline` | 24 passed, 0 failed | 0 |

- `cargo test --all-targets --no-run`：db-agent 报告 exit 0；**lead 未独立重跑**。
- 未运行 Anaphase 全量 `cargo test --all-targets --no-fail-fast`；本报告不把它写成已验证。

### 1.3 行预算（仅观测项，验收后由 lead 登记）

- 实现后 NOCL（实测）：`src/main.rs` 1201、`src/pipeline/mod.rs` 416、`src/security.rs` 111、`src/adapters/security_gate.rs` 215。
- Lead 在 Anaphase `ci/pits.toml` 新增 pit `SD-01`（recorded `2026-12-29`，仅用于挂本次行预算增长，引用 helix-mind 的 SD-01 安全债；**不代表关闭 SD-01**）。
- Lead 更新 `ci/baseline.toml`：
  - `src/main.rs` fix cap **162→167**、`src/pipeline/mod.rs` **23→34**、`src/security.rs` **5→43**、`src/adapters/security_gate.rs` **20→47**，四条 `k_id` 均追加 `SD-01`。
  - `security_gate.rs` 的增量 105 超过仓库对 fix window 的 40% 硬上限（47），因此拆为 **47 行 fix cap + 58 行 bounded rewrite window**；rewrite window 到期日 **2027-06-30**，原因写明这是已批准的安全改造，不为行数拆分或压缩该模块。
- 结果：`python3 ci/check_line_budget.py --root .` **exit 0 / PASS**；`cargo test --test ci_line_budget` **19 passed / 0 failed**（日志：[anaphase-step1-lead-line-budget.txt](assets/sd01-implementation-acceptance-2026-12-30/anaphase-step1-lead-line-budget.txt)）。
- 合入 `rs@325246f` 后主树复核：行预算 PASS；`--lib` 366、`--test security_gate` 15。

---

## 2. 第 2 单 · Tuck 调用方认证验收

**结论：通过（功能、代码与回归通过；lead 补了一处 `--init` 输出/文档口径修正，见 §2.3）。**

### 2.1 代码审阅要点

- **密钥表**：新增 `crates/tuck-gateway/src/gate_auth.rs`，实现 `GateKey` / `GateKeyring::compile` / `verify_bearer`；配置只存小写 hex SHA-256；`<key_id>.<secret>` 解析；已知 key 用常数时间比较，未知 `key_id` 仍计算哈希并做一次伪比较；`revoked`/`not_after` 在 secret 匹配后才判定，对外统一 `401 invalid_token`，细因只进审计。
- **scope 绑定**：有效 scope 只能取自 key 的 `allowed_scopes`；空请求 scope 仅在单元素时绑定，多元素空请求和集合外请求 → `403 insufficient_scope`，不查 `AccessTable`；请求头/查询参数不能关闭认证。
- **判定顺序**：`503 → 401 → 403 → 200`；`AccessTable` Allow/Deny、`gate=none`、`observe_only` 保持 `200 + decision`；`observe_only` 只作用于策略层。`gate_auth` 模块与 gate 路由同生共死，不依赖 `policy+redact`。
- **默认/开关**：代码默认 `gate_auth_enforce = true`；启用 gateway 且强制时无 key → 启动验证失败；`enforce=false` 必须配未来 `gate_auth_opt_out_sunset`，启动 ERROR 标记、每请求 WARN、审计 `auth_result=opt_out`、`/v1/stats` `gate_auth_results` 计数；到期请求时自动恢复强制并一次性 ERROR。未见请求可控的关闭路径。
- **审计**：401/403/503/200 均写一行；新增字段齐全；401 行 `sub`/`key_id`/`effective_scope`/`decision`/`effect`/`observe_only` 为空；403 行 `sub`/`key_id` 为空（按批准契约 §4.1 表）；`decision` 只承载 200 行策略结果（按三条 note）；`requested_scope` ≤128 字节、按 UTF-8 边界截断、清洗控制字符并置标志；审计不含密钥、Bearer 串、哈希或 `Authorization` 原值。
- **旧配置/旧行**：旧审计 fixture 仍可查询并计入 `/v1/stats`；`/v1/audit` 返回不变；旧 JWT/静态 `api_key` 在 governance 端点保持原契约，在 gate 一律 401。
- **token.rs**：仅将常数时间比较改为复用 `gate_auth::constant_time_eq`；**未改 `token::verify` 的校验语义**，`iss` 缺口未在本单顺手修改。
- **旧测试**：原 4 条无头 gate 测试改写为带有效凭据，原断言（端点形状、`gate=none` 具名、`observe_only` 仅策略层、审计落行）均保留并加强；旧 `audit_query` 断言未改。

### 2.2 独立测试读数（lead）

- `CARGO_NET_OFFLINE=true bash tools/verify.sh` → **exit 0**，`TUCK-VERIFY: 全绿`；workspace tests **17 个测试组绿**；K24 **4 个 crate** 各自 `--all-features` 编译通过；`tuck --features gateway` 编译通过；clippy 存量警告 **3 条**（无新增；见日志）。
  - 原始日志：[tuck-step2-lead-verify.txt](assets/sd01-implementation-acceptance-2026-12-30/tuck-step2-lead-verify.txt)、修正后 [tuck-step2-lead-verify-after-fixup.txt](assets/sd01-implementation-acceptance-2026-12-30/tuck-step2-lead-verify-after-fixup.txt)。
  - `verify.sh` 按其设计写入 gitignored 的 `ledger/hits-2026.jsonl`；lead 已把该行复制到 `/tmp` 并从 worktree 删除，未提交任何账本/产物。
- 定向复跑（[tuck-step2-lead-focused-tests.txt](assets/sd01-implementation-acceptance-2026-12-30/tuck-step2-lead-focused-tests.txt)）：

| 命令 | 结果 | Exit |
|---|---|---|
| `cargo test -p tuck-gateway --all-features --test security_gate_test` | 20 passed, 0 failed | 0 |
| `cargo test -p tuck-gateway --all-features --test gate_auth_test` | 14 passed, 0 failed | 0 |
| `cargo test -p tuck-gateway --all-features --test audit_query` | 7 passed, 0 failed | 0 |
| `cargo test -p tuck-core --all-features` | 321 + 3 + 11 passed；0 failed；8 ignored | 0 |
| `cargo test -p tuck-gateway --no-default-features --test gate_auth_test` | 14 passed, 0 failed | 0 |
| `cargo build -p tuck-gateway --no-default-features` | Finished | 0 |
| `cargo build -p tuck-gateway --features access` | Finished | 0 |

- 未运行 clean build、bench、release；以 `CARGO_NET_OFFLINE=true` 使用既有 cargo 缓存（db-agent 报告本机 crates.io 网络不可达）。
- 未独立重跑 `cargo test --workspace --all-features` 的逐项计数；其特征由 `verify.sh` 的 workspace 步骤覆盖（exit 0、17 组绿）。

### 2.3 Lead 的修正（`427e0a1`）

在验收中发现 `tuck --init` 把 `gate_token` 列在 `anaphase/config.toml:` 下，但 Anaphase 只从环境变量 `ANAPHASE_SECURITY_GATE_TOKEN` 读取（无 `gate_token` 配置字段），会误导部署。Lead 在 db-agent 分支上做最小修正（仅 `crates/tuck/src/main.rs` 的输出文案、`README.md`、`README.zh-CN.md`）：

- 输出改为 `anaphase env: ANAPHASE_SECURITY_GATE_TOKEN = "..."`，不再把它列在 `anaphase/config.toml` 块里；
- 两份 README 同步说明它是 Anaphase 的环境变量值，不是 config 字段；
- **未改任何认证/判定/审计逻辑**。
- 验证：在临时 `TUCK_HOME` 运行 `tuck --init`，确认输出为上述 env 行；生成配置只含 `key_sha256`，不含明文；随后 `cargo test -p tuck --all-features`（11 passed）与 `verify.sh` 均通过。临时目录已删除。

---

## 3. 口径说明与偏差

1. **`decision` 字段**：批准契约 §4.1 表中“401/403 行写 `unauthenticated`/`insufficient_scope`”被 Accountable 的三条 note 取代；实施单明确要求 `decision` 只承载 200 行策略结果，401/403 为空。实现按 note 与实施单执行，测试也如此断言。
2. **403 行的 `sub`/`key_id`**：按契约 §4.1 表为 `null`；403 表示认证已通过但 scope 绑定失败，主体不写入审计行（`requested_scope` 仍保留）。如后续希望 403 行也可归因，需要修改契约，不是本次实现缺陷。
3. **`--init` 的凭据**：仅本地开发初始化生成；明文只打印一次给运维/调用方，配置只写哈希。属于既有 `--init` 打 API key 的同类行为。
4. **opt-out 保留（历史）**：`gate_auth_enforce=false` 是经批准的服务端临时例外，不是“默认关闭”。**后续：第 3 单已删除该分支、配置字段与新行 `opt_out_sunset`，见[第 3 单验收报告](sd01-opt-out-removal-acceptance-2026-12-30.md)**；SD-01 的“部署/首次启用”仍未验证。
5. **Anaphase 行预算**：本次不是靠压代码/拆模块通过，而是按批准口径登记 fix window + 有到期日的 rewrite window；这两个额度也会在到期后重新暴露，需届时评估。

---

## 4. 未验证 / 限制 / 后续

- **未验证**：live Tuck/Anaphase 进程、真实凭据、部署与端到端调用；真实 socket 成功路径仍为既有 open item。Anaphase 未跑全量 `--all-targets`；Tuck 未跑 clean/bench/release；opt-out 每请求 WARN 未做 tracing subscriber 抓包（已审代码路径与审计/统计测试）。
- **后续 1（已完成）**：第 3 单已删除 opt-out 分支、配置字段与相关测试并验收，合并 `Tuck rs@7cf8942`；见[第 3 单验收报告](sd01-opt-out-removal-acceptance-2026-12-30.md)。
- **后续 2（已完成）**：`token::verify` 不校验 `iss` 的小债务由 **SD-04** 小单补齐并验收（`Tuck rs@b2389ce`，见 [SD-04 验收报告](sd04-jwt-issuer-acceptance-2026-12-30.md)）；未改其它 claim 语义。
- **后续 3**：`anaphase-helix/ci/baseline.toml` 的 `security_gate.rs` bounded rewrite window 到期日 **2027-06-30**；`SD-01` pit 在此仅为行预算引用，不是安全债关闭标志。
- **未 push**：所有合并仅在本地 `rs` 分支；远端 `origin/rs` 未更新。

## 5. 证据清单

本报告与以下原始日志已提交 `helix-mind rs`（未 push）：

- [anaphase-step1-lead-verify.txt](assets/sd01-implementation-acceptance-2026-12-30/anaphase-step1-lead-verify.txt)
- [anaphase-step1-lead-line-budget.txt](assets/sd01-implementation-acceptance-2026-12-30/anaphase-step1-lead-line-budget.txt)
- [tuck-step2-lead-verify.txt](assets/sd01-implementation-acceptance-2026-12-30/tuck-step2-lead-verify.txt)
- [tuck-step2-lead-verify-after-fixup.txt](assets/sd01-implementation-acceptance-2026-12-30/tuck-step2-lead-verify-after-fixup.txt)
- [tuck-step2-lead-focused-tests.txt](assets/sd01-implementation-acceptance-2026-12-30/tuck-step2-lead-focused-tests.txt)
