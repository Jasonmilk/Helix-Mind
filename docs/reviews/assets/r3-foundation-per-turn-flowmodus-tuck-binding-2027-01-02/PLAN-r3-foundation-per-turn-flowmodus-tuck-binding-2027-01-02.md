# PLAN · R3 Foundation 逐 Turn FlowModus 路由 + Tuck 严格端点绑定（2027-01-02）

- 设计依据：`/Users/jason/Developer/Jasonmilk/临时资料存放/R3-design-foundation-per-turn-flowmodus-tuck-binding-2027-01-02.md`
- 目标卡：`/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02.md`
- 写范围：仅 `anaphase-helix`（`/Users/jason/Developer/Jasonmilk/anaphase-helix`）与 `Tuck`（`/Users/jason/Developer/Jasonmilk/Tuck`）两仓，分开记录 diff；其余四仓只读；ADR 先 Draft；不 commit / push / merge。
- 已核对基线（2026-12-30? 实际 2027-01-02 核验）：六仓分支 `rs`、HEAD 与 `origin/rs` 一致且 clean：`anaphase-helix 94dcd20`、`Tuck 74404fa`、`helix-mind afcc339`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`；`ADR-0061`、`ADR-0010` 尚未存在，无编号冲突。
- 不调用真实外部模型/免费 API、不使用真实上游 key；只用本地合成凭据 + 本地替身；记忆用空/临时库并清理。

## 优先级 P0：基线与只读踏勘

- 目标：确认两仓实现接点、现有测试辅助、ADR 索引/行预算规则与遗留路径边界。
- 动作：读取 `anaphase-helix` 的 `config.rs`、`model_routing.rs`、`adapters/http_reasoning.rs`、`runtime/main_path.rs`、`runtime/control.rs`、`main.rs`、`model_preference.rs`、ADR-0056/0060、现有测试；读取 `Tuck` 的 `crates/tuck-gateway/src/{state,gov,router,policy,redact,lib}.rs`、`crates/tuck/src/main.rs`、配置解析、审计相关实现与测试。
- 判据/阈值：不改基线；确认 `route_tier_strict`、`reasoning_route_binding`、preflight 载入点与审计事件路径。
- 处置：若基线/工作树不符或 ADR 预标 Active，立即停下报告。

## 优先级 P1：两仓 ADR Draft + 索引

- `anaphase-helix/docs/decisions/ADR-0061-foundation-per-turn-flowmodus-tuck-binding.md`（Draft）：固化 D1–D8 与判据 1（三层清单、允许名单唯一/稳定摘要版本、受控双写+机械对账、preflight strict/对账红、逐 Turn 路由与校验、无偏好不调路由、审计新旧字段、direct/legacy 不变、终局预留形态非 R3 实现、不加所有权/名字空间/合并规则/扣款 API）。
- `Tuck/docs/decisions/ADR-0010-strict-route-tier-upstream-binding.md`（Draft）：`[gateway] route_tier_strict` 默认 false；strict 配置校验；缺失/未知 tier/缺 per-tier key 转发前拒绝；HTTP 错误与单条可验链审计；非 strict 行为不变；`/v1/security/gate` 不改。
- 同步两仓 `docs/decisions/README.md` 索引（仅引用 Draft）。
- 判据：ADR 状态为 Draft；包含三条能红判据中归属条款与全部边界原话；不预标 Active。

## 优先级 P2：Tuck 严格端点绑定

- 配置：`[gateway] route_tier_strict` 字段，默认 false（旧配置反序列化兼容）。
- 启动校验（strict=true）：`[[gateway.upstreams]]` 非空；每条 `tier` 非空且唯一；每条 `base_url`、`upstream_key` 非空；失败具名启动错误（不打印 key）。
- 请求行为（`/v1/chat/completions`，strict=true）：
  1. 缺 `X-Route-Tier` → HTTP 400 具名 `route_tier_missing`；
  2. 未知 tier → HTTP 400 具名 `route_tier_unknown`；
  3. 命中条目缺自身 key → 拒绝具名 `upstream_key_missing`；
  4. 所有拒绝发生在任何上游网络调用前、无请求体转发、不回退默认 upstream/key；
  5. 每次拒绝写一条可验链具名 terminal 审计记录（复用既有 kind/字段，不新增审计 kind/顶层字段；单链 ADR-0009，与 gate 共用）；
  6. 成功转发使用命中 tier 的 base_url 与该条目自身 key；审计记录实际 `route_tier`。
- 非 strict 行为完全保持；`/v1/security/gate` 语义/鉴权/access 不改。
- 测试：strict 配置校验矩阵；缺失/未知 tier/缺 key 拒绝 + 上游 0 请求 + 具名审计 + 链验；命中正确上游与自身 key（若默认 key 不同，不得回落默认 key）；非 strict 旧行为；共享链。
- 命令：`cargo fmt --check`（仅受影响文件）、Tuck 相关 `cargo test -p tuck-gateway ...` / 需要的 crate 测试、`cargo build -p tuck --features gateway,access,audit_chain`、`git diff --check`、行预算。
- 停止线：任何回退默认上游/key、拒绝前转发、审计缺行或链验失败 → 停下报告。

## 优先级 P3：Anaphase 配置、preflight、逐 Turn 路由与绑定

- 配置字段：`reasoning_route_binding = "direct" | "tuck"`（默认 direct）；tuck 时校验：
  - `flowmodus_contract_endpoint`、`reasoning_endpoint`、`reasoning_api_key` 非空；
  - `reasoning_route_tier` 必填；
  - `reasoning_allowed_supplier_ids` 省略时默认 `[reasoning_route_tier]`，名单非空且包含默认 tier；
  - `reasoning_supplier_id` 若设置须等于默认 tier；
  - `tuck_config_path` 可用；
  - 失败具名，不静默切换。
- 允许名单版本：规范化排序后的名单内容计算稳定摘要（`sha256:<hex>`），每 Turn 路由审计记录 `allowlist_version`。
- Preflight（tuck 模式启动或首路由前，失败拒绝进入绑定/启动失败，上游 0 请求）：
  - 读 `tuck_config_path` 非密钥字段：`route_tier_strict`、`[[gateway.upstreams]]` 的 tier/base_url；不读取/保存/打印 upstream_key；
  - `route_tier_strict != true` → 具名红（如 `tuck_binding_preflight_failed: route_tier_strict_required`）；
  - GET FlowModus contract，对允许名单每个 supplier 校验：contract 声明 `supplier_base_url`；Tuck 恰好一条同 tier 上游；规范化 base_url 相等；缺项/重复/不一致/FlowModus 不可达 → 红；
  - 不做运行时投影/合并；配置改动需重启重新对账。
- 逐 Turn 路由：
  - 有偏好（Auto/Manual/Group）：每 Turn 一次 `/api/route`，`requirements.allowed_supplier_ids` = 唯一名单；同 Turn 所有 round 复用；mid-turn 偏好变更只影响下一 Turn；
  - 校验 contract digest（不一致重取一次，仍不一致阻断）、supplier ∈ 名单 + contract、model ∈ 该 supplier 模型、route.endpoint_url == contract supplier_base_url（tuck 模式，不再与 reasoning_endpoint 比）、Manual 供应商在名单内；任何冲突/不确定阻断，不回落/不换供应商；
  - 无偏好（Q1）：不调 `/api/route`，config 固定模型 + 默认 tier，`policy="config_default"`、`route_call=false`；strict 下默认 tier 由 preflight 校验存在。
- 绑定与 header：
  - `ActiveModel.endpoint` = Tuck gateway；model/supplier_id 来自 route；默认路径用固定模型 + 默认 tier；
  - 有 pinned supplier_id → `X-Route-Tier` 用它；无偏好 → 用配置默认 tier；静态 tier 不覆盖逐轮结果；
  - 不向 Tuck 发送上游 URL/key。
- 审计/响应：保留既有 endpoint 语义（Tuck）；新增可选字段 `upstream_endpoint_url`、`route_binding="tuck"`、`allowlist_version`（满足兼容）；事件/journal 中记录。
- 测试：
  - 判据 3 具名单测：无偏好 `route_call == false` 且 `policy == "config_default"`；有偏好 `header_tier == selected supplier_id`（静态 tier 设不同值仍不覆盖）；
  - 配置校验矩阵；route 矩阵（digest/supplier/model/endpoint/manual 越界）；逐 Turn 锁定 + mid-turn 偏好变更；endpoint=Tuck；direct/legacy 回归；allowlist_version 审计；
  - preflight 红灯单测：strict=false/缺失、contract-Tuck base_url 不一致、缺 tier、重复 tier、FlowModus 不可达、tuck_config 不可读；均拒绝且上游 0 请求。
- 命令：受影响 `cargo test`（model_routing、config、foundation_main_path、tuck_gate 等）、`cargo test --lib`（受影响范围）、`cargo fmt --check` 指定文件、`git diff --check`、行预算。
- 停止线：preflight 可被绕过、strict false 仍放行、缺 tier 回落、路由失败回默认模型、Anaphase 出现上游 key、改 legacy/默认 runtime/生产 prompt → 停下报告。

## 优先级 P4：本地真实双进程 E2E + 证据 harness

- 夹具：真实 `tuck` 二进制 + 真实 `anaphase --runtime foundation`；本地契约兼容 FlowModus 替身（`/api/contract` + `/api/route`）+ 两个本地 OpenAI 兼容上游替身（A/B，不同合成 key）；Tuck `route_tier_strict=true`、两条 upstream tier=supplier_id、base_url 与 contract 匹配；只运行本地网络/回环。
- 断言：
  - Turn 1 偏好选 A：Anaphase 自身 Turn 内调 `/api/route`，Tuck 仅向 A 上游发请求并使用 A key；Turn 2 选 B：走 B 上游/B key，Tuck 审计 `route_tier` 随 Turn 更新；无偏好路径 `route_call=false`、`policy=config_default`，走固定模型 + 默认 tier；
  - 红灯场景：strict=false → preflight 红/拒绝启动且上游 0 请求；base_url 不匹配 → 红；缺失/未知 tier → Tuck 400、上游 0 请求、具名审计、`tuck --verify-chain` exit 0；
  - 真实进程、无外部网络/真实模型/真实 key；Anaphase 配置/日志/报告无上游 key；空/临时 Mind 库并清理；无进程/端口残留。
- Harness（仓外 `db-evidence/run-r3-e2e.py`）保存：命令/退出码、两仓 diff、Tuck 链 + verify-chain、脱敏配置证明（合成 key 只以存在/归属标识，不输出值）、日志、journal/model_routed 证据、清理与端口、敏感扫描、六仓状态。
- 判据：E2E 真实测试通过（非 ignored 跳过）；所有红灯场景真实通过且上游 0 请求；链验证 exit 0；无残留。

## 优先级 P5：回归、静态检查、证据与报告

- 回归：`anaphase-helix` 受影响专项（model_routing/config/foundation_main_path/tuck_gate/新增 E2E）、`Tuck` gateway/access/audit_chain 受影响测试；不跑 1377s `ci/check_guards.py`、`cargo test --all-targets`、Cellrix 全量。
- 静态：两仓 `git diff --check`、rustfmt 仅受影响文件、行预算检查（如需登记 `ci/baseline.toml`/`ci/pits.toml`）、ADR 引用/索引检查、脱敏扫描 0 泄漏。
- 交付：
  - 报告 `/Users/jason/Doubao/chats/2026-12-30/new-chat/REPORT-r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02.md`
  - 证据根目录 `/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02/db-evidence/`
  - 报告包含两仓分开 diff、命令/退出码、两 Turn 路由与 Tuck 上游/key 证明（脱敏）、preflight/拒绝矩阵、两条指定单测、审计行/验链、回归、残余与未验证项；不 commit/push。
- 停止线：任何越界/真实外部调用/真实 key/链验失败/假绿 → 如实停下报告。

## 执行结果

状态：**GREEN**（2027-01-02；仅改 `anaphase-helix 94dcd20` 与 `Tuck 74404fa` 本地工作树，未 commit/push/merge；ADR-0061/ADR-0010 均 Draft；四个只读仓 clean）。

- P0/P1 已落：ADR-0061（补精确 `allowlist_version` 紧凑 JSON 数组 UTF-8 SHA-256 规则）+ ADR 索引；Tuck ADR-0010 Draft。
- P2 已落：`Tuck` strict route-tier（`route_tier_strict` 配置校验、`resolve_strict_route`、拒绝前零上游请求、单条 response 终态审计、命中 tier 自有 base_url/key、非 strict 兼容）；`crates/tuck-gateway/tests/strict_route_tier.rs` 8 passed。
- P3 已落：`src/route_binding.rs` secretless Tuck 解析/allowlist 摘要/preflight；`model_routing.rs` direct/tuck 分发、per-Turn 路由校验、审计新字段；`http_reasoning.rs` pinned `X-Route-Tier`；`kernel/state.rs`/`foundation_entry.rs` 旧 JSON 兼容透传；`main.rs` Foundation 启动 preflight exit 2；`tests/r3_route_binding.rs` 22 passed（含判据 3 两条具名单测）；预算登记并 `check_line_budget.py` exit 0；ADR refs exit 0。
- P4 已落：`tests/r3_flowmodus_tuck_e2e.rs` 3 passed（非 ignored）：真实 Tuck + 真实 Anaphase Foundation；Turn1 auto → A→Tuck 仅打 A/用 A key；Turn2 manual → B/用 B key；Turn3 default `route_call=false`、`policy=config_default`、不调 `/api/route`；Anaphase journal `model_routed` 证据；Tuck 直拒缺/未知 tier 400 上游 0 命中且单条 response 审计；`tuck --verify-chain` exit 0 ok/records=9；双进程 preflight 红灯（strict=false/base_url mismatch/missing tier/FlowModus unreachable）均 Anaphase exit 2、上游 0、审计 0 行；真实 Tuck 非法 strict 启动拒绝 5 例全 exit 1。
- P5 已落：Tuck core 341 passed、Tuck gateway all-features 158 passed；Anaphase foundation_main_path 17 passed/3 ignored、foundation_vertical_slice 5 passed、http_reasoning lib 9 passed、model_routing lib 6 passed；证据 harness `assets/r3-.../db-evidence/run-r3-e2e.py` exit 0，脱敏扫描 114 文件 0 命中，无残留进程，只读仓 clean；最终报告 `REPORT-r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02.md`。

残余（如实保留）：未调用真实外部 FlowModus/模型/免费 API/真实 key；未跑 1377s guards、all-targets、Cellrix 全量；既有修改的大文件在 HEAD 基线即 rustfmt 不干净（新增 5 文件 rustfmt --check 通过，未按约束做全文件 rustfmt）；ADR 仍 Draft 待 lead 验收。
