# R3 验收记录：Foundation 逐 Turn FlowModus 路由 + Tuck 严格端点绑定（2027-01-02）

- **状态**：`ACCEPTED_AND_MERGED_LOCALLY`（两仓分仓本地提交；**未 push**）。签收范围仅 **R3**：Foundation runtime 的 Tuck 路由绑定模式 + Tuck governed chat 的严格 route-tier 绑定；不签默认 runtime 切换、旧内核归档、legacy 变更、R5。
- **执行**：Accountable 委派的执行者交付；**独立验收 / 分仓本地提交 / 验收记录**：lead。
- **基线与提交（相对已推送基线）**：
  - `Tuck`：`74404fa..e0ee673`（7 files，+871 / −19；含 `route_tier_strict` 实现、8 条集成测试、ADR-0010）。
  - `anaphase-helix`：`94dcd20..aba390d`（16 files，+4038 / −31；含 `route_binding.rs`、路由/审计改动、R3 单测与真实双进程 E2E、行预算登记、ADR-0061）。
  - `helix-mind`：本验收记录 + 归档提交（本地；未 push）。
  - 其余四仓只读、clean 且与 `origin/rs` 一致：`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`；`helix-mind` 验收前基线 `afcc339`。
- **ADR**：[anaphase-helix ADR-0061](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0061-foundation-per-turn-flowmodus-tuck-binding.md) 与 [Tuck ADR-0010](/Users/jason/Developer/Jasonmilk/Tuck/docs/decisions/ADR-0010-strict-route-tier-upstream-binding.md) 交付时为 Draft；**lead 独立验收后转 Active**（2027-01-02）；ADR-0061 索引行已由 Draft 改 Active。
- **目标卡（已按 Accountable 2027-01-02 裁定更新）**：[db-agent-handoff-r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02.md](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02.md)；设计：[R3 短设计/ADR 草稿](/Users/jason/Developer/Jasonmilk/临时资料存放/R3-design-foundation-per-turn-flowmodus-tuck-binding-2027-01-02.md)。
- **归档**：[REPORT](assets/r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02/REPORT-r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02.md)；[PLAN](assets/r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02/PLAN-r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02.md)；[db-evidence（交付原始证据）](assets/r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02/db-evidence/)；[lead 独立核对](assets/r3-foundation-per-turn-flowmodus-tuck-binding-2027-01-02/lead-independent-rerun/)（含 summary、链验证明细、日志、复跑 E2E 证据、扫描）。

## 1. 验收结论

**GREEN**。R3 按裁定实现并被 lead 独立复跑验证：

- **Q1–Q4 按 Accountable 裁定**：无偏好不调 `/api/route`（`policy=config_default`、`route_call=false`）；`route_tier_strict` 默认 false、R3 Foundation 部署必须 true；字段形状按 `reasoning_route_binding` / `reasoning_route_tier` / `reasoning_allowed_supplier_ids` / `[gateway] route_tier_strict`；只用本地真实 Tuck + 真实 Anaphase + 本地契约/上游替身，不调用真实免费 API。
- **三层口径与允许名单唯一、带版本**：允许名单只在 Anaphase 配置声明；`allowlist_version` 为规范化（trim+dedupe+sort）名单的紧凑 JSON SHA-256（`sha256:<hex>`）并记录到路由审计/响应；FlowModus 只为目录、只在名单内挑；Tuck `[[gateway.upstreams]]` 是物理端点/key 绑定表而非第二份名单；静态 tier 不覆盖逐轮结果；未做合成只读投影/合并规则。
- **判据 1（写进 ADR-0061 D2）**：FlowModus contract `supplier_base_url` 与 Tuck upstream `base_url` 是两份可改配置；**Tuck 为物理端点/key 权威、FlowModus 为路由目录**；采用**受控双写 + 机械对账**，不做运行时投影/合并。Anaphase tuck 模式启动 preflight 通过现有 `tuck_config_path` 读取 Tuck 配置非密钥字段（跳过/不保存/不打印 `upstream_key`）并 GET FlowModus contract：对允许名单每个 supplier 校验 contract 声明、唯一 Tuck tier、规范化 base_url 相等；严格/对账/可读性/可达性任一失败即红、拒绝进入绑定模式。
- **判据 2（可红部署检查）**：`route_tier_strict != true` 在 preflight 即 `tuck_binding_preflight_failed: route_tier_strict_required`，不转发、不绑 HTTP；真实双进程红灯 4 例（strict=false、base_url 不一致、缺 tier、FlowModus 不可达）均 Anaphase exit 2、上游 0 命中、route 0、审计 0 行；真实 Tuck 非法 strict 配置 5 例（空 upstreams、重复 tier、空 tier/base_url/upstream_key）均启动 exit 1。
- **判据 3（两条具名单测）**：`criterion3_no_preference_route_call_false_policy_config_default`（FlowModus `/api/route` 调用 0、`policy=config_default`、`route_call=false`、默认 tier、allowlist_version）与 `criterion3_preference_header_tier_equals_selected_supplier_id_not_static_tier`（静态 tier=supplier-a、路由选 supplier-b 时实际 `X-Route-Tier=supplier-b`）均通过。
- **Tuck 严格绑定**：strict=true 缺/未知 tier → 400（`route_tier_missing` / `route_tier_unknown`）、命中条目无自身 key → 502（`upstream_key_missing`；真实进程由启动校验先拒），均在上游调用前拒绝、无默认上游/default key 回落；每拒绝恰好一条可验链终态 `response` 审计行；成功转发严格用命中 tier 的 base_url + 自有 key；非 strict 旧行为不变；与 gate 共享同一 `AuditChain`。
- **Anaphase 绑定**：tuck 模式有偏好每 Turn 调一次 FlowModus `/api/route`（同 Turn 锁定、所有 Step/round 复用），校验 allowed/digest/supplier/model/contract endpoint/Manual target；`ActiveModel.endpoint=Tuck`、`supplier_id` 作为逐 Turn `X-Route-Tier`；审计新增可选 `upstream_endpoint_url`、`route_binding`、`allowlist_version`、`route_call`，旧字段/旧 JSON 兼容；direct/legacy 行为不变。
- **生存模式预留与配置边界**：ADR 明确“终局预留形态，不是 R3 现状，不在 R3 实现”；配置（组/偏好/额度）允许 Helix 自己改；不加所有权分栏、名字空间、越界拒判据、失效分类；建议新建组；不建人侧扣款 API；不改 FlowModus/legacy/默认 runtime/Tuck gate/R2-C2 工具门。

## 2. lead 独立复跑与证据

**独立复跑（全部 exit 0；非 ignored 的真实双进程测试按顺序执行）**：
- Tuck build：`cargo build -p tuck --bin tuck --features gateway,access,audit_chain`。
- Tuck core：**341 passed**（327+3+11；8 doc ignored）；Tuck gateway `--all-features`：**158 passed**；`strict_route_tier`：**8 passed**。
- Anaphase `r3_route_binding`：**22 passed**（含上述两条判据 3 单测）；`r3_flowmodus_tuck_e2e`：**3 passed**（真实 Tuck + 真实 Anaphase；本地 FlowModus 契约/路由替身 + 两个本地上游替身 A/B + mock gRPC Mind/Tentacle；全程 loopback，无真实外部调用）。
- 回归：`foundation_main_path` **17 passed / 3 ignored**；`http_reasoning` lib **9 passed**；`model_routing` 单测 **6 passed**（Tuck/gateway 与 Anaphase 受影响专项；未跑 1377s guards、all-targets、Cellrix 全量）。

**独立 E2E（lead 自己跑，证据在 `lead-independent-rerun/e2e-evidence/`）**：
- Turn1 Auto → supplier-a/model-a；Turn2 Manual → supplier-b/model-b；Turn3 无偏好 → `config_default`、`route_call=false`、默认 tier supplier-a，`/api/route` 调用数保持 2。上游命中 A 两次（A 专属合成 key）、B 一次（B 专属 key）；Anaphase 从未直连上游。
- Tuck 链 **9 行**（seq 0..8）：1 条启动 gate probe + 3 request + 3 成功 response + 2 条严格拒绝 response（missing/unknown tier，400；每拒绝 1 条 terminal row、无 request 行）；`tuck --verify-chain` **exit 0、ok=true、records=9、first_break=null**（lead 对交付链与自己复跑链各验一次）。
- 交付报告/证据中同一链行数与字段一致；真实 Tuck 直接拒绝 400 且上游命中不增加；红灯 preflight 与 Tuck 启动拒绝均有真实进程证据与 0 上游/0 审计/SHA 链验证。
- 静态：两仓 `git diff --check` exit 0、`git show --check` 两提交 exit 0、行预算 exit 0、ADR 引用 **524 处**全部解析、5 个新增文件 `rustfmt --check --config skip_children=true` exit 0。
- **未重跑真实外部免费 API/真实模型/真实 FlowModus**（Q4 已定不使用）；真实双进程 E2E 的 FlowModus 为本地契约替身、上游为本地 HTTP 替身、Mind/Tentacle 为 mock gRPC；真实二进制为 Tuck/Anaphase。

## 3. 敏感扫描、卫生与残余（如实）

- **敏感扫描**：lead 扫描归档/报告/计划/ADRs/diff/证据（206 文件），四个本地 FlowModus registry 真实密钥值精确命中 **0**；私钥块、sk-like、GitHub token、JWT 形态均 0。个别“形状”命中为：某测试源码中 `let authorization = ...` 局部变量、既有 README 中一处与 R3 无关的旧文献引用（tracked diff 上下文）、以及测试/证据中用于 E2E 的**合成** key 名称（非真实凭据）；无真实密钥泄漏。Tuck 临时配置在 E2E 中以 redacted 形式保存，含真实 key 的临时配置在测试结束删除。
- **进程/端口/临时目录**：E2E 测试内清理；lead 复跑后检查无本轮 Tuck/Anaphase 残留进程、无遗留临时测试目录；交付报告记录的 `residual-processes.txt` 为空。
- **E2E 运行依赖（非阻塞）**：`r3_flowmodus_tuck_e2e` 为非 ignored 测试，依赖已构建的 `../Tuck/target/debug/tuck`（或 `R3_TUCK_BIN`）且需 `gateway,access,audit_chain`；缺二进制会 fail-fast，不静默跳过。CI/本地需先构建 Tuck 再跑 Anaphase 测试。
- **Preflight 解析器边界**：按行读取 Tuck 配置并跳过含 `upstream_key` 的行，只抽取 strict/tier/base_url；属于受限 TOML 子集（非标准多行数组/内联表等可能 fail-closed 为 `tuck_config_malformed`）；R3 标准配置与 E2E 均通过；配置改动后需重启，无热重载。
- **Tuck 启动放宽**：`strict=true` 且 `upstreams` 非空时允许默认 `gateway.upstream` 为空（`main.rs`）；E2E 仍配置默认 upstream，ADR-0010 未单列该放宽；安全 gate handler 不使用该默认 upstream，未观察到 R2-C2 回归。
- **审计形状**：严格拒绝写 response-only 终态行（无 request 行），ADR-0010 已固定字段与原因；读者应按 `kind=response` + `data.error_class/error_reason` 识别；链验证通过。
- **代码卫生（非阻塞，建议后续）**：`StrictRoute` derive `Debug` 包含 `upstream_key`；当前无日志路径打印且扫描日志无 key，建议后续改 redacted Debug；Tuck README 未补 strict 使用说明（ADR-0010 为参考）。
- **格式与全量门**：修改的既有大文件在 HEAD 基线即非 rustfmt-clean，未做全文件重排；5 个新增文件 rustfmt 通过；未跑 1377s guards、all-targets、Cellrix 全量（按卡与约束）；默认 runtime 仍 legacy；R4/R5 未动。
- **验收边界**：FlowModus 替身（R3 不改 FlowModus；真实 FlowModus 的 3b 另签）；未调用真实外部模型/免费 API/真实 key；没有把本地替身结果声称为真实外部联调。

## 4. 关联状态与下一步

- `Tuck e0ee673`、`anaphase-helix aba390d` 与 `helix-mind` 本验收提交均**未 push**；推送需 Accountable 明确授权。其余四仓 clean 且与远端同步。
- 部署前提：R3 Foundation 使用 `reasoning_route_binding="tuck"` 时必须提供 `tuck_config_path`/同源 Tuck 配置、`route_tier_strict=true`、非空且唯一的 Tuck upstreams、与 FlowModus contract 对齐的 base_url；`up` 自动生成 strict/默认配置仍留 R4。
- 下一步按路线：**R4 默认切换收口**（legacy 旧 runtime 以弃用/归档为主、Tuck access 部署契约、全量门与卫生）；R5 FlowModus 升级仍后置，lead 只报告时机、不开工。
