# REPORT · default-switch-3b 完整真实工具链（GREEN）

- 任务卡日期：2027-01-01；绿色验收运行完成于 2027-01-02 00:02 CST（UTC 2027-01-01T16:02Z）
- 状态：**PASS / GREEN**。新增真实完整工具链 ignored 测试已真实通过：`test result: ok. 1 passed; 0 failed; 0 ignored; 1 filtered out`，`cargo test` exit 0，Tuck 审计链 `0→5` 且 `tuck --verify-chain` exit 0。
- 任务卡：`/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-default-switch-3b-full-real-toolchain-2027-01-01.md`
- 计划：`/Users/jason/Doubao/chats/2026-12-30/new-chat/PLAN-default-switch-3b-full-real-toolchain-2027-01-01.md`
- 证据根目录：`/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/default-switch-3b-full-real-toolchain-2027-01-01/db-evidence/`（根目录是绿色尝试 attempt 5 的原始证据；前期失败尝试归档在 `attempts/attempt-{1,2,3,4}/`）
- 写范围与 git：仅 `anaphase-helix/tests/foundation_real_flowmodus_tuck_e2e.rs` 修改（`+831/-0`，最终 1961 行）；未 commit / push / merge；未改生产代码、配置、registry 或其他五仓。
- 预算：用户追加免费模型总预算到 **50 次**（每分钟 ≤10 次请求；用户于 2027-01-02 更正）。实际累计使用 **13/50**，剩余 **37**；本地 27B 回退 0 次、paid 0 次、mock LLM / mock FlowModus / 本地 safety-audit 均未上路径。

## 1. 最终基线、写范围与六仓状态

| 仓库 | 基线 HEAD（=origin/rs） | 最终 `git status --porcelain` |
|---|---|---|
| `anaphase-helix` | `1c54af58039112478c1cea60efc57a64f113f1c8` | `M tests/foundation_real_flowmodus_tuck_e2e.rs` |
| `Tuck` | `74404fa20c6b290ac49f522c9d79c4c9a061c074` | clean |
| `FlowModus` | `94d5f22fb3d44a59bd23e4535fbf69faa2c24ca2` | clean |
| `helix-tentacle` | `7c94999f8b38e65ab89241f36d3cd7561228d890` | clean |
| `Cellrix` | `c970462d407da8dba184ae7d4f4bb86726ae0d67` | clean |
| `helix-mind` | `18d309f91cb36266bc770f7079c25f2a6e43bff0` | clean |

- `Tuck` 只读仓仅构建真实二进制（未改源码）：`cargo build -p tuck --features gateway,access,audit_chain`，exit 0；构建后 `Tuck` 仍 clean。
- `ci/baseline.toml` / `ci/pits.toml` 未改：`python3 ci/check_line_budget.py` 通过（`tests/` 不在 ratchet 计数范围）。

## 2. 实现与预检

1. **零模型 FlowModus `/api/route` 预检**（不耗模型额度，记录全部在 `preflight/`）：
   - `route-candidates.json`（4 条候选）、`route-candidates-short.json`（7 条短候选）、`route-candidates-attempt3.json`（3 条长候选）、`route-candidates-attempt4.json`（8 条尝试 2.5-flash 候选）、`route-candidates-attempt5.json`（7 条证据感知候选）。
   - 最终采用提示词（attempt 5，无模型调用预检 index 1 选中 `agnes-3.0-flash`）：
     `If tool results are shown, report the numbers series in text. Else call numbers once (args {}).`
   - 每次 route 均为 `mode=auto`、`policy=auto_text_pipeline`、`supplier_id=agnes-ai`、`endpoint_url=https://apihub.agnes-ai.com/v1`、`estimated_cost_usd=0.0`；未手动指定模型。该提示词与 Foundation 的 plan/continue prompt 结构对齐：首轮没有 `Tool evidence` 段落时调用 `numbers` 一次；continuation 出现 `Tool evidence` 后用自然语言回答，从而让真实免费模型稳定只调用一次。
2. **测试夹具**（`anaphase-helix/tests/foundation_real_flowmodus_tuck_e2e.rs`，保留原最小链路 ignored 测试）：
   - 真实 FlowModus `serve`：`GET /api/contract` + `POST /api/route`（auto，`allowed_supplier_ids=["agnes-ai"]`），断言 `tier=free`、`pricing=null`、`capability_tags=["modality:text"]`、`estimated_cost_usd=0.0`、endpoint 为免费上游、route contract digest 与 contract 一致；`route_model` 动态进入 Anaphase 配置与断言，不手挑模型。
   - 仓外 `/tmp` 0600 临时 Tuck 配置（harness 从只读 FlowModus secret 取上游凭据只写入 0600 文件，测试不读取/不打印）：`gateway.enabled=true`、`upstream`=route endpoint、`upstream_key` 注入、临时 Tuck caller key、`audit_path` 指向新鲜审计链、`access_rules_path` 指向单条严格规则 `{"id":"allow-numbers-anaphase","scope":"anaphase","capability":"numbers","effect":"allow"}`、`access_observe_only=false`、`[[gateway.gate_auth_keys]]`（key_id `anaphase-e2e`、principal `anaphase`、allowed_scopes `["anaphase"]`、SHA-256 gate secret）；断言规则文件与配置脱敏证明。
   - 真实 Tentacle：`--plugins-dir /Users/jason/Developer/Jasonmilk/helix-tentacle/fixtures`（真实 `numbers` 等工具），0600 临时 caller keys。
   - 真实 Helix-Mind：独立临时空库（不写记忆、不调用 Remember、不碰真实库）；本次成功运行 `memory_observed` 断言通过（`node_ids=[]`、`degraded=null`）。
   - 真实 Anaphase：显式 `--runtime foundation`、真实 `POST /v1/chat`；`reasoning_endpoint={tuck}/v1`、`reasoning_model=route_model`、`reasoning_max_tokens=256`、`flowmodus_contract_endpoint`；仅通过 env 注入临时 Tuck caller key / 临时 gate token / Tentacle caller key；**不写 `reasoning_api_key`、不设置 `ANAPHASE_SAFETY_AUDIT_URL`**。
   - 成功断言：HTTP 200、`success=true`、`done=true`、非空回复、`model=route_model`、route 为 Tuck `/v1`；journal 精确 1 次 `plan_recorded`（`calls[0].tool=numbers`、`tools=["numbers"]`）、1 次 `memory_observed`、1 次 `safety_checked`（high_risk=false、hitl_outcome=allowed_once、cleared=true、audit_outcome=moved_to_tuck_gate）、1 次 `security_gate_checked`（verdict=pass、permits=true）、1 次 `step_started`/`step_finished`（numbers evidence 含 series）、1 次 `job_completed`；Tentacle `execute tool=numbers` 前后恰好 +1；Tuck 链 0→5 行（2 request+2 response+1 gate），gate 行字段与 trace 对齐；`tuck --verify-chain` exit 0 / ok=true / records=5；清理与脱敏扫描。
3. **仓外 harness**：`db-evidence/run-real-full-toolchain.py`（不落密钥；每次精确运行新测试；读取先前 `attempts/*/call-budget.json` 累计账本；本次已记录 50 次上限与 ≤10 次/分钟限流说明；退出删除临时配置与访问规则；校验链、清理、六仓状态与脱敏扫描；每次 harness 自身不打印凭据）。

## 3. 真实模型调用账本（累计 13/50，剩余 37，GREEN）

聚合账本：`db-evidence/call-budget.json`；每次原始证据：`db-evidence/attempts/attempt-{1,2,3,4}/` 与根目录（attempt 5 成功证据）。

| Attempt | 提示词 / 模型（均 FlowModus auto 预检选中） | 模型请求 | plan / 工具执行 / gate 行 | Tuck 链行数 | `tuck --verify-chain` | live test exit | 结果与具名原因 |
|---|---|---|---:|---:|---:|---|---|---|
| 1 | A：`Use the numbers tool once (args {}) and tell me the result. Do not answer without calling numbers.` / `agnes-3.0-flash` | 2 | 1 / 1 / 1 | 5（2 req+2 resp+1 gate） | exit 0, ok=true, records=5 | 101 | 真实单步链路完整成功；失败是我方夹具断言路径写错（`data.kernel.event.tools` vs `event.calls`），随后已修；调用仍计入预算 |
| 2 | A / `agnes-3.0-flash` | 3 | 1 / 2 / 2 | 8（3+3+2） | exit 0, ok=true | 101 | 模型 continuation 再次调用 `numbers`，执行 2 次；夹具“恰好一次”断言失败（left 2, right 1） |
| 3 | B：`Call numbers once (args {}) and answer with the result. Do not call numbers again.` / `agnes-3.0-flash` | 5 | 1 / 4 / 4 | 14（5+5+4） | exit 0, ok=true | 101 | 模型连续重复 `numbers`，执行 4 次；夹具断言失败（left 4, right 1）；达到当时 10 次上限后停止并报告 blocked |
| 4 | C：`Use the numbers tool once with args {} and then answer with the series it returned in one short sentence.` / `agnes-2.5-flash` | 1 | 0 / 0 / 0 | 2（1 req+1 resp, status 500） | exit 0, ok=true | 101 | `agnes-2.5-flash` 上游首轮返回 HTTP 500（`reasoning_plan_failed: upstream_http_500`），chat `done=false`；消耗 1 次，不再对该模型重试 |
| **5（GREEN）** | **D：`If tool results are shown, report the numbers series in text. Else call numbers once (args {}).` / `agnes-3.0-flash`** | **2** | **1 / 1 / 1** | **5（2 req+2 resp+1 gate）** | **exit 0, ok=true, records=5** | **0** | **1 passed; 0 failed; 0 ignored; 1 filtered out；完整真实链路通过** |

- 累计：`2+3+5+1+2 = 13`，上限 50，剩余 37；本地 27B 回退 0 次；paid 0 次；所有预检 `/api/route` 零模型调用。
- 限流（用户 2027-01-02 更正为 **≤10 次/分钟**）：已按全部 Tuck chain 的 request 行审计 13 次真实模型请求的时间戳（`db-evidence/rate-limit-audit.txt`）：任意 <60s 滑动窗口内最大请求数为 **5 次**（峰值窗口 `2027-01-01T15:43:49Z`–`15:44:01Z`，attempt 3 的 5 次请求），其余 attempt 分别为 2 / 3 / 1 / 2 次且彼此间隔 >1 分钟；attempt 5 的两次请求为 `16:02:22Z` 与 `16:02:25Z`（2 次/分钟）。全程 **符合 ≤10 次/分钟**，无超限请求。
- 用户将预算从 10 追加到 50 后，先以 `agnes-2.5-flash` 试了一次（上游 500，1 次请求），随后采用证据感知提示词 D 在 `agnes-3.0-flash` 上一次通过（2 次请求）；未使用任何替身、手写计划或放水断言。

## 4. Attempt 5（绿色）逐项证据

- `/v1/chat`：HTTP 200、`success=true`、`done=true`、`runtime=foundation`、`model=agnes-3.0-flash`、period `run-a5aa9d6a220a3927-p006b37ce0e000000`、reply `"The numbers series returned: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]."`；route `{mode:"default", policy:"config_default", model_id:"agnes-3.0-flash", endpoint:"http://127.0.0.1:64078/v1", ok:true}`。
- FlowModus auto route：`http://127.0.0.1:64073`，`mode=auto`、`policy=auto_text_pipeline`、`supplier_id=agnes-ai`、`model_id=agnes-3.0-flash`、`endpoint_url=https://apihub.agnes-ai.com/v1`、`tier=free`、`pricing=null`、`estimated_cost_usd=0.0`、`contract_digest=sha256:354cca2da93db37957f91ba79c742fbd7dda342d9527165a3af32e1df9a231ef`。
- journal 关键事件：
  - `model_routed` 1 次；`memory_observed` 1 次（空临时 Mind 库，`node_ids=[]`、`degraded=null`）；
  - `plan_recorded` 1 次：`calls=[{"tool":"numbers","args":{},"expect":"ok"}]`，行级 `tools=["numbers"]`；
  - `safety_checked` 1 次：`tool=numbers`、`high_risk=false`、`hitl_outcome="allowed_once"`、`cleared=true`、`audit_outcome="moved_to_tuck_gate"`；
  - `security_gate_checked` 1 次：`tool=numbers`、`verdict="pass"`、`permits=true`、`presence="installed"`；
  - `step_started` 1 次、`step_finished` 1 次：`evidence_id=run-a5aa9d6a220a3927#0`、`tool=numbers`、`ok=true`、`data={"series":[1,2,3,4,5,6,7,8,9,10]}`（`duration_ms=0`）；`reply_recorded` 1 次、`job_completed` 1 次。
  - 无 `audit_rejected`、无本地 safety-audit 调用证据；`ANAPHASE_SAFETY_AUDIT_URL` 未设置。
- Tentacle：`--plugins-dir /Users/jason/Developer/Jasonmilk/helix-tentacle/fixtures`；日志 `execute tool=numbers` 次数 **0→1（delta=1）**；真实返回 series。
- Tuck 审计链（`tuck-gateway-audit.chain`，单链单写者）：
  - before 0 → after 5：`request` 2 行 + `response` 2 行（两行 `payload.data.status=200`、`payload.data.model=agnes-3.0-flash`、trace_id=period_id）+ `security_gate` 1 行（`job_id=run-a5aa9d6a220a3927-p006b37ce0e000000`、`trace_id=run-a5aa9d6a220a3927-p006b37ce0e000000#0`、`tool=numbers`、`decision=pass`、`observe_only=false`、`http_status=200`）。
  - `tuck --verify-chain`：exit 0，`{"first_break":null,"ok":true,"reason":null,"records":5}`（见 `tuck-verify-chain-after-chat.txt` 与 `tuck-verify-chain-final-harness.txt`）。
- Tuck 临时配置脱敏证明（`tuck-config-sanitized.txt`）：`upstream = "https://apihub.agnes-ai.com/v1"`、`upstream_key_present = true`、`api_key_present = true`、`gateway_enabled = true`、`gate_auth_keys = 1`、`access_observe_only = false`、`access_rules_allow_numbers = true`、`access_rules_default_deny = true`、`config_mode = "0600"`、`access_rules_mode = "0600"`、审计链路径；**不含任何凭据值/hash/配置正文**。访问表实际单条规则 `[{"id":"allow-numbers-anaphase","scope":"anaphase","capability":"numbers","effect":"allow"}]`。
- 限流审计：`rate-limit-audit.txt` 记录 13 次真实模型请求的 Tuck 链时间戳与任意 <60s 窗口最大 5 次（≤10 次/分钟）；`call-budget.json` 含 `rate_limit_audit` 字段（limit_per_minute=10、max=5、compliant=true）。
- 清理：`cleanup.json` 显示 anaphase/Tuck/Tentacle/Mind 四进程已停止、四端口 `ports_closed` 均 true、`temp_caller_keys_removed=true`、`temp_work_dir_removed=true`；`cleanup.txt` 显示临时 Tuck 配置与访问规则删除前 mode=600、临时 secret 目录/配置/规则已删、FlowModus/Tuck 端口释放 true。
- 证据完整性（`FULL_EVIDENCE_FILES`）：flowmodus contract/route、sanitized config、access rules、anaphase config/runtime-info/chat-response/journal、tentacle/tuck/anaphase/mind 日志、verify-chain 输出、scenario-summary、cleanup 全部存在；`cargo-test.log` 为 `1 passed; 0 failed`。

## 5. 历史失败尝试与预算审计

- Attempt 1–3 的失败均在 `attempts/attempt-{1,2,3}/` 保留原始链、日志、journal、响应与清理记录；Attempt 1 单步真实链路完整成功但夹具断言路径写错，`attempts/attempt-1/raw-evidence-validation.txt` 记录 16 项归档数据校验全 PASS（仅作归档校验，不替代 live 测试）。
- Attempt 2/3 真实链路本身也完成（chat 200、gate pass、Tentacle 执行、链增长与验链 exit 0），但模型重复调用 `numbers`，未满足“恰好一次”断言。
- Attempt 4 `agnes-2.5-flash` 上游首轮 500，Tuck 链记录 1 request + 1 response(500)、无 gate/工具执行；chat `done=false`。该次消耗 1 次请求并已入账。
- 用户追加预算后未重置历史计数，累计 13/50 全部真实计入；无 27B 回退、无付费调用、无 mock/手写计划/常量 allow。

## 6. 检查与命令结果

| 命令 / 检查 | 结果 |
|---|---|
| 六仓基线 `git rev-parse HEAD` / `git status --porcelain` | 基线全部匹配且其余五仓 clean；最终仅 `anaphase-helix/tests/foundation_real_flowmodus_tuck_e2e.rs` 为 `M` |
| `Tuck`: `cargo build -p tuck --features gateway,access,audit_chain` | exit 0；仓库 clean |
| `python3 -m py_compile db-evidence/run-real-full-toolchain.py` | exit 0 |
| Attempt 5 harness `./run-real-full-toolchain.py` | exit 0；`cargo test` exit 0；`test result: ok. 1 passed; 0 failed; 0 ignored; 1 filtered out` |
| `tuck --verify-chain <db-evidence/tuck-gateway-audit.chain>` | exit 0；ok=true；records=5；first_break=null |
| `cargo test --test foundation_real_flowmodus_tuck_e2e --no-run` | exit 0 |
| `rustfmt --edition 2021 --check tests/foundation_real_flowmodus_tuck_e2e.rs` | exit 0 |
| `git diff --check` | exit 0 |
| `python3 ci/check_line_budget.py` | exit 0（PASS ratchet held；`tests/` 不计数；8 个过期 waiver 为既有 warning） |
| 1377s `ci/check_guards.py` / `cargo test --all-targets` / Cellrix 全量 | 按卡片限制未运行 |

## 7. 卫生与脱敏扫描

- 测试夹具末段自扫（`collect_files(&evidence)` + `assert_no_secret_in_file`）在 attempt 5 绿色通过时实际执行并通过：覆盖根目录与 `attempts/` 全部证据、检查每次随机 Tuck/gate/Tentacle caller 凭据与认证头字面量。
- Harness attempt 5 扫描：`files_scanned=154`，精确凭据值命中 **0**，auth header/credential assignment 形状命中 **0**（`db-evidence/secret-scan.txt`）。
- 最终交付包复核（`db-evidence/secret-scan-final.txt`）在报告/计划更新后覆盖全部证据 + 报告 + 计划 + 夹具源码（160 个文件，不含扫描结果自身）：已知凭据值精确命中 **0**；通用形状原始命中 1 处，经核定为 harness 中运行时生成临时凭据的赋值表达式（使用 `secrets.token_urlsafe(24)`，无任何凭据值），非泄漏；证据/报告/计划与其余文件形状命中 0。夹具源码自身漏值检测代码中的认证头字面量不计入凭据泄漏。
- 上游凭据来源路径仅记录为只读来源（`FlowModus/flowmodus-rs/registry/.secrets/free-agnes-ai.json`，读取到 harness 内存并写入仓外 0600 临时 Tuck 配置），证据、日志、报告、计划与夹具均无凭据值。

## 8. 结论与交付

- 验收路径全部满足：真实 FlowModus 免费 auto 选路 → 真实 Tuck gateway（0600 仓外临时配置、严格单条 `allow-numbers-anaphase` 访问表、gate auth、上游凭据注入）→ 真实免费模型 `agnes-3.0-flash`（2 次请求：planner + final）→ 真实 Anaphase Foundation `--runtime foundation` `/v1/chat` 200 → 本地 HITL `moved_to_tuck_gate` → Tuck `/v1/security/gate` 唯一策略/审计门 `pass` → 真实 Tentacle `numbers` 恰好执行 1 次 → Tuck 单链 0→5 行且验链 exit 0；空真实 Mind 未退化；无 mock/替身。
- 变更仅停留 `anaphase-helix` 测试夹具工作树，未 commit / push / merge；其余五仓 clean，等待 lead 验收。
