# default-switch-3b 最小真实链路验收：FlowModus 免费自动选路 + 真实模型 + Tuck 网关审计（2027-01-01）

- **状态**：`ACCEPTED_AND_MERGED`（**仅签“最小真实文本链”**：真实 FlowModus auto 免费选路 + 真实 Tuck gateway 上游凭证注入/审计链 + 真实免费模型 + 真实 Anaphase Foundation 文本 HTTP。**不签完整 3b 工具链/安全审计、不签默认切换、未 push**）。
- **执行 owner**：db-agent；**独立验收 / 合入**：lead。
- **目标卡**：[db-agent-handoff-default-switch-3b-minimal-real-model-audit-2027-01-01.md](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-default-switch-3b-minimal-real-model-audit-2027-01-01.md)（归档副本 [CARD](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/CARD-default-switch-3b-minimal-real-model-audit-2027-01-01.md)）。
- **合入**：`anaphase-helix rs@870ecb9`（基线 `aa00d85`；1 file，+1130；仅新增 ignored 真栈夹具 [foundation_real_flowmodus_tuck_e2e.rs](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_real_flowmodus_tuck_e2e.rs)，无生产代码改动）。只读五仓未改且 clean：`Tuck b2389ce`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`、`helix-mind aa92771`（本记录提交前）。
- **交付报告**：[REPORT（归档副本）](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/delivery/REPORT-default-switch-3b-minimal-real-model-audit-2027-01-01.md)；原始证据：[db-evidence](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/delivery/assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/)。

## 验收内容（lead 独立复核）

1. **FlowModus 真实自动选路（非 stub）**：真实 `flowmodus serve --port 60053`，`POST /api/route` `mode=auto` + `allowed_supplier_ids=["agnes-ai"]` + 无害 `hi` → `agnes-ai / agnes-3.0-flash / https://apihub.agnes-ai.com/v1`，`estimated_cost_usd=0.0`；contract 中 `tier=free`、`pricing=null`、`capability_tags=["modality:text"]`。lead 独立复跑得到同一选路；未改 FlowModus registry，未触达 paid 模型。
2. **真实 Tuck gateway 与上游凭证注入**：真实 Tuck 进程（`gateway,access,audit_chain` features），上游为 FlowModus 返回的免费端点；上游 key 只从仓库外 0600 临时 Tuck 配置读取并注入（测试后删除），Anaphase config 不含 `reasoning_api_key`，上游 key 不进入 Anaphase、测试夹具、日志、报告或证据；Anaphase 只拿到内存注入的合成 Tuck 调用凭据。
3. **真实审计链**：Tuck 网关审计链 `0 → 2 → 4` 行；`tuck --verify-chain` 在 2 行与 4 行时均 `ok:true`；chat trace 与 usage-proof trace 各含 request + response，response `status=200`、`model=agnes-3.0-flash`。lead 对交付链与第二次独立复跑链各自验链通过。
4. **真实 Anaphase Foundation 文本请求**：`--runtime foundation`，`POST /v1/chat` `{"message":"hi"}` → HTTP 200、`success=true`、`done=true`、`reply="Hi! How can I help you today?"`、`model=agnes-3.0-flash`、`runtime=foundation`。真实 Mind 独立临时库写入合成非空记忆并在 `memory_observed` 中出现；Tentacle 真实进程、空的工具目录；journal 无 plan/round/safety/gate/tool 事件（本卡未执行工具）。真实 usage 由同模型经同一 Tuck gateway 的第二次请求证明（prompt 4172 / cached 4096 / completion 11）。
5. **密钥与私有数据边界**：db-agent 交付扫描 104 文件为 0/0；lead 独立以全部 4 个 FlowModus `.secrets` key 精确值 + Authorization/Bearer/credential assignment/私钥块/sk-like 形态扫描归档与验收记录 171 文件，全部 0 命中；归档无临时 Tuck 配置或密钥文件。归档中仅 CARD 与 REPORT 各有一处对私有文档文件名的禁令式短引用，无正文；测试只用合成记忆与合成凭据。
6. **真实请求预算**：db-agent 报告记录 5 次（4 次可核证据 + 1 次未留原始日志的诊断；关闭消息写 4 次，存在轻微计数不一致），lead 独立复跑 3 次（1 次失败 + 2 次成功），合计 8 次 ≤ 10；本地 `qwen3.8-27b` 回退 0 次；无相同请求 retry loop。

## Lead 独立复跑与门禁

- **第一次独立复跑：FAILED（exit 101）**。FlowModus 选路与 Tuck 启动正常；Tuck→上游连接失败，只留下 request 审计行，Anaphase 返回 `reasoning_plan_failed: No content in response`；与 db-agent 记录 attempt-1 同类，未改代码、未假绿。证据：[attempt-1-upstream-connect-failure](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/lead-independent-rerun/attempt-1-upstream-connect-failure/)。
- **第二次独立复跑：PASSED（exit 0，2.81s）**。FlowModus `agnes-ai / agnes-3.0-flash`；Tuck 审计 `0→2→4`，两次验链 exit 0；Anaphase `/v1/chat` HTTP 200、`success=true`、真实回复与同模型 usage。证据：[attempt-2-passed](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/lead-independent-rerun/attempt-2-passed/)。
- `cargo test --test foundation_main_path`（lead 独立）→ **5 passed / 0 failed / 1 ignored**，exit 0（55.20s）。
- `cargo test --test foundation_real_flowmodus_tuck_e2e`（不带 ignored，lead 独立）→ **0 passed / 0 failed / 1 ignored**，exit 0。
- `python3 ci/check_line_budget.py --root .`（未跟踪与已暂存）→ exit 0；`rustfmt --check` 新夹具、`git diff --check`、暂存 diff check → exit 0；入库后行预算仍通过（测试文件按 `is_test_path` 不计入预算）。
- 按卡**未跑** 1377s `ci/check_guards.py`、`cargo test --all-targets`、Cellrix 全量或其他无关全量。日志见 [gates](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/lead-independent-rerun/gates/)。

## 残余 / 未覆盖（显式）

1. **完整 3b 未签**：未执行任何工具；`ANAPHASE_SAFETY_AUDIT_URL` 工具前安全审计真实服务仍缺，不能用本次最小文本链证明工具链或真实安全审计已接通。
2. **Anaphase 未逐 Turn 自行调用 FlowModus**：真实 `/api/route` auto 由测试夹具发起，模型取自响应后注入 Anaphase；Anaphase journal 记录 `mode=default / policy=config_default / supplier_id=null`。现有单 credential 边界要求 `reasoning_endpoint` 匹配 FlowModus contract 的供应商 endpoint，而本卡把 `reasoning_endpoint` 指向 Tuck gateway，因此逐 Turn FlowModus 路由再经 Tuck 仍未验证；需另立卡，不硬改多模型路由框架。
3. **免费上游不稳定**：`agnes-2.5-pro-alpha` 在 contract 中声明 free，但部分 auto 提示下上游 HTTP 404；lead 第一次独立复跑另见一次 Tuck→上游连接失败，重跑通过。当前只证明链路可通，不证明免费 API 持续可用；这是外部后端可用性/路由健康问题，需在 FlowModus 后续连接/可用性工作中处理，不能通过重试风暴掩盖。
4. **usage 证明方式**：Foundation HTTP 响应不回传 usage；usage 来自同模型经同一 Tuck gateway 的第二次真实请求，不是伪造或估算。
5. **测试边界**：`/v1/chat` 使用现有 loopback `ANAPHASE_CAP_HTTP_ALLOW_UNAUTHENTICATED=1`；Tuck gateway 与 Tentacle caller key 鉴权只走了成功路径；B17 governance 为 `indeterminate`（未把含上游 key 的 Tuck 配置路径交给 Anaphase）；未单独验证无/错凭据 401 分支。
6. **身份/数据边界**：Tentacle 空工具目录、`gene_lock_not_configured` 身份降级；真实 Mind 是独立临时库与合成节点，不使用真实日常记忆或私有文档。
7. **未做**：默认 runtime 仍 legacy，旧内核未归档；全量 `all-targets`/`check_guards.py` 未重跑（按卡与既有工程债）；未 push。

## 结论

本卡仅签收 **“最小真实文本链”** 并通过 lead 独立复跑（含一次上游连接失败与一次重跑通过，均如实归档）。`anaphase-helix rs@870ecb9` 已本地合入；`helix-mind` 的验收记录与证据随本记录提交。**不得据此宣称完整 3b、真实安全审计、工具执行或默认切换完成。**
