# R3 交付报告：Foundation 逐 Turn FlowModus 路由 + Tuck 严格端点绑定

日期：2027-01-02（Asia/Shanghai）
状态：**GREEN（本地工作树交付；仅改 `anaphase-helix` 与 `Tuck`；未 commit / push / merge；两仓 ADR 均为 Draft）**
证据根目录：`/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02/db-evidence/`

## 1. 结论

R3 已在允许写入的两仓完成实现、ADR Draft、判据 3 两条具名单测、preflight / 路由 / Tuck 拒绝矩阵、真实双进程本地 E2E、回归与静态检查，并按卡面容器的停止线执行：**未调用真实外部模型/免费 API/真实 key，未触碰真实记忆，未改 FlowModus / helix-mind / helix-tentacle / Cellrix，未跑 1377s guards / all-targets / Cellrix 全量**。

- **Tuck 严格端点绑定**：`route_tier_strict = true` 时，缺/未知 `X-Route-Tier` 在访问上游前拒绝；命中 tier 必须使用该条目的 `base_url` 与自己的 `upstream_key`，绝不回退默认 upstream/key；拒绝写恰好一条终态 `response` 审计行，共享同一条 `AuditChain`。
- **Anaphase Foundation 逐 Turn 路由**：`reasoning_route_binding = "tuck"` 时启动/首路由前做无密钥 preflight 对账；有偏好每 Turn 调一次 FlowModus `/api/route` 并校验允许名单、contract、模型、端点、Manual 目标；无偏好不调 `/api/route`（`policy = config_default`、`route_call = false`），走固定模型 + 默认 tier；`X-Route-Tier` 取本轮选中 supplier（不被静态 tier 覆盖）；审计与 journal 记录新增可选字段且旧 direct JSON 兼容。
- **真实双进程 E2E**：真实 `Tuck`（`gateway,access,audit_chain` 构建）+ 真实 `anaphase --runtime foundation`，本地 FlowModus 替身 + 两个本地 OpenAI 兼容上游替身；3 条 E2E 测试全部通过（非 ignored），绿灯、preflight 红灯、Tuck 启动拒绝均有真实进程证据；脱敏扫描 114 个证据文件 0 命中，无残留进程/端口。

## 2. 范围、基线与工作树

| 仓库 | 基线 HEAD | 本轮状态 | 说明 |
|---|---|---|---|
| `anaphase-helix` | `94dcd20` | 可写，本地修改/新增 | ADR-0061 Draft + R3 实现 + 单测/E2E + 预算登记 |
| `Tuck` | `74404fa` | 可写，本地修改/新增 | ADR-0010 Draft + strict tier 实现 + 单测 |
| `helix-mind` | `afcc339` | 只读 clean | 未改 |
| `FlowModus` | `94d5f22` | 只读 clean | 未改；E2E 使用本地契约兼容替身 |
| `helix-tentacle` | `7c94999` | 只读 clean | 未改 |
| `Cellrix` | `c970462` | 只读 clean | 未改 |

- 六仓 status/HEAD 原始记录：`db-evidence/harness/repo-status.json`。
- 两仓 tracked 工作树 diff：`db-evidence/harness/anaphase-helix.tracked.diff`、`db-evidence/harness/Tuck.tracked.diff`；status 清单：`*.status.txt`。
- `git diff --check`：两仓均 exit 0（`harness/anaphase-diff-check.log`、`harness/tuck-diff-check.log`）。
- 无 commit / push / merge；未改 `tests/common/mod.rs`（期间 rustfmt 递归触碰已立即恢复并复核干净）。

## 3. 实现交付

### 3.1 ADR（均为 Draft）

- `anaphase-helix/docs/decisions/ADR-0061-foundation-per-turn-flowmodus-tuck-binding.md`；索引已追加至 `anaphase-helix/docs/decisions/README.md`。
  - 固定 D1–D8、三层清单（允许名单 / FlowModus 目录 / 每轮选择）、判据 1/2/3、preflight 具名错误、审计字段。
  - D1 已补精确 `allowlist_version` 规则：对规范化（trim + 去重 + 排序）后的名单序列化为**紧凑 JSON 字符串数组**（如 `["supplier-a","supplier-b"]`），取 UTF-8 字节做 SHA-256，格式 `sha256:<hex>`；与 `src/route_binding.rs` 实现一致。
- `Tuck/docs/decisions/ADR-0010-strict-route-tier-upstream-binding.md`：strict 解析顺序、拒绝矩阵、单条终态审计、无默认回落、非 strict 兼容边界。

### 3.2 `Tuck`

| 文件 | 变更 |
|---|---|
| `crates/tuck-core/src/config.rs` | `GatewayConfig.route_tier_strict`（`#[serde(default)]` 默认 false）；`validate_gateway_route_tier()`：strict=true 要求 `upstreams` 非空、每项 tier 非空且唯一、base_url 非空、upstream_key 非空；错误不泄漏 key；新增 5 条 `r3_route_tier_strict_*` 单测 |
| `crates/tuck-gateway/src/state.rs` | `GatewayState.route_tier_strict`、`with_route_tier_strict`、`StrictRoute`、`RouteTierRejection`（`MissingHeader` / `UnknownTier` / `MissingKey`，含 `error_class` / `error_reason` / `http_status` / `message` / `requested_tier`）、`resolve_strict_route`：缺/空 header→400 `route_tier_missing`；未知 tier→400 `route_tier_unknown`；命中条目缺 key→502 `upstream_key_missing`；永不回退默认 upstream/key |
| `crates/tuck-gateway/src/gov.rs` | `governed_chat` 在 auth/trace 之后、access/检测/转发之前做 strict 解析；拒绝写恰好一条 `kind="response"` 终态审计（无 request 行），返回 JSON `error.type`；成功转发严格使用命中条目的 base_url 与自己的 upstream_key；access/request 审计 `route_tier` 记录解析后的 tier；非 strict 旧逻辑不变 |
| `crates/tuck-gateway/src/lib.rs` | 重新导出 `StrictRoute`、`RouteTierRejection` |
| `crates/tuck/src/main.rs` | 传入 `.with_route_tier_strict(gw.route_tier_strict)`；启动检查放宽为 strict 多上游且无默认 `upstream` 时允许启动 |
| `crates/tuck-gateway/tests/strict_route_tier.rs` | 新增 8 条测试：strict helper 不回退；缺 tier / 未知 tier 拒绝且上游 0 请求、单条 response 审计；缺 per-tier key 502 无默认 key 回落；命中 tier 自有 base/key 且审计 route_tier；两次不同 tier 不缓存；非 strict 旧行为；共享链拒绝不 fork 且可验链 |

### 3.3 `anaphase-helix`

| 文件 | 变更 |
|---|---|
| `src/config.rs` | `reasoning_route_binding: Option<String>`、`reasoning_allowed_supplier_ids: Option<Vec<String>>`（serde default），默认 direct；补齐 `Default` 与测试字面量 |
| `src/route_binding.rs`（新增） | `BINDING_DIRECT="direct"` / `BINDING_TUCK="tuck"`；`TuckBindingPlan { default_tier, allowlist, allowlist_version }`；`normalize_base_url`；`allowlist_version` 紧凑 JSON SHA-256；`binding_plan` 全量配置校验（空/缺/`direct`→`Ok(None)`；未知 binding/缺 tier/endpoint/key/contract/tuck_config_path/allowlist 空项或空表/不含默认 tier/`reasoning_supplier_id` 冲突→具名 `tuck_binding_config_invalid: ...`）；`read_tuck_non_secret()` 逐行读取并**跳过任何含 `upstream_key` 的行**，仅解析 strict 与 tier/base_url，不保存/返回/打印 key；`preflight_tuck_binding()` 校验 strict=true、upstreams 非空、空值/重复 tier→具名失败、GET FlowModus `/api/contract`、允许名单每个 supplier 的 contract 声明唯一 `supplier_base_url`、Tuck 恰好同 tier 且规范化 base_url 相等；`startup_preflight()`
| `src/model_routing.rs` | `RouteAudit` 新增可选 `upstream_endpoint_url`、`route_binding`、`allowlist_version`、`route_call`（serde default）；`resolve_turn_route` 按 binding 分发：direct 保留旧逻辑；tuck 无偏好不调 `/api/route`，固定模型+默认 tier，`policy="config_default"`、`route_call=false`，仅 GET contract 取能力与默认 supplier base_url；有偏好每 Turn 调一次 `/api/route`，`requirements.allowed_supplier_ids`=规范化唯一名单；校验 Manual 目标（越界不调 route）、contract digest 不一致重取一次、supplier ∈ 名单、supplier/model ∈ contract、Manual 响应等于 target、`route.endpoint_url` 规范化等于 contract `supplier_base_url`；任何冲突阻断且审计补齐 binding/version/allowlist/route_call；成功 `ActiveModel.endpoint`=Tuck、model/supplier 取 route、审计 `endpoint_url`=Tuck、`upstream_endpoint_url`=selected supplier 端点 |
| `src/adapters/http_reasoning.rs` | `prefer_pinned_tier`（`new` 时按 binding=tuck 决定）；`active_endpoint_model()` 返回 `(endpoint, model, Option<tier>)`；tuck 模式 `X-Route-Tier` 取 pinned supplier，否则取静态 `reasoning_route_tier`；direct 模式保持静态 tier |
| `src/kernel/state.rs` | `RouteObservation` 新增 4 个可选 serde 字段（skip none，默认兼容旧 JSON） |
| `src/foundation_entry.rs` | `observation_from_audit` 透传 4 字段（`route_call: Some(audit.route_call)`）；`failure_observation` 填 None |
| `src/run_cycle/model_route.rs` | 偏好错误路径 `RouteAudit` 字面量补新字段默认 |
| `src/main.rs` | Foundation 模式、`load_config` + cap_http 校验之后、`build_agent`/绑定监听之前调用 `route_binding::startup_preflight(&config.anaphase).await`；失败打印 `⛔ {e}` 并 `exit(2)`（上游 0 请求、不绑 HTTP） |
| `src/lib.rs` | 声明 `pub mod route_binding;` |
| `ci/pits.toml` / `ci/baseline.toml` | 新增 pit `R3-FLOWMODUS-TUCK-BINDING`；`src/route_binding.rs` seed 375（rustfmt 后实测，初见 337）、`model_routing` 677→1109、`run_cycle/model_route` 95→99、`kernel/state` 733→741、`foundation_entry` 865→871；fix caps `http_reasoning 22→30`、`lib.rs 9→10`、`config.rs 39→47`；src split allowance 3054→3884 |
| `tests/r3_support/mod.rs`（新增） | 本地 FlowModus mock（`/api/contract` + `/api/route`，可排队路由/注错/计数/记录请求体）、`UpstreamMock`（记录 path/auth/route-tier/trace/body，支持流式/非流式）、`free_loopback_port`、`temp_dir` |
| `tests/r3_route_binding.rs`（新增） | 22 条矩阵单测（见 §4） |
| `tests/r3_flowmodus_tuck_e2e.rs`（新增） | 3 条真实进程 E2E（green、双进程 preflight 红灯、真实 Tuck 非法 strict 启动拒绝），并把脱敏证据写入 `$R3_EVIDENCE_DIR` |

## 4. 判据与验证矩阵

### 4.1 判据 3 两条具名单测（均通过）

| 单测名 | 断言要点 |
|---|---|
| `criterion3_no_preference_route_call_false_policy_config_default` | Mock FlowModus 返回错误配置但无偏好路径**不调用** `/api/route`（`route_calls == 0`）；`audit.policy == "config_default"`、`audit.route_call == false`、`mode="default"`、固定模型 + 默认 tier `supplier-a`、`endpoint`=Tuck、`upstream_endpoint_url`=contract 默认 base_url、`allowlist_version` 匹配 |
| `criterion3_preference_header_tier_equals_selected_supplier_id_not_static_tier` | 静态配置 `reasoning_route_tier="supplier-a"`，FlowModus 选 `supplier-b/model-b`；经真实 `HttpReasoningAdapter` 发往本地 Tuck stub 断言 `X-Route-Tier == "supplier-b"`、`Authorization` 是 Tuck caller key（不是上游 key）、`route_call == true`、`endpoint`=Tuck、`upstream_endpoint_url`=contract 的 B base、`allowlist_version` 正确 |

### 4.2 Preflight 矩阵

单测（`tests/r3_route_binding.rs`，22 passed 中包含）与真实双进程证据：

| 场景 | 结果 | 证据 |
|---|---|---|
| direct / 省略 / 空 binding | `Ok(None)`，`startup_preflight` noop；未知 binding 具名失败 | 单测 `binding_plan_defaults_direct_and_rejects_unknown_binding`、`startup_preflight_direct_is_noop_and_unknown_binding_fails_closed` |
| 必填字段缺失/冲突、allowlist 空项/空表/不含默认 tier、double-source `reasoning_supplier_id` | 具名失败，不静默切 direct | 单测 `binding_plan_validates_tuck_required_fields_and_allowlist` |
| `tuck_config_path` 缺失/不可读/格式坏 | `tuck_binding_preflight_failed: ...` | 单测 `preflight_rejects_missing_or_unreadable_tuck_config_path` |
| Tuck `route_tier_strict=false`/缺失 | 拒绝 `route_tier_strict_required` | 单测 `preflight_rejects_route_tier_strict_false_and_missing`；E2E 实时 Tuck 运行中：Anaphase exit 2，stderr `⛔ tuck_binding_preflight_failed: route_tier_strict_required: [gateway] route_tier_strict must be true in Tuck config`，contract 调用增量 0、`/api/route` 0、上游命中 0、Tuck 审计 0 行（`red/strict-false/`） |
| contract 与 Tuck `supplier_base_url` 不一致 | 拒绝 `base_url_mismatch` | 单测 `preflight_rejects_base_url_mismatch`；E2E 实时 Tuck 运行中：Anaphase exit 2，stderr `tuck_binding_preflight_failed: base_url_mismatch: supplier supplier-a contract supplier_base_url ... != Tuck base_url ...`，contract 调用增量 1、route 0、上游 0、审计 0 行（`red/base-url-mismatch/`） |
| 允许名单 tier 不在 Tuck upstreams | 拒绝 `tuck_upstream_missing` | 单测 `preflight_rejects_missing_tier_and_duplicate_tier`；E2E 实时 Tuck 运行中：Anaphase exit 2，stderr `tuck_binding_preflight_failed: tuck_upstream_missing: allowlisted supplier supplier-b has no matching tier in Tuck [[gateway.upstreams]]`，contract 增量 1、route 0、上游 0、审计 0 行（`red/missing-tier/`） |
| Tuck 重复 tier / FlowModus contract 异常 / supplier 缺 `supplier_base_url` | 单测拒绝 `tuck_upstream_duplicate` / `flowmodus_contract_invalid` / `contract_supplier_missing` / `contract_supplier_base_url_ambiguous` | 单测 `preflight_rejects_missing_tier_and_duplicate_tier`、`preflight_rejects_flowmodus_unreachable_contract_supplier_missing_and_bad_base` |
| FlowModus contract 不可达 | 拒绝 `flowmodus_unreachable` | 单测同名；E2E 实时 Tuck 运行中：Anaphase exit 2，stderr `⛔ tuck_binding_preflight_failed: flowmodus_unreachable: GET .../api/contract: ...`，route 0、上游 0、审计 0 行（`red/flowmodus-unreachable/`） |
| 正常对齐（尾斜杠规范化）且不泄漏 `upstream_key` | 通过；plan/错误/Debug 不含上游 key 值 | 单测 `preflight_passes_with_normalized_base_url_and_never_exposes_upstream_keys` |
| Tuck 自身 strict 非法配置启动拒绝（真实 Tuck 进程，exit code 1） | 空 upstreams：`gateway.route_tier_strict requires non-empty [[gateway.upstreams]]`；重复 tier：`duplicate tier "supplier-a"`；空 tier：`tier must not be empty`；空 base_url：`base_url must not be empty`；缺 upstream_key：`upstream_key must not be empty`；均审计 0 行 | `red-tuck-startup/*/summary.json` 与 `tuck.stderr.log` |

所有 E2E 红灯用例均由真实 `anaphase` 启动退出码 2、未绑定 HTTP 端口，Tuck 审计 0 行、上游 0 命中。

### 4.3 路由 / 偏好矩阵（`tests/r3_route_binding.rs`，22 passed）

覆盖：config TOML 解析与默认值；allowlist_version 稳定排序摘要及内容变更；auto 请求形状 + 空 query/HTTP 错误具名；group/manual 请求形状；supplier 不在 allowlist 不回落；digest 不一致重取一次与失败；supplier/model 不在 contract；endpoint mismatch；manual 越界不调 `/api/route`、manual target 不符 supplier/model；逐 Turn slot 锁定与 mid-turn 偏好变更仅影响下一 Turn；direct 静态 tier/旧审计字段兼容。

### 4.4 Tuck strict 拒绝矩阵

单测 `crates/tuck-gateway/tests/strict_route_tier.rs`：**8 passed**（`cargo test -p tuck-gateway --all-features --test strict_route_tier`）。含：

- 缺 header → 400 `route_tier_missing` / `error_reason=x_route_tier_header_required` / `route_tier=null`，上游 0 请求，恰好 1 条 `response` 审计；
- 未知 tier → 400 `route_tier_unknown` / `error_reason=tier_not_in_strict_upstreams` / 请求值，上游 0 请求，恰好 1 条 `response` 审计；
- 命中条目缺 per-tier key → 502 `upstream_key_missing` / `error_reason=tier_upstream_key_missing`，**不使用默认 key/upstream**，上游 0 请求，恰好 1 条 `response` 审计；
- 命中 tier 自有 base_url + 自有 key 成功转发；两次不同 tier 逐次生效不缓存；拒绝与成功共享预打开同一 `AuditChain` 不 fork 且可验链；非 strict 旧回退行为不变。

### 4.5 真实双进程 E2E（`tests/r3_flowmodus_tuck_e2e.rs`，3 passed，非 ignored）

夹具：真实 `Tuck/target/debug/tuck`（`cargo build -p tuck --features gateway,access,audit_chain` 构建，exit 0）+ 真实 `anaphase`（`--runtime foundation`，由 cargo 构建的 `CARGO_BIN_EXE_anaphase`）；本地 FlowModus 替身 + 两个本地 OpenAI 兼容上游替身 A/B；mock gRPC Mind/Tentacle；仅 loopback 与合成凭据。

**绿灯三 Turn（`db-evidence/green/summary.json`）**

| Turn | 偏好与 FlowModus | Anaphase 路由与响应 | Tuck 上游实际命中 | Tuck 审计（累计） |
|---|---|---|---|---|
| 1 | `mode=auto`；Anaphase 自己在 Turn 内 `POST /api/route` 1 次，query=`r3 turn one`，`allowed_supplier_ids=["supplier-a","supplier-b"]`；返回 `supplier-a/model-a` | `route_call=true`、`mode=auto`、`policy=auto_text_pipeline`、`supplier_id=supplier-a`、`model_id=model-a`、`endpoint=<Tuck>/v1`、`upstream_endpoint_url=<A base>`、`route_binding=tuck`、`allowlist_version=sha256:56257f226c91f86085acb3685cda836e6c98b3e343ea7abe887ece814f00a5e2`；reply 来自 A | 仅 A 命中 +1（累计 1），A 的 Authorization 为 A 专属合成 key；B 0；A 命中 body `model=model-a`，path `/v1/chat/completions`；Tuck 不透传 `X-Route-Tier` 给上游（上游收到 null）但审计记录 `supplier-a` | 启动 gate probe 1 行 + Turn1 request/response 2 行 = 3 行 |
| 2 | `mode=manual, supplier-b/model-b`；`POST /api/route` 1 次（累计 2），请求含 `manual={supplier-b,model-b}` 与相同允许名单；返回 `supplier-b/model-b` | `route_call=true`、`mode=manual`、`policy=manual_exact`、`supplier_id=supplier-b`、`model_id=model-b`、`endpoint=<Tuck>/v1`、`upstream_endpoint_url=<B base>`、binding/version 同上；reply 来自 B | 仅 B 命中 +1（累计 1），B 的 Authorization 为 B 专属合成 key；A 命中保持 1；B body `model=model-b` | 5 行 |
| 3 | `mode=default`（清空偏好）；FlowModus `/api/route` 调用数保持 2 不增加 | `route_call=false`、`policy=config_default`、`mode=default`、`supplier_id=supplier-a`、`model_id=model-a`、`endpoint=<Tuck>/v1`、`upstream_endpoint_url=<A base>`、binding/version 同上；reply 来自 A | A 命中 +1（累计 2），Authorization=A 专属 key，body `model=model-a`；B 保持 1 | 7 行 |

- Tuck 审计请求行 `payload.kind="request"` 的 `data.route_tier` 依次为 `supplier-a`、`supplier-b`、`supplier-a`；成功响应行 `status=200`。
- 说明：Foundation 启动时执行已认证的治理能力探测（`job_id=b17-governance-capability-probe`、`tool=governance-capability-probe`），会在 Tuck 链写入 1 条 `source=security_gate` 的探针行；故开始 chat 前为 1 行而非 0 行，chat 与拒绝行计数均单独核对。红灯 preflight 在启动探测前退出，故审计 0 行。
- Anaphase journal 证据：`green/anaphase-events/` 与 `green/journal-model-routed-proof.json`，核对 3 条 `data.kernel.event.kind="model_routed"` observation，逐条断言 `supplier_id`/`model_id`/`endpoint`/`upstream_endpoint_url`/`route_binding`/`allowlist_version`/`route_call`/`policy` 与响应一致。
- Tuck 直接拒绝（真实 Tuck 进程）：缺 `X-Route-Tier` → 400 `{"error":{"type":"route_tier_missing"}}`；`X-Route-Tier: unknown-tier` → 400 `{"error":{"type":"route_tier_unknown"}}`；两次均未增加上游命中（A=2、B=1），各恰好新增 1 条 `kind="response"` 终态审计（无 request 行）：status 400、`error_class` 为 `route_tier_missing` / `route_tier_unknown`、`error_reason` 为 `x_route_tier_header_required` / `tier_not_in_strict_upstreams`、`route_tier` 为 null / `unknown-tier`。
- 最终 Tuck 审计链共 9 行：1 条启动 gate probe + 3 组 request/response（6 行）+ 2 条拒绝 response 行。`tuck --verify-chain` **exit 0，输出 `{"ok":true,"records":9,"first_break":null,"reason":null}`**（`green/tuck-verify-chain.json`、`harness/verify-chain.log`）。

## 5. 回归与静态验证

所有命令经 `db-evidence/run-r3-e2e.py` 重新执行并留存 `db-evidence/harness/*.log`（均 `exit_code=0`；脚本 `harness/summary.json` 记录 `all_commands_exit_zero=true`）。

| 命令 | exit | 结果 | 证据 |
|---|---|---|---|
| `cargo build -p tuck --features gateway,access,audit_chain` | 0 | 构建成功（lib 既有 2 条 warning，不阻塞） | `harness/tuck-build.log` |
| `cargo test -p tuck-core` | 0 | 327 + 3 + 11 = **341 passed**，0 failed（8 doc ignored） | `harness/tuck-core-tests.log` |
| `cargo test -p tuck-gateway --all-features` | 0 | 57 + 8 + 22 + 8 + 14 + 7 + 4 + 19 + 8 + 11 = **158 passed**，0 failed | `harness/tuck-gateway-tests.log` |
| `cargo test -p tuck-gateway --all-features --test strict_route_tier` | 0 | **8 passed**，0 failed | `harness/tuck-strict-route-tier-tests.log` |
| `cargo test --test r3_route_binding` | 0 | **22 passed**，0 failed | `harness/anaphase-r3-route-binding.log` |
| `cargo test --test r3_flowmodus_tuck_e2e -- --test-threads=1 --nocapture` | 0 | **3 passed**，0 failed，0 ignored | `harness/anaphase-r3-e2e.log` |
| `cargo test --test foundation_main_path`（补充） | 0 | **17 passed**，0 failed，3 ignored（既有 ignored） | `raw-foundation-main-path.txt` |
| `cargo test --test foundation_vertical_slice`（补充） | 0 | **5 passed**，0 failed | `raw-foundation-vertical-slice.txt` |
| `cargo test --lib adapters::http_reasoning::tests`（补充） | 0 | **9 passed**，0 failed（392 filtered） | `raw-http-reasoning-lib.txt` |
| `cargo test --lib model_routing`（补充） | 0 | **6 passed**，0 failed（395 filtered） | `raw-model-routing-lib.txt` |
| `python3 ci/check_line_budget.py` | 0 | `PASS ratchet held ...`（8 个过期 waiver 既有 warning、454 long-line advisory；R3 预算已登记） | `harness/line-budget.log` |
| `python3 ci/check_adr_refs.py` | 0 | 扫描 524 处：本仓直接 371 / 带仓名 153 / 裸跨仓 0 / 悬空节号 0 / 未知仓 0；全部可解析 | `harness/adr-refs.log` |
| `git diff --check`（两仓） | 0 | 无空白错误 | `harness/*-diff-check.log` |
| `rustfmt --edition 2021 --check --config skip_children=true`（5 个新增文件） | 0 | 全部通过 | `harness/rustfmt-*.log` |
| 敏感扫描（证据目录） | 0 | 扫描 114 个文件，matches=0 | `harness/sensitive-scan.txt` |

未运行（按停止线/约束省略）：`ci/check_guards.py`（1377s）、`cargo test --all-targets`、Cellrix 全量、真实外部 FlowModus/免费模型/真实密钥调用。

## 6. 证据与脱敏

- 证据根目录：`/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02/db-evidence/`。
- 复现 harness：`db-evidence/run-r3-e2e.py`（本次实跑 exit 0；命令、退出码、原始输出在 `db-evidence/harness/`，E2E 证据在 `green/`、`red/`、`red-tuck-startup/`，汇总在 `harness/summary.json`）。
- 脱敏证明：
  - 两仓 diff 与证据中不出现真实 key；证据扫描 114 个文件，针对已知合成凭据、`Authorization` 头形态、常见 API key 前缀形态与 PEM 私钥标记全部 0 命中（`harness/sensitive-scan.txt`）。
  - 证据中只保存 `tuck-config.redacted.toml`（`api_key`、`upstream_key`、`key_sha256` 等均替换为占位符）；原始含合成凭据的 Tuck 配置只存在于临时 work 目录，测试结束已删除（`std::fs::remove_dir_all(&work)`），未复制进证据目录。
  - `green/upstream-proof.json` 仅记录命中次数、路径、model 与布尔归属证明（`authorization_is_supplier_a_key=true` / `authorization_is_supplier_b_key=true`），不记录 key 值。
  - 证据中无 Anaphase 上游 key 配置；`anaphase-config.toml` 不含 `reasoning_api_key`（由环境注入），日志无 key。
- 清理与残留：`harness/residual-processes.txt` 为空（无残留 `target/debug/tuck` / `target/debug/anaphase` 进程）；E2E 进程均在测试内 kill/wait；临时 work 目录已清理；Tuck 端口/Anaphase 端口为动态 loopback 临时端口。
- 六仓状态：`harness/repo-status.json` 显示四个只读仓 clean，仅 `anaphase-helix` 与 `Tuck` 有上述本地变更。

## 7. 残余与未验证项（如实列出）

1. **未验证真实外部服务**：FlowModus 仅使用本地契约兼容替身；未调用真实外部模型/免费 API/真实密钥；未验证真实 FlowModus/上游部署与生产网络。
2. **未运行全量门禁**：按约束未跑 `ci/check_guards.py`（1377s）、`cargo test --all-targets`、Cellrix 全量；Tuck 仅构建 `gateway,access,audit_chain` 并跑 `tuck-core` 与 `tuck-gateway --all-features` 测试。
3. **rustfmt 粒度**：5 个新增文件 `rustfmt --check` 通过；被修改的既有大文件（如 `anaphase-helix/src/model_routing.rs`、`Tuck/crates/tuck-core/src/config.rs`）在 HEAD 基线本身就不是 rustfmt-clean（`harness/rustfmt-head-baseline-*.log` 记录 HEAD `rustfmt --check` exit 1），按既有操作约束**未做全文件 rustfmt**，仅对新增文件格式化并保持改动处风格一致；这是既有仓库格式漂移，不是 R3 引入的编译/测试失败。
4. **缺 per-tier key 的运行期 502**：由 Tuck gateway 单测 `strict_rejects_missing_per_tier_key_without_default_key_fallback` 覆盖；真实进程侧由 Tuck strict 配置校验在启动前拒绝（exit 1，`red-tuck-startup/missing-upstream-key/`）覆盖，因此真实双进程运行期不会进入该状态。
5. **启动 gate 探针行**：绿灯 E2E 的 Tuck 链首行是 Anaphase Foundation 启动的已认证治理能力探针（`source=security_gate`），不是 chat request；已在报告中单列，未将其算作 chat 行。
6. **ADR Draft**：两仓 ADR 仍为 Draft，未提交/未合入；行预算登记已在本地工作树完成（`ci/pits.toml`、`ci/baseline.toml`）。
7. **待 lead 验收**：所有改动停留在两仓本地工作树（基线 `anaphase-helix 94dcd20`、`Tuck 74404fa`），未 commit / push / merge。

## 8. 主要文件清单

**anaphase-helix（本地工作树）**

- 已修改（tracked diff：11 files changed, 553 insertions(+), 31 deletions(-)）：`ci/baseline.toml`、`ci/pits.toml`、`docs/decisions/README.md`、`src/adapters/http_reasoning.rs`、`src/config.rs`、`src/foundation_entry.rs`、`src/kernel/state.rs`、`src/lib.rs`、`src/main.rs`、`src/model_routing.rs`、`src/run_cycle/model_route.rs`
- 新增（untracked）：`docs/decisions/ADR-0061-foundation-per-turn-flowmodus-tuck-binding.md`、`src/route_binding.rs`、`tests/r3_support/mod.rs`、`tests/r3_route_binding.rs`、`tests/r3_flowmodus_tuck_e2e.rs`

**Tuck（本地工作树）**

- 已修改（tracked diff：5 files changed, 310 insertions(+), 19 deletions(-)）：`crates/tuck-core/src/config.rs`、`crates/tuck-gateway/src/gov.rs`、`crates/tuck-gateway/src/lib.rs`、`crates/tuck-gateway/src/state.rs`、`crates/tuck/src/main.rs`
- 新增（untracked）：`crates/tuck-gateway/tests/strict_route_tier.rs`、`docs/decisions/ADR-0010-strict-route-tier-upstream-binding.md`
