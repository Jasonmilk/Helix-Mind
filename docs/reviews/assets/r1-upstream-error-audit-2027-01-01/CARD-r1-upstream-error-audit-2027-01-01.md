# db-agent 目标卡 · R1：Tuck 上游失败收尾审计 + Anaphase 错误分类（2027-01-01）

- **状态**：**已验收并分仓合入**：`Tuck rs@30a3a24`、`anaphase-helix rs@6c997f0`（2027-01-01）；验收记录：[R1 验收](../../r1-upstream-error-audit-acceptance-2027-01-01.md)。流式、超时与公共响应的残余已披露；R2/R5 不包含在本卡。本卡仅作历史记录。
- **写范围与提交**：唯一可写 `Tuck`（基线 `rs@b2389ce`）与 `anaphase-helix`（基线 `rs@870ecb9`），**两仓改动分开、不得混成一个提交**；lead 验收后分仓提交。不改 `FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`、`helix-mind 8832a4f`。不 commit / push / merge；工作树留待 lead 验收。
- **先读**：[3b 最小真实链路验收](../../default-switch-3b-minimal-real-model-audit-acceptance-2027-01-01.md)、[Tuck ADR-0007 审计词汇](../../../../../Tuck/docs/decisions/ADR-0007-audit-event-vocabulary-lives-in-payload.md)、`Tuck/crates/tuck-gateway/src/gov.rs`、`Tuck/crates/tuck-gateway/src/lib.rs`、`anaphase-helix/src/adapters/http_reasoning.rs`、`anaphase-helix/src/foundation_entry.rs` 以及各仓现有测试/门禁规则。

## 背景（已实证）

3b 最小真实链路一次独立复跑中，Tuck 网关上游连接失败后审计链只有 `request` 行、没有 `response` 行，Anaphase 非流式路径把该错误泛化成 `No content in response`；另一个免费模型 404 也说明非流式路径缺少清晰的 HTTP 状态错误分类。详见验收记录与 lead 复跑证据。**硬件/算法替身不能暴露这类问题，必须用受控失败路径补测。**

## Tuck 必做

1. 在**实际经过审计链的 gateway chat/completions 转发路径**（`gov.rs` 的 governed 路径；不要改无关的纯转发 `lib.rs` handler 充数）：
   - 上游连接/发送失败（例如 connect refused、超时）原本没有 response 行时，必须补写**恰好一条**终态错误审计行；字段使用既有 `kind:"response"`/payload 结构，新增的失败分类字段按 ADR-0007 **只追加、不得改 `AuditRecord` 顶层或冻结字段形状**；若必须改链层/新建 kind 才能表达，停下报告。
   - 上游返回非 2xx（至少覆盖 404、429 及测试可造的 5xx）时，既有 response 行补上具名错误分类与上游 HTTP 状态码；**不得重复追加第二条终态行**，成功路径仍是原来的 request+response。
   - 上游 2xx 但空响应体/无法解析的短 body（非流式至少覆盖）给出具名错误分类，不把坏体伪装成成功；若需要解析才能判定，保持响应返回语义不变，只补有界审计分类。
   - 上游返回 `read` 失败的分支已有 `format!("...{e}")` 错误文本：不得继续把无界/可能含原始上游信息的错误文本直接写入审计；改为有界、脱敏的错误分类与短原因。
2. **错误分类必须有界、脱敏、可诊断**：建议稳定类名如 `upstream_connect_failed`、`upstream_timeout`、`upstream_read_failed`、`upstream_http_404`、`upstream_http_429`、`upstream_empty_body`、`upstream_invalid_body`；不得写原始上游 header、Authorization、API key、完整/超长 body 或 URL 查询串。最终字段名/类名按代码风格与测试锁定，但必须具名、可检索、长度有上限。
3. **流式路径**：优先在共用发送失败位置同时覆盖 stream 与 non-stream；若结构上只能先覆盖非流式，交付报告必须明写流式当前覆盖/未覆盖状态、原因与残余，不能暗示全部覆盖。
4. 用本地受控上游夹具测：连接失败、超时/read 失败（按可行）、404、429、空/坏体、成功；断言失败有具名终态行且仅一条、成功路径无多行、审计链 `tuck --verify-chain` 通过。**不得新增自动重试**、不得改鉴权/凭证注入/路由/上游选择语义；不为了通过测试改弱既有断言或删除成功路径检查。
5. 遵循 Tuck 现有构建/feature 与测试方式（真实审计链至少需要 `gateway,access,audit_chain` 语义）；只跑受影响测试与必要构建，不跑全仓库无关重测。

## Anaphase 必做

1. 修改 `src/adapters/http_reasoning.rs` 的**非流式** `reason()` 路径：先判断 HTTP 状态，再解析正文。非 2xx（至少 404、429、502/503）必须返回具名错误（含上游状态码、短脱敏原因），**不得再报 `No content in response`**，不得回显原始上游 body/header/key/Authorization 或长响应体。
2. 2xx 但 body 无效 JSON、缺 `choices[0].message.content` 或内容为空时，返回具名错误（不要笼统 `No content in response`）；成功路径与正常 content 行为保持不变。
3. 用本地受控 HTTP 夹具补单测：非 2xx（含 JSON 错误体、非 JSON 体）、无效 JSON、缺 content、空 content、正常成功；断言具名错误与无泄漏。不得调用真实外部模型、不得花免费额度。
4. **流式路径不在本单强扩**：交付中明确写明当前 `reason_stream` 的状态检查/错误行为及与本次非流式修复的差异；如顺手发现同类问题，记录但不顺手大改。
5. 不改模型路由/FlowModus/URL/重试策略/默认 runtime；不新增自动重试、冷却表或“第二套审计”。如生产代码行数超行预算，按仓规登记 pit/额度（只做必要最小登记）；新增文件先 seed，不手改 `ratchet.gen.toml`。

## 验收与证据

- 报告：`/Users/jason/Doubao/chats/2026-12-30/new-chat/REPORT-r1-upstream-error-audit-2027-01-01.md`；原始日志：`/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r1-upstream-error-audit-2027-01-01/db-evidence/`。
- 报告含：各仓差异列表、实际命令/退出码、失败路径测试读数、Tuck 审计链（请求+恰好一条具名终态行）与验链、Anaphase 错误映射测试、流式边界、密钥/敏感 body 扫描 0 命中、Tuck/Anaphase 受影响回归、行预算/diff check/rustfmt（适用）、未验证项。
- 只跑受影响专项，不重跑 1377s `ci/check_guards.py`、全量 `cargo test --all-targets`、Cellrix 全量或无关测试。两仓最终改动分开，等待 lead 独立复跑与分仓提交。

## 停止线

- 需要改 Tuck `AuditRecord` 顶层/冻结字段、必须新建审计 kind/ADR、改公共 HTTP 响应语义、改鉴权/路由/凭证注入、或需要改第三仓：停下报告，不擅自扩大。
- 不新增自动重试/冷却/fallback 框架；不引入真实外部 API key 或真实用户数据；不把错误诊断做成另一套审计后端。
- 无法在不弱化断言的前提下证明“失败终态行唯一且审计链可验”、或测试需要真实外部网络才能通过：停下报告，不假绿。

## 5 条短执行铁律

1. **只写 `Tuck` 与 `anaphase-helix`；FlowModus 与其他仓只读；两仓分开，不混改动，不 commit/push。**
2. **只补具名失败审计与错误分类；不加重试、不加重试风暴、不改鉴权/模型路由/网关大架构。**
3. **审计/错误文本必有界脱敏：不落原始 header、key、Authorization、长 body、完整 URL；扫描 0 命中。**
4. **只用本地受控失败夹具与合成数据；不花真实免费额度、不碰真实日常记忆/私有文档。**
5. **只跑 R1 受影响测试与必要静态门；失败具名、证据可核；缺范围/需 ADR/需越界即停，不假绿。**
