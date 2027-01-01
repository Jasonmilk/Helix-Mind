# R1 验收：Tuck 上游失败具名审计收尾 + Anaphase 非流式错误分类（2027-01-01）

- **状态**：`ACCEPTED_AND_MERGED`（两仓分仓本地提交；**未 push**）。本卡仅处理 R1 鲁棒性小修；R2 的后端选型（B/C1/C2）与 R5 的 FlowModus 升级不包含在内。默认 runtime 仍 legacy，完整 3b 工具链/安全审计仍未完成。
- **执行 owner**：db-agent；**独立验收 / 分仓合入 / 证据归档**：lead。
- **目标卡**：[db-agent-handoff-r1-upstream-error-audit-2027-01-01.md](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-r1-upstream-error-audit-2027-01-01.md)（归档副本 [CARD](assets/r1-upstream-error-audit-2027-01-01/CARD-r1-upstream-error-audit-2027-01-01.md)）。
- **合入**：`Tuck rs@30a3a24`（基线 `b2389ce`；2 files，+512 / −11）与 `anaphase-helix rs@6c997f0`（基线 `870ecb9`；4 files，+274 / −8）。其余四仓未改且 clean：`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`、`helix-mind 8832a4f`（本记录提交前）。
- **交付报告**：[REPORT（归档副本）](assets/r1-upstream-error-audit-2027-01-01/delivery/REPORT-r1-upstream-error-audit-2027-01-01.md)；原始证据：[db-evidence](assets/r1-upstream-error-audit-2027-01-01/delivery/assets/r1-upstream-error-audit-2027-01-01/db-evidence/)。

## 验收内容（lead 独立复核）

1. **Tuck（`Tuck rs@30a3a24`）**：只改 governed gateway 审计路径 [gov.rs](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/gov.rs)。上游连接/发送失败（stream 与 non-stream 共用位置）补写**恰好一条**终态 `response` 行；非 2xx 补 `error_class="upstream_http_<code>"`、`error_reason`、`upstream_status`，不重复终态行；非流式 2xx 空/无效 JSON 补具名分类；read 失败的 `error` 改为有界静态文本并补分类；成功路径仍为 request + response 两行。失败分类/原因来自有限静态词表或数字状态码派生，不写原始 upstream header、key、body、完整 URL 或查询串；只向 `payload.data` 追加，未改 `AuditRecord` 顶层、冻结字段形状、鉴权、路由、凭证注入、重试或公共 HTTP 响应。新增 [upstream_error_audit.rs](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/tests/upstream_error_audit.rs)（11 个本地回环测试）。
2. **Anaphase（`anaphase-helix rs@6c997f0`）**：只改 [http_reasoning.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/adapters/http_reasoning.rs) 非流式 `reason()`：先判 HTTP 状态，再读 bytes/解析 JSON；非 2xx、无效 JSON、缺/空/非字符串 content、body 读取失败均返回具名短错误，不再笼统报 `No content in response`；成功路径与 usage 捕获不变；`reason_stream()` 未改。新增 [reasoning_error_classification.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/reasoning_error_classification.rs)（10 个本地回环测试）；`ci/pits.toml` 登记 `R1-UPSTREAM-ERRORS`，`ci/baseline.toml` 将既有 `http_reasoning.rs` fix_window 合并升到 cap 22（实测 449 → 471 NOCL，+9）；未手改 `ratchet.gen.toml`。

## Lead 独立复跑结果

- **Tuck**：`cargo test -p tuck-gateway --all-features --test upstream_error_audit` → **11 passed**；`--test governance_test --test audit_query` → **8 + 7 passed**；`--lib` → **57 passed**；`cargo build -p tuck --bin tuck --features gateway,access,audit_chain` → exit 0。独立产出的 11 条 Tuck 链经 `tuck --verify-chain` **11/11** 通过（每条 2 行，失败场景各有具名 class/状态）。交付的 11 条链另经独立扫描：请求/响应哨兵、合成凭据、URL/回环、Bearer/授权头命中 **0**。
- **Anaphase**：`cargo test --test reasoning_error_classification` → **10 passed**；`cargo test --lib http_reasoning` → **9 passed**；`cargo test --test foundation_main_path` → **5 passed / 1 ignored**；`foundation_real_flowmodus_tuck_e2e` 不带 ignored → **1 ignored**（未触网）。`python3 ci/check_line_budget.py --root .` → exit 0；两仓 `git diff --check` → exit 0；两个新测试文件 `rustfmt --check` → exit 0。两个被修改生产文件在基线 HEAD 与工作树均非 rustfmt-clean（exit 1），未整文件重排。
- **敏感数据**：本单只用本地回环 HTTP 夹具与合成哨兵；没有读取真实凭据、真实记忆或私有数据，没有真实网络/模型调用。lead 独立扫描交付报告与证据 34 文件的已知本地密钥精确值 0、Bearer/Authorization/私钥/sk-like 形态 0；两仓源码/新增文件 diff 的已知密钥与私有文档引用 0；链泄漏扫描 0。
- **证据**：独立测试日志、11 条自跑链与验链汇总在 [lead-independent-rerun](assets/r1-upstream-error-audit-2027-01-01/lead-independent-rerun/)；db-agent 原始证据在 [db-evidence](assets/r1-upstream-error-audit-2027-01-01/delivery/assets/r1-upstream-error-audit-2027-01-01/db-evidence/)。

## 残余 / 未覆盖（接受本卡范围内的披露，不等于全量覆盖）

1. **Tuck 超时**：`is_timeout()` 分类分支存在，但现有网关 HTTP client 未配置 timeout，未制造真实挂起；只实测连接/发送失败与 read 失败。
2. **Tuck 流式未覆盖**：流式中途读取失败分支本身不写终态行；流式 2xx 空/坏 SSE 不分类；客户端提前断开可能只留下 request；流式 429/500 未单造用例（404 已验证同分支）。
3. **Tuck 流式 404 行**：既有 `status:"ok"` 形状保持不变，仅追加 `error_class`/`error_reason`/`upstream_status=404`；不是把旧字段改成数字状态。
4. **公共 502 响应文本**：Tuck 公共响应仍可能包含既有 `reqwest` 展示（含请求地址）；R1 只保证审计字段与 Anaphase 非流式错误文本有界脱敏，未改公共响应语义。
5. **Tuck 2xx 语义性缺 content**：Tuck 对合法 JSON 但缺/空 content 仍记成功；Anaphase 非流式负责具名分类。该差异已记录。
6. **Anaphase 流式现状未改**：`reason_stream` 的非 2xx 原文拼接、JSON fallback 缺/空 content 静默为空、分片错误 raw 文本等仍是残余；若后续要求同等覆盖，需另卡。
7. **未跑全量门禁/真实链路**：未跑 Tuck 全 workspace `--all-features` / `tools/verify.sh`、Anaphase `all-targets` / `check_guards.py`、Cellrix 全量；未调用真实模型/真实上游。完整 3b 工具链与安全审计仍未完成。
8. **R2/R5**：R2 的 B/C1/C2 后端选型仍待 Accountable 决定；Tuck 当前 gateway chat 与 security gate 各持一个 `AuditChain` 实例的并发问题也留待 R2 设计前置。R5 继续后置。

## 关联状态

- R1 两仓提交均在本地，**未 push**；需 Accountable 明确说“同意 push”后，lead 再推送至各自 `origin/rs`。
- 本卡不签完整 3b、不签默认切换；两个残余中，流式覆盖与超时测试缺失建议在后续需要时单独安排，不将其混入 R1 已验收的范围。
