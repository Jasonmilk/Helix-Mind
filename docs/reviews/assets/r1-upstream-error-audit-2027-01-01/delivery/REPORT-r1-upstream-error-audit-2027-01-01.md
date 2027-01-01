# R1 交付报告：Tuck 上游失败收尾审计 + Anaphase 错误分类（2027-01-01）

- **状态**：`IMPLEMENTED / 受影响专项全绿`，等待 lead 独立复跑与**分仓**验收。两仓改动分开；**未 commit / push / merge**。
- **范围**：Tuck governed gateway `POST /v1/chat/completions`（实际经过审计链的 `gov.rs` 路径）的上游失败收尾审计；Anaphase 非流式 `reason()` 的 HTTP 状态/坏体错误分类。**未执行工具、未涉及安全审计适配器、未改默认 runtime、未调用真实模型/外网、未使用真实凭据。**
- **基线**：[`00-baseline.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/00-baseline.txt) — `Tuck b2389ce`、`anaphase-helix 870ecb9`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`、`helix-mind 8832a4f`。仅前两仓有改动，其余四仓 clean。
- **报告/证据**：本报告；原始日志与链见 [`db-evidence/`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/)。

## 1. 各仓差异（分开，不混提交）

### 1.1 Tuck（基线 `rs@b2389ce`）

| 文件 | 状态 | 改动概要 |
|---|---|---|
| [`crates/tuck-gateway/src/gov.rs`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/gov.rs) | 修改（+89 / −11） | 仅 governed 路径：发送/连接失败补恰好一条终态 `response` 行；非 2xx 补具名分类与 `upstream_status`；非流式 2xx 空/坏体补分类；read 失败改为有界脱敏文本；新增 3 个小分类辅助函数。 |
| [`crates/tuck-gateway/tests/upstream_error_audit.rs`](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/tests/upstream_error_audit.rs) | 新增（423 行） | 本地回环原始 HTTP 夹具的 11 个失败/成功对照测试。 |

**没有改**：`AuditRecord` 顶层字段、`tuck-audit` 链层、`ledger::record()` 包装、冻结字段 `kind`/`trace_id`/`data.status`/`data.demap_miss`/`data.session`/`data.caller`/`data.model` 的形状、身份鉴权、路由/上游选择、凭证注入、重试/冷却、公共 HTTP 响应状态/正文/流式转发、无关的纯转发 `lib.rs` handler。**没有新增审计 kind 或 ADR。**

### 1.2 anaphase-helix（基线 `rs@870ecb9`）

| 文件 | 状态 | 改动概要 |
|---|---|---|
| [`src/adapters/http_reasoning.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/adapters/http_reasoning.rs) | 修改（+14 / −5） | 仅非流式 `reason()`：先判 HTTP 状态，再读 bytes / 解析 JSON；非 2xx、无效 JSON、缺/空/非字符串 content、body 读取失败均返回具名短错误。`reason_stream()` **未改**。 |
| [`ci/pits.toml`](/Users/jason/Developer/Jasonmilk/anaphase-helix/ci/pits.toml) | 修改（+5） | 先登记 pit `R1-UPSTREAM-ERRORS`（recorded 2027-01-01）。 |
| [`ci/baseline.toml`](/Users/jason/Developer/Jasonmilk/anaphase-helix/ci/baseline.toml) | 修改（+3 / −3） | 仅把既有 `src/adapters/http_reasoning.rs` fix_window 由 cap 13 合并升到 22、`k_id` 追加 `R1-UPSTREAM-ERRORS`，记录实测 449 → 471 NOCL（+9）。未手改 `ratchet.gen.toml`。 |
| [`tests/reasoning_error_classification.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/reasoning_error_classification.rs) | 新增（252 行） | 本地回环原始 HTTP 夹具的 10 个错误映射与成功对照测试。 |

**没有改**：模型路由、FlowModus、URL/端点、重试策略、默认 runtime、流式 `reason_stream`、其他生产文件；测试文件按仓规不计入行预算。

## 2. Tuck 审计字段设计（ADR-0007：payload 只追加）

所有失败字段只写入 `payload.data`（由既有 `record()` 包装为 `{kind, trace_id, data}`），现有成功路径与失败路径原有字段的形状/类型保持不变：

| 失败位置 | `status` | 既有/新增字段 | 说明 |
|---|---|---|---|
| 上游连接/发送失败（stream + non-stream 共用 `send()` 错误分支） | `502`（既有 read 失败行的网关状态约定） | 新行：`error="upstream send failed"`、`error_class`、`error_reason`、`session`、`caller` | 连接拒绝 → `upstream_connect_failed` / `connect_failed`；超时 → `upstream_timeout` / `send_timeout`；其余发送失败 → `upstream_send_failed` / `send_failed`。**恰好一条**终态行。 |
| 上游返回非 2xx（非流式） | 原有上游状态码（数字；未改） | 既有行追加 `error_class="upstream_http_<code>"`、`error_reason=<canonical short reason>`、`upstream_status=<code>` | 404/429/500 已测；不重复追加第二行。 |
| 上游返回非 2xx（流式） | 原有流式成功形状 `"ok"`（未改；为兼容既有消费者） | 流结束时既有 `response` 行追加 `error_class`、`error_reason`、`upstream_status` | 404 已测；真实 HTTP 码在 `upstream_status`；不重复行。 |
| 上游 2xx 但空响应体（非流式） | 原有上游 `200`（未改） | 既有行追加 `error_class="upstream_empty_body"`、`error_reason="empty_body"`、`upstream_status=200` | 公共响应仍为原有 `200` + `null` 形状；只补审计分类。 |
| 上游 2xx 但非 JSON 短 body（非流式） | 原有上游 `200`（未改） | 既有行追加 `error_class="upstream_invalid_body"`、`error_reason="invalid_json"`、`upstream_status=200` | 同上，公共响应语义不变。 |
| 上游 body read 失败（非流式） | `502`（既有约定） | 既有 `error` 值由无界 raw 改为有界静态 `"upstream read failed"`；追加 `error_class`（`upstream_read_failed`，超时为 `upstream_timeout`）、`error_reason`（`read_failed`/`read_timeout`）、`upstream_status`（已收到的上游状态） | 不再把 `reqwest` 原始错误文本写进链。 |
| 成功（stream / non-stream） | 原样 | 无新键 | 仍为 request + response 两行；成功测试断言无 `error_class`/`error_reason`/`upstream_status`。 |

- 所有失败分类字符串均为有限静态词表，或由**数字状态码**派生的 `upstream_http_<code>`；`error_reason` 为短静态原因（canonical reason 最长在测试内断言有界）。不写入原始上游 header、调用方/上游凭据、原始请求/响应 body、完整 URL 或查询串。
- `status` 的既有类型/含义未改；`upstream_status` 是新键，专门给出非流式/流式都可检索的上游 HTTP 码。`response_payload()` 未改。
- **超时**：发送/读取映射分别包含 `e.is_timeout()` 的具名类；未在测试中实际制造长时间挂起（现有 `GatewayState` 的 HTTP client 没有配置 timeout，本卡不改共享客户端配置，见 §8）。

## 3. Tuck 失败路径测试与审计链

命令：`TUCK_R1_CHAIN_DIR=<db-evidence>/tuck-chains cargo test -p tuck-gateway --all-features --test upstream_error_audit -- --nocapture --test-threads=1` → **11 passed / 0 failed**（[`tuck-r1-test.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-r1-test.log)）。

11 条测试链均由测试写入 [`tuck-chains/`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-chains/)，每条都是 **2 行**：先 `request`、后恰好一条 `response`，两行同一 `trace_id`；汇总见 [`tuck-r1-audit-summary.json`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-r1-audit-summary.json)：

| 场景 | 链文件 | 终态 `status` | `error_class` | `error_reason` | `upstream_status` | 行数 |
|---|---|---|---:|---|---|---:|
| 连接失败（非流式） | `r1-connect-nonstream-50211.jsonl` | 502 | `upstream_connect_failed` | `connect_failed` | — | 2 |
| 连接失败（流式） | `r1-connect-stream-50211.jsonl` | 502 | `upstream_connect_failed` | `connect_failed` | — | 2 |
| 上游 404（非流式） | `r1-http-404-50211.jsonl` | 404 | `upstream_http_404` | `Not Found` | 404 | 2 |
| 上游 429（非流式） | `r1-http-429-50211.jsonl` | 429 | `upstream_http_429` | `Too Many Requests` | 429 | 2 |
| 上游 500（非流式） | `r1-http-500-50211.jsonl` | 500 | `upstream_http_500` | `Internal Server Error` | 500 | 2 |
| 上游 404（流式） | `r1-http-404-stream-50211.jsonl` | `"ok"`（既有形状） | `upstream_http_404` | `Not Found` | 404 | 2 |
| 2xx 空体（非流式） | `r1-empty-body-50211.jsonl` | 200 | `upstream_empty_body` | `empty_body` | 200 | 2 |
| 2xx 非 JSON（非流式） | `r1-invalid-body-50211.jsonl` | 200 | `upstream_invalid_body` | `invalid_json` | 200 | 2 |
| body read 失败（非流式） | `r1-read-failure-50211.jsonl` | 502 | `upstream_read_failed` | `read_failed` | 200 | 2 |
| 成功（非流式） | `r1-success-nonstream-50211.jsonl` | 200 | — | — | — | 2 |
| 成功（流式） | `r1-success-stream-50211.jsonl` | `"ok"` | — | — | — | 2 |

**验链**：测试内每条断言 `tuck_audit::verify_chain` 通过且 `entries == 2`；另外用构建后的真实 CLI 对 11 个链逐一执行 `Tuck/target/debug/tuck --verify-chain <chain>` → **11/11 exit 0，均 `ok:true`、`records:2`**（[`tuck-verify-chain-summary.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-verify-chain-summary.txt)）。

**敏感内容**：测试 `assert_chain_clean` 对每个链断言不含请求 body 哨兵、上游响应 body 哨兵、URL 查询哨兵、调用方/上游合成凭据、回环地址、URL scheme、鉴权头字面量；11 条链扫描 **0 命中**（见 [`sensitive-scan.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/sensitive-scan.txt) 与 `tuck-r1-audit-summary.json`）。

**受影响回归**：
- `cargo test -p tuck-gateway --all-features --test governance_test --test audit_query` → **8 + 7 passed**，exit 0（[`tuck-gateway-regression.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-gateway-regression.log)）。
- `cargo test -p tuck-gateway --all-features --lib` → **57 passed**，exit 0（[`tuck-gateway-lib-tests.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-gateway-lib-tests.log)）。
- `cargo build -p tuck --bin tuck --features gateway,access,audit_chain` → exit 0（[`tuck-build.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-build.log)）。
- 未跑全 workspace `--all-features` / `tools/verify.sh` / 全量无关测试（按卡）。

## 4. Anaphase 非流式错误映射与测试

`reason()` 现在的顺序是：`post_chat` → **status** →（非 2xx 直接返回）→ `bytes()` → JSON 解析 → `capture_meta` → content 判定。失败原因不超过约 50 字符；测试断言长度 ≤ 160，且不包含上游响应 body、上游响应 header、合成 key 哨兵、旧笼统文案。

| 输入 | 返回错误（`Err(String)`） |
|---|---|
| 404 + JSON 错误体 | `upstream_http_404: Not Found` |
| 429 + 非 JSON 文本体 | `upstream_http_429: Too Many Requests` |
| 502 + 成功形状 body | `upstream_http_502: Bad Gateway`（**状态优先**，不采用 body content） |
| 503 + 空 body | `upstream_http_503: Service Unavailable` |
| 200 + 无效 JSON | `upstream_invalid_json: invalid JSON body` |
| 200 + 缺 content（`{}` / 空 choices / 空 message） | `upstream_missing_content: content missing` |
| 200 + `content:""` | `upstream_empty_content: content empty` |
| 200 + `content:null` | `upstream_invalid_content: content not a string` |
| 200 + body 读取截断 | `upstream_read_failed: body read failed` |
| 200 + 正常 JSON/content | `Ok("ok")`，并照旧捕获 model/usage |

命令：`cargo test --test reasoning_error_classification` → **10 passed / 0 failed**（[`anaphase-reasoning-error-tests.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-reasoning-error-tests.log)）。

**受影响回归**：
- `cargo test --lib http_reasoning` → **9 passed**（392 filtered out），exit 0（[`anaphase-reasoning-unit-tests.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-reasoning-unit-tests.log)）。
- `cargo test --test foundation_main_path` → **5 passed / 0 failed / 1 ignored**，exit 0（[`anaphase-foundation-main-path.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-foundation-main-path.log)）。
- `cargo test --test foundation_real_flowmodus_tuck_e2e`（不带 ignored）→ **0 passed / 1 ignored**，exit 0（[`anaphase-real-fixture-nonignored.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-real-fixture-nonignored.log)；未触发真实网络/真实模型）。
- 未跑全量 `all-targets`、Cellrix 全量、`check_guards.py`（按卡）。

所有测试夹具只监听本机回环随机端口；不访问外部网络、不读取真实密钥或记忆库。

## 5. 流式路径覆盖与边界（不暗示全量覆盖）

### 5.1 Tuck

- **已覆盖（共用发送失败位置，stream + non-stream）**：`req.send()` 失败在分流之前处理，两条路径都写**恰好一条**请求 + 终态响应行；链 `r1-connect-nonstream` / `r1-connect-stream` 已验证。
- **非 2xx 流式（已覆盖 404）**：流正常结束时，既有 response 行保留 `status:"ok"` 原形状，同时追加 `error_class=upstream_http_404`、`error_reason`、`upstream_status=404`；无第二条行。429/500 流式走同一个数字派生分支，未单独造流式用例。
- **未覆盖/未改（明确边界）**：
  1. **流式上游中途 `Some(Err(e))`**：该分支只把错误透传给客户端，**本身不写终态 response 行**（若消费者继续轮询到 `None`，既有代码才可能落终态行；正常消费者收到流错误即结束）。R1 未改；非流式 read 失败已覆盖并有界脱敏。
  2. **流式 2xx 空体/坏 SSE**：流式不做 JSON/SSE 解析，仍按原逻辑记成功终态；仅非流式覆盖空/无效 JSON 分类（卡要求“非流式至少覆盖”）。
  3. **客户端提前断开流**：终态行只在流走到结束（`None`）时写；提前断开可能只有 request 行。这是既有流式结构边界。
  4. **超时**：代码含 `is_timeout()` 分支，但本卡未制造真实挂起；不为此改 `GatewayState` 共享 HTTP client 配置。

### 5.2 Anaphase（`reason_stream` 未改，仅记录现状）

- `reason_stream` **已有** `!resp.status().is_success()` 检查；但非 2xx 时读 `resp.text()` 并返回 `gateway {status}: {text}`，**仍把无界/未脱敏的上游响应文本拼入错误**，且不是具名分类。这是与本卡非流式修复的差异，**未在本单修复**。
- 2xx 但 `content-type` 非 SSE 的 JSON fallback：解析失败时仍映射 `e.to_string()`；`choices[0].message.content` 缺失或为空时 `unwrap_or("")`，**不会报具名错误**，可能返回空串成功。
- SSE 分片读取失败：`chunk.map_err(|e| e.to_string())?`，仍透传原始错误；SSE 只解析合法 `data:` JSON，非法/空 delta 被跳过；未补“缺 content/空 content”具名错误。
- 流式成功路径与流式原有单测（`reason_stream_*`、`stream_usage_*`）未改动并通过。
- 如后续要求流式同样有界脱敏/具名错误，需另开卡（会改变现有流式错误文本/语义，超出 R1 停止线）。

## 6. 实际命令、退出码与失败/重跑

| 命令 | 结果 |
|---|---|
| Tuck：`cargo test -p tuck-gateway --all-features --test upstream_error_audit -- --nocapture --test-threads=1` | **11 passed**，exit 0 |
| Tuck：`cargo test -p tuck-gateway --all-features --test governance_test --test audit_query` | **8 + 7 passed**，exit 0 |
| Tuck：`cargo test -p tuck-gateway --all-features --lib` | **57 passed**，exit 0 |
| Tuck：`cargo build -p tuck --bin tuck --features gateway,access,audit_chain` | exit 0 |
| Tuck：`tuck --verify-chain` × 11 | 11/11 exit 0，`records:2`、`ok:true` |
| Anaphase：`cargo test --test reasoning_error_classification` | **10 passed**，exit 0 |
| Anaphase：`cargo test --lib http_reasoning` | **9 passed**，exit 0 |
| Anaphase：`cargo test --test foundation_main_path` | **5 passed / 1 ignored**，exit 0 |
| Anaphase：`cargo test --test foundation_real_flowmodus_tuck_e2e` | 0 passed / 1 ignored，exit 0 |
| Anaphase：`python3 ci/check_line_budget.py --root .` | **exit 0（PASS）** |
| `git -C Tuck diff --check` / `git -C anaphase-helix diff --check` | 均 exit 0 |
| `rustfmt --check` 两个新增测试文件 | 均 exit 0 |
| 修改的生产文件 rustfmt 状态 | 同文件在基线 HEAD 与工作树均 exit 1（legacy 非 rustfmt-clean，未整文件重排） |

**失败/重跑**：
- Tuck 功能测试无失败；新增 11 tests 在首次运行与格式化后复跑均全绿。
- Anaphase 生产代码改动后第一次行预算检查 **FAIL**：`http_reasoning.rs 449 -> 471 (with a +13 fix allowance)`；按仓规先在 `ci/pits.toml` 登记 `R1-UPSTREAM-ERRORS`，再把同文件既有 fix_window 合并为 `cap=22, k_id=K16-M16,R1-UPSTREAM-ERRORS`；复跑 **PASS**（471 = 449 + 22）。初始失败只在终端出现过，未另存原始日志；最终检查日志见 [`anaphase-line-budget.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-line-budget.log) 与 [`static-gates.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/static-gates.txt)。
- Anaphase 测试中的合成 key 哨兵改为非真实 key 前缀的哨兵形态后复跑 10 passed（避免合成哨兵被误认成真实 key）；生产代码未变。

## 7. 密钥、敏感 body 与私有数据

- **本单没有读取真实凭证、真实记忆、私有文档或用户数据**；全部测试为本地回环原始 HTTP 夹具，凭据/对象仅是源码中的合成哨兵。没有引入真实 API key、上游 key 文件、`.secrets` 读取或外部请求。
- **运行时审计/错误输出扫描**：`scan-sensitive.py` 扫描 **27 个文件**（11 条 Tuck 审计链、运行/测试日志、汇总、`01-commands-results.txt`、本报告），查找请求/响应 body 哨兵、合成 header/key/URL 哨兵、鉴权头/URL/回环/key 形态 → **`synthetic_sensitive_marker_hits=0`、`auth_header_or_url_or_key_shape_hits=0`、`result=PASS`**（[`sensitive-scan.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/sensitive-scan.txt)；脚本排除自身与带源码 diff 的 rustfmt 日志）。
- Tuck 测试的 `assert_chain_clean` 对每个链独立断言 0 敏感命中；Anaphase 测试的 `assert_bounded_and_no_leak` 对每个错误文本断言 0 哨兵泄漏、0 旧 `No content in response`、长度有界。
- 新增测试源码含合成哨兵常量（不是真实凭据）；这是测试断言的一部分，不属于运行时输出或证据包泄漏。Tuck 公共失败响应正文仍沿用既有 `reqwest` 错误展示（可能带请求地址），本卡按“不改公共 HTTP 响应语义”停止线保持原样；有界脱敏落在审计字段和 Anaphase 非流式错误文本上。

## 8. 未验证 / 残余（显式）

1. **Tuck 超时**：发送/读取的 `upstream_timeout` 分类分支已实现，但未在测试中诱导真实超时；现有网关 HTTP client 没有 timeout 配置，本卡不修改共享客户端语义。连接失败和 read 失败已实测。
2. **Tuck 流式未覆盖项**：中途读取失败分支本身不写终态行；流式 2xx 空/坏体不分类；客户端提前断开可能无终态行；流式 429/500 未单独构造（404 已测同一分支）。见 §5.1。
3. **Tuck 2xx 语义性坏体**：合法 JSON 但缺 `choices[0].message.content` 或 content 为空，Tuck 仍按“可解析 JSON”记成功；该语义由 Anaphase 非流式 `upstream_missing_content` / `upstream_empty_content` 分类。Tuck 仅分类空字节与无效 JSON。
4. **Tuck 公共 502 响应文本**：既有 `upstream unreachable: {e}` / `upstream read error: {e}` 正文保留（不改公共响应语义）；其中 `e` 是底层 `reqwest` 展示，可能含请求地址；R1 的审计字段不写原始错误。若需公共响应同样脱敏，属公共语义变更，需另裁/另卡。
5. **Anaphase 流式现状**：`reason_stream` 的非 2xx 原文拼接、JSON fallback 缺/空 content 静默为空、分片错误 raw 文本等未修（§5.2）；未新增流式测试锁定旧行为。
6. **未跑全量门禁**：按卡未跑 Tuck 全 workspace `--all-features` / `tools/verify.sh` / `check_guards.py` / Anaphase `cargo test --all-targets` / Cellrix 全量；仅跑受影响专项与静态门。
7. **无真实网络/真实模型验证**：本卡明确只用本地夹具，未联系真实上游；真实链路的上游失败收尾行为由本地连接拒绝、截断、404/429/500 夹具模拟。
8. **仓状态**：两仓改动分开；未 commit/push/merge；lead 需按仓分别验收提交。Tuck 无对应行预算门；Anaphase 仅必要的 pit/fix_window 登记。

## 9. 证据索引

- 基线/命令/差异：[`00-baseline.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/00-baseline.txt)、[`01-commands-results.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/01-commands-results.txt)、[`diff-summary.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/diff-summary.txt)
- Tuck 测试/链：[`tuck-r1-test.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-r1-test.log)、[`tuck-r1-audit-summary.json`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-r1-audit-summary.json)、[`tuck-verify-chain-summary.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-verify-chain-summary.txt)、[`tuck-chains/`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-chains/)
- Tuck 回归/构建：[`tuck-gateway-regression.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-gateway-regression.log)、[`tuck-gateway-lib-tests.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-gateway-lib-tests.log)、[`tuck-build.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/tuck-build.log)
- Anaphase 测试：[`anaphase-reasoning-error-tests.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-reasoning-error-tests.log)、[`anaphase-reasoning-unit-tests.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-reasoning-unit-tests.log)、[`anaphase-foundation-main-path.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-foundation-main-path.log)、[`anaphase-real-fixture-nonignored.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-real-fixture-nonignored.log)
- 静态门/格式：[`static-gates.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/static-gates.txt)、[`anaphase-line-budget.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/anaphase-line-budget.log)、[`diff-check-status.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/diff-check-status.log)、[`rustfmt-tuck-gov.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/rustfmt-tuck-gov.log)、[`rustfmt-anaphase-http-reasoning.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/rustfmt-anaphase-http-reasoning.log)、[`rustfmt-baseline-tuck-gov.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/rustfmt-baseline-tuck-gov.log)、[`rustfmt-baseline-anaphase-http-reasoning.log`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/rustfmt-baseline-anaphase-http-reasoning.log)
- 敏感扫描：[`scan-sensitive.py`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/scan-sensitive.py)、[`sensitive-scan.txt`](assets/r1-upstream-error-audit-2027-01-01/db-evidence/sensitive-scan.txt)
