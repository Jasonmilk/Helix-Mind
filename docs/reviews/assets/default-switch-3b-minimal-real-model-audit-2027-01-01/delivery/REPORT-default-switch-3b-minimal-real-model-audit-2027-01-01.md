# default-switch-3b 最小真实链路交付报告：FlowModus 免费自动选路 + 真实模型 + Tuck 网关审计（2027-01-01）

- **状态**：`IMPLEMENTED / 最小真实文本链 E2E PASS`（真实 Free 模型请求 2 次成功；`cargo test` 1 passed），**等待 lead 独立验收与是否合入**。
- **唯一签收范围**：真实 `FlowModus serve` auto 免费选路 → 真实 Tuck gateway（上游 key 仅由仓库外 0600 临时配置持有）→ 真实免费模型 → 真实 Tuck gateway 审计链增长/验链 → 真实 Anaphase Foundation HTTP `/v1/chat` 文本请求。**未执行任何工具**，因此**未覆盖** Foundation 的 `ANAPHASE_SAFETY_AUDIT_URL` 工具前安全审计适配器；**未签收完整 3b 工具链、真实安全审计、默认切换或旧内核归档**。
- **写范围**：唯一可写仓 `anaphase-helix rs@aa00d85`；新增一个 ignored 真实链路夹具（未跟踪），**未改生产代码、未改配置/registry、未 commit/push/merge**。其余五仓只读且 clean：`Tuck b2389ce`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`、`helix-mind aa92771`。Tuck 只做了 feature 构建（`target/` 产物，源码树 clean）。

## 1. 交付物

| 交付物 | 位置 | 说明 |
|---|---|---|
| 真实链路夹具 | [`anaphase-helix/tests/foundation_real_flowmodus_tuck_e2e.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/foundation_real_flowmodus_tuck_e2e.rs) | 新增；`#[ignore]`；驱动真实 FlowModus/Tuck gateway/Mind/Tentacle/Anaphase，无 mock LLM、无 mock FlowModus |
| 外部 harness（含密钥配置生命周期） | [`run-real-chain.py`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/run-real-chain.py) | 读取 FlowModus `.secrets` 到内存，写仓库外 0600 Tuck 配置，测试后删除；脚本内无密钥值 |
| 报告后密钥扫描 | [`scan-key-hygiene.py`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/scan-key-hygiene.py) | 报告生成后复扫证据、报告、新夹具 |
| 原始证据 | [`db-evidence/`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/) | 最终成功 run 在根目录；attempt-1/2/3 原样归档 |

未改任何生产代码、默认 runtime、FlowModus registry 或安全审计服务。

## 2. 最终真实链路（根证据）

### 2.1 真实 FlowModus auto 免费选路

真实 `flowmodus serve --port 60053`（`FlowModus 94d5f22`，非 stub）。夹具调用 `POST /api/route`：

```json
{"mode":"auto","query":"hi","requirements":{"allowed_supplier_ids":["agnes-ai"]}}
```

真实响应（[`flowmodus-route.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/flowmodus-route.json)）：

| 字段 | 值 |
|---|---|
| mode / policy | `auto` / `auto_text_pipeline` |
| supplier_id | `agnes-ai` |
| model_id | **`agnes-3.0-flash`** |
| endpoint_url | `https://apihub.agnes-ai.com/v1` |
| estimated_cost_usd | `0.0` |
| contract_digest | `sha256:354cca2da93db37957f91ba79c742fbd7dda342d9527165a3af32e1df9a231ef`（与同时刻 `/api/contract` 的 `registry_digest` 相同） |

同一份真实 contract 中该模型声明（[`flowmodus-contract.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/flowmodus-contract.json)）：`tier = "free"`、`pricing = null`、`capability_tags = ["modality:text"]`。**没有修改 FlowModus registry，没有考虑 paid 模型。**

**实际调用模型与此结果一致**：

- Anaphase `/v1/chat` 响应 `model = "agnes-3.0-flash"`，`route.model_id = "agnes-3.0-flash"`；
- 内核 journal `model_routed.observation.model_id = "agnes-3.0-flash"`、`endpoint = "http://127.0.0.1:53902/v1"`；
- Tuck 审计 response 记录 `model = "agnes-3.0-flash"`、`status = 200`；
- 同一 Tuck gateway 的直接 usage 证明响应 `model = "agnes-3.0-flash"`。

> 说明：`hi` 是最终采用的无害极短文本提示。此前夹具用 `只回复 OK [ds3bmem<随机>]` 时，真实 auto 选到 `agnes-2.5-pro-alpha`，而上游对同一次选路先后表现为连接失败（attempt-1）与 HTTP 404（attempt-2）（详见 §4 尝试历史）。没有手挑模型：最终模型完全来自本次真实 auto 响应。纯选路探测记录在 [`flowmodus-route-probes.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/flowmodus-route-probes.txt)，其中 `hi → agnes-3.0-flash` 也与 lead 此前短查询观察到的一致。

### 2.2 真实 Tuck gateway 与临时配置

- 真实 Tuck 进程（`Tuck b2389ce`，以 `gateway,access,audit_chain` features 构建）监听 `127.0.0.1:53902`（[`tuck.stdout.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck.stdout.log)）。
- 上游 = FlowModus 返回的 `https://apihub.agnes-ai.com/v1`；(`tuck-config-sanitized.txt` 记录 `upstream`、`upstream_key_present = true`、`api_key_present = true`、`config_mode = "0600"`)。
- 临时 Tuck 配置由 harness 写在**所有仓库之外**的 `/tmp` 0700 目录内，文件 mode 0600；`upstream_key` 来自 `FlowModus/flowmodus-rs/registry/.secrets/free-agnes-ai.json` 的只读内存读取，**值从未打印、未进入仓库/报告/日志/证据/Anaphase 配置**。测试结束后文件已删除（[`cleanup.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/cleanup.txt)）。
- Tuck 调用方鉴权启用（`api_key` 为随机合成 Tuck 调用凭据）；`/v1/security/gate` 的 caller key 表也配置了合成 key（本卡没有工具执行，只经过现有 `gate_ok` 的 GET 路由探针）。

### 2.3 真实 Tuck 审计链增长与验链

审计链：[`tuck-gateway-audit.chain`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-gateway-audit.chain)（最终 run）。

| 检查点 | 行数 | 验链结果 |
|---|---:|---|
| Tuck 启动后、请求前 | 0 | — |
| Anaphase `/v1/chat` 一次文本请求后 | **2** | `tuck --verify-chain` → `ok:true`、`records:2`、exit 0（[`tuck-verify-chain-after-chat.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-verify-chain-after-chat.txt)） |
| 同模型直接经 Tuck 的 usage 证明请求后 | **4** | `tuck --verify-chain` → `ok:true`、`records:4`、exit 0（[`tuck-verify-chain-after-direct.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-verify-chain-after-direct.txt)、[`tuck-verify-chain-manual.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-verify-chain-manual.txt)） |

两条 trace 各含 `request` + `response` 两行，`trace_id` 关联完整：
- chat trace `run-08ba5f07b55ec3da-p006b377694000000`（= Anaphase `period_id`）：request `action=forward`、`destination=external`、`messages=2`（system/user 均 `pass`）；response `status=200`、`model=agnes-3.0-flash`、`demap_miss=0`。
- usage proof trace `ds3b-usage-proof-c8a2db57b2a141f48002a5dc2baf06ac`：同模型直接经 Tuck 的 request/response，`status=200`。

### 2.4 真实 Anaphase Foundation `/v1/chat` 文本请求

真实 `anaphase` 进程用 `--runtime foundation` 启动；`/v1/runtime/info` 返回 `runtime = "foundation"`（[`anaphase-runtime-info.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase-runtime-info.json)）。配置中 `reasoning_endpoint = "http://127.0.0.1:53902/v1"`（Tuck gateway）、`reasoning_model = "agnes-3.0-flash"`、`reasoning_max_tokens = 32`、`flowmodus_contract_endpoint = "http://127.0.0.1:60053"`；**`reasoning_api_key` 不在配置文件里**，由环境变量注入随机合成 Tuck 调用凭据（[`anaphase-config.toml`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase-config.toml)）。

真实 HTTP 请求 `POST /v1/chat`，body `{"message":"hi"}`（1 次请求，无工具执行），响应（[`anaphase-chat-response.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase-chat-response.json)）：

| 字段 | 值 |
|---|---|
| HTTP / runtime | `200` / `foundation` |
| status / success / done | `completed` / `true` / `true` |
| reply | **`Hi! How can I help you today?`**（非空） |
| model | `agnes-3.0-flash` |
| route | `mode=default`、`policy=config_default`、`model_id=agnes-3.0-flash`、`endpoint=http://127.0.0.1:53902/v1`、`ok=true` |
| memory | `nodes=1`、`memory_node_ids=["17dbf4f8-9645-43b7-b75b-40fbbc5390c9"]` |

真实 journal（[`anaphase-chat-journal.jsonl`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase-chat-journal.jsonl)）事件种类：`job_started`、`input_recorded`、`identity_assembled`、`checkpointed`、`model_routed`、`memory_observed`、`reply_recorded`、`ledger_recorded`、`job_completed`。**没有** `plan_recorded`、`round_planned`、`safety_checked`、`security_gate_checked`、`step_started`、`step_finished`；确认无工具计划/执行，也没有触发安全审计。

真实 Helix-Mind（临时独立库、临时 schema/events）中写入并查询到合成非空记忆：节点 `17dbf4f8-9645-43b7-b75b-40fbbc5390c9`，内容含 `ds3bmemfc1ad47f`；该节点在本次 `/v1/chat` 的 `memory_observed.node_ids` 中出现（[`synthetic-memory.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/synthetic-memory.json)）。Tentacle 使用真实进程但**空工具目录**（`identity_degraded = ["gene_lock_not_configured","tentacle_tools_empty"]`），从能力层面保证本卡无法执行工具；没有使用真实日常记忆、私有文档、`JW-Zen 工程哲学-v4` 或用户数据。

### 2.5 真实上游 model / usage 证明

Foundation `/v1/chat` 响应自身不回传上游 token usage；因此另做了**一次同模型、经由同一 Tuck gateway** 的直接请求（不绕过 Tuck，不直接接触上游 key）作为 usage 证据。响应（[`tuck-direct-usage.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-direct-usage.json)）：

- `model = "agnes-3.0-flash"`
- `usage.prompt_tokens = 4172`（其中 `cached_tokens = 4096`）、`completion_tokens = 11`、`total_tokens = 4183`
- content `"Hi there! How can I help you today?"`

这是上游真实返回的 token 计数（非估算）；Foundation 的 `assistant/usage` 事件不在本 runtime 内，未伪造。两笔真实上游请求均成功（HTTP 200），详见 Tuck 审计链。

## 3. 命令与结果

| 命令 | 退出码 / 结果 | 证据 |
|---|---|---|
| `cd Tuck && cargo build --bin tuck --features gateway,access,audit_chain` | exit 0；源码树 clean | [`tuck-build-features.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-build-features.log) |
| `cd <db-evidence> && python3 run-real-chain.py`（内部执行下一条 `cargo test`） | **exit 0**；FlowModus preflight → `agnes-ai / agnes-3.0-flash`；Tuck config mode 600（0600）；扫描 0 命中；Tuck config 已删除 | [`run-finished.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/run-finished.txt)、[`cargo-test.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/cargo-test.log) |
| `cargo test --test foundation_real_flowmodus_tuck_e2e -- --ignored --nocapture --test-threads=1` | **1 passed / 0 failed**（2.63s），真实链路全断言通过 | [`cargo-test.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/cargo-test.log) |
| `cargo test --test foundation_real_flowmodus_tuck_e2e`（不带 ignored） | 0 passed / 0 failed / **1 ignored**，exit 0 | [`regression-real-nonignored.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/regression-real-nonignored.log) |
| `cargo test --test foundation_main_path`（非 ignored 受影响专项） | **5 passed / 0 failed / 1 ignored**，exit 0（38.18s） | [`regression-foundation-main-path.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/regression-foundation-main-path.log) |
| `python3 ci/check_line_budget.py --root .` | **exit 0**（PASS；8 条既有过期 waiver、444 长行 advisory） | [`static-line-budget.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/static-line-budget.log) |
| `rustfmt --edition 2021 --check tests/foundation_real_flowmodus_tuck_e2e.rs` | exit 0 | [`static-gates.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/static-gates.log) |
| `git diff --check`（`anaphase-helix`） | exit 0（无 tracked diff；新增文件未跟踪） | [`static-gates.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/static-gates.log) |
| `tuck --verify-chain <audit>` | exit 0，`ok:true`，records 4 | [`tuck-verify-chain-manual.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-verify-chain-manual.txt) |

未运行（按卡）：`ci/check_guards.py` 全量、`cargo test --all-targets`、Cellrix 全量/无关全量；未切默认 runtime、未归档旧内核。

## 4. 失败与重跑历史（全部保留，未掩盖）

| 尝试 | 原始证据目录 | 提示 | auto 模型 | 真实上游结果 | 计入远端请求 |
|---|---|---|---|---|---:|
| attempt-1 | [`attempt-1-transient-upstream-connect-failure/`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/attempt-1-transient-upstream-connect-failure/) | `只回复 OK [ds3bmem<随机>]` | `agnes-2.5-pro-alpha` | Tuck→上游连接失败；审计链仅 request 行（无 response），Anaphase 报 `reasoning_plan_failed: No content in response` | 1（失败） |
| attempt-2 | [`attempt-2-upstream-404-auto-model/`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/attempt-2-upstream-404-auto-model/) | 同上 | `agnes-2.5-pro-alpha` | **上游 HTTP 404**；Tuck 审计 request+response（response status 404，model 记录），Anaphase 仍报 `No content in response`（适配器未检查非 2xx 响应） | 1（失败） |
| attempt-3 | [`attempt-3-harness-mode-format-check/`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/attempt-3-harness-mode-format-check/) | `hi`（流程在 Tuck 启动前停止） | —（FlowModus route 已返回 `agnes-3.0-flash`） | 无上游请求。harness 自检失败：sanitized `config_mode` 写成 `600` 而测试要求 `0600`；同时扫描正则误报 harness 自己的合成变量前缀；已修正 | 0 |
| **最终** | 根目录（`db-evidence/`） | `hi` | **`agnes-3.0-flash`** | **HTTP 200**（Anaphase 经 Tuck）+ **HTTP 200**（同模型直接经 Tuck usage 证明） | 2（成功） |

- **远端免费 API 尝试记录在案总计 4 次**（含失败），≤ 10；另在诊断阶段以临时 Tuck 配置直接请求 `agnes-2.5-pro-alpha` 1 次确认上游 404 `model_not_found`（未保留原始日志），合计 5 次，仍 ≤ 10；无相同请求的 retry loop。**本地 `qwen3.8-27b` 回退未使用（0 次）**。
- attempt-1/2 由共享证据目录内的并行外部 harness（报告目录 `run_real_chain.py`，非本单交付的 [`run-real-chain.py`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/run-real-chain.py)）执行；db-agent 只读核对并保留其原始证据。attempt-1/2 的临时 Tuck 配置由该 harness 删除（其输出记录 credential scan clean / temp config removed），其残留 `/tmp` 工作目录已由 db-agent 在最终清理时删除。
- **免费模型可用性观察**：`agnes-2.5-pro-alpha` 在真实 contract 中声明为 `tier=free`，但上游对 auto 选中它的请求返回 404（attempt-1 另为连接失败）。这不是 registry 改动项，本单未改 FlowModus；建议 lead/后续单独核对免费模型的 endpoint 可用性。最终成功使用的是 `agnes-3.0-flash`。
- 尝试切换提示并非手挑模型：纯 `/api/route` 探测（不触达上游）显示不同无害短提示会被 auto 判到不同免费模型（如 `只回复 OK`→alpha、`hi`→3.0-flash、`用三句话解释 RAG`→2.5-pro-beta）；完整记录见 [`flowmodus-route-probes.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/flowmodus-route-probes.txt)。

## 5. 真实进程 / 端口 / 清理

最终 run（日志与配置证据）：FlowModus `127.0.0.1:60053`、Tuck gateway `127.0.0.1:53902`、Tentacle `127.0.0.1:53906`、Helix-Mind `127.0.0.1:53913`、Anaphase CAP HTTP `127.0.0.1:53919`。真实二进制均非 stub：`FlowModus/flowmodus-rs/target/debug/flowmodus`、`Tuck/target/debug/tuck`（features `gateway,access,audit_chain`）、`helix-mind/target/debug/helix-mind-cli`、`helix-tentacle/target/debug/tentacle`、`anaphase-helix/target/debug/anaphase`。

清理结果（[`cleanup.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/cleanup.txt)、[`cleanup-temp.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/cleanup-temp.txt)）：
- 临时 Tuck 配置目录/文件在删除前 mode 0600，已删除；FlowModus 60053 已释放。
- 最终 run 的临时 Mind 库、events、配置目录已删除；attempt-1/2 残留的临时工作/插件目录与探针临时文件已删除；`/tmp` 无 `ds3b-*` 残留；无 `ds3b` 进程。
- 六仓 HEAD 与 porcelain 见 [`repo-status-final.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/repo-status-final.txt)：`anaphase-helix` 仅 `?? tests/foundation_real_flowmodus_tuck_e2e.rs`，其余五仓 clean。

## 6. 密钥卫生（零输出）

- **上游免费 API key**：来源仅 `FlowModus/flowmodus-rs/registry/.secrets/free-agnes-ai.json`（0600；只读）；harness 在 Python 内存中读取，直接写入仓库外 0600 临时 Tuck 配置的 `upstream_key` 字段。**没有打印、没有写入 Anaphase 配置/测试文件/仓库/报告/日志/证据包**；夹具进程本身也拿不到该值（只有 Tuck 进程从 0600 配置读取）。
- **Anaphase**：配置文件无 `reasoning_api_key` 字段；随机合成 Tuck 调用凭据通过 `ANAPHASE_REASONING_API_KEY` 环境注入，安全门 token 通过 `ANAPHASE_SECURITY_GATE_TOKEN` 环境注入；Tentacle 调用方凭据为随机合成值，仅用于临时 key 表 hash。
- **证据扫描**：[`secret-scan.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/secret-scan.txt)（最终 harness，扫描 92 个文件，含 attempt 证据与新夹具）**exact_credential_value_hits = 0**、**auth_header_or_credential_assignment_shape_hits = 0**（扫描器不打印任何密钥值）。
- **报告后复扫**：见 [`post-report-key-scan.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/post-report-key-scan.txt)（写入后由 `scan-key-hygiene.py` 对证据目录、本报告、新夹具与新未跟踪文件复扫；结果见下方“报告后复扫结果”）。
- 报告不含任何真实凭据值或鉴权头实值；只记录来源路径、字段“已注入”和存在性布尔。

**报告后复扫结果**：写入本报告后执行 `python3 <db-evidence>/scan-key-hygiene.py` → **exit 0，`result=PASS`**；`files_scanned=104`（证据 + 本报告 + 新夹具 + 1 个未跟踪文件），`exact_credential_value_hits=0`、`auth_header_or_credential_assignment_shape_hits=0`。完整输出见 [`post-report-key-scan.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/post-report-key-scan.txt)。

## 7. 残余 / 未覆盖（显式，不签绿）

1. **工具前安全审计适配器未覆盖**：`ANAPHASE_SAFETY_AUDIT_URL` 在夹具中未设置，仓库无生产安全审计服务；本卡不执行工具，也未触发安全审计。若模型自行产出工具计划，按现有 `HttpSafetyAudit::from_env()` fail-closed 会阻断；本次 journal 证明没有计划/安全门/工具事件。**不能把本报告读成 3b 工具链或安全审计完成。**
2. **Anaphase 未在本次 `/v1/chat` 内部调用 FlowModus `/api/route`**：本次真实 `/api/route` 由夹具发起，模型取自响应后通过配置注入 Anaphase；Anaphase 记录的是 `mode=default`、`policy=config_default`、`supplier_id=null`。原因是现有单凭据边界把 `reasoning_endpoint` 绑定到 FlowModus contract 声明的供应商 endpoint（preference 路径会 `endpoint_mismatch`，默认路径供应商解析失败仅降级 capability/reason），而本卡按 Tuck 网关接线把 `reasoning_endpoint` 指向 Tuck gateway（`supplier credentials/endpoint not resolvable from contract`）。这不影响本卡“真实 auto 选路 + 实际调用同模型”的证据，但**“Anaphase 逐 Turn 经真实 FlowModus 路由后再经 Tuck 网关”仍未验证**；如需该语义，应另立卡处理路由 endpoint 与物理网关的分离，不应在本卡硬改多模型路由框架。
3. **上游 usage 回传**：Foundation HTTP 响应没有 usage 字段；真实 usage 由同模型直接经 Tuck gateway 的响应证明（prompt 4172 / cached 4096 / completion 11）。若要求 `/v1/chat` 响应本身携带 usage，需要另开生产改动，本卡未做。
4. **CAP HTTP 夹具边界**：`/v1/chat` 使用现有夹具的 `ANAPHASE_CAP_HTTP_ALLOW_UNAUTHENTICATED=1`（仅 loopback）；日志明确记录本地开发未鉴权模式。Tuck gateway 的调用方鉴权与 Tentacle caller key 仍然启用并被真实使用；这不是生产鉴权结论。B17 governance 日志为 `indeterminate`（故意未把含上游 key 的 Tuck 配置路径交给 Anaphase；本卡不要求 B17）。
5. **身份/工具目录降级**：`identity_degraded=["gene_lock_not_configured","tentacle_tools_empty"]`；本卡空工具目录是防止工具执行的测试边界，不代表生产工具目录状态。真实 Mind 记忆是临时库 + 合成节点，非用户数据。
6. **模型/registry 观测**：auto 对旧提示选中 `agnes-2.5-pro-alpha` 后上游 404/连接失败；未修改 FlowModus registry 或 endpoint。是否需要修正免费模型能力/可用性声明由 lead 另定。
7. **本地回退**：未启动/未使用 llama-swap `qwen3.8-27b`（0 次）；免费 API 两笔最终请求成功，按卡无需回退。
8. **仓库状态**：未 commit/push/merge；默认 runtime 仍 legacy，旧内核未归档；全量 `cargo test --all-targets` / `ci/check_guards.py` 未跑（按卡与既有工程债）；无 Cellrix 全量。
9. **Tuck 鉴权分支**：本次只走了带正确合成 Tuck 调用凭据的成功路径，未单独重测无/错凭据的拒绝路径（既有 Tuck 测试覆盖）；未改 Tuck 的鉴权实现或配置语义。安全门只经过 `gate_ok` 的 GET 路由探针，未做 POST 决策（本卡无工具）。

## 8. 证据索引（相对本报告）

- 结果摘要：[`scenario-summary.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/scenario-summary.json)
- FlowModus：[`flowmodus-route.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/flowmodus-route.json)、[`flowmodus-route-preflight.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/flowmodus-route-preflight.json)、[`flowmodus-contract.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/flowmodus-contract.json)、[`flowmodus.serve.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/flowmodus.serve.log)
- Anaphase：[`anaphase-chat-response.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase-chat-response.json)、[`anaphase-chat-journal.jsonl`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase-chat-journal.jsonl)、[`anaphase-config.toml`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase-config.toml)、[`anaphase.stdout.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase.stdout.log)、[`anaphase.stderr.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase.stderr.log)、[`anaphase-runtime-info.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/anaphase-runtime-info.json)
- Tuck：[`tuck-gateway-audit.chain`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-gateway-audit.chain)、[`tuck-audit-counts.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-audit-counts.txt)、[`tuck.stdout.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck.stdout.log)、[`tuck-config-sanitized.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-config-sanitized.txt)、[`tuck-direct-usage.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-direct-usage.json)
- 记忆/进程：[`synthetic-memory.json`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/synthetic-memory.json)、[`mind.stderr.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/mind.stderr.log)、[`tentacle.stderr.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tentacle.stderr.log)
- 尝试与清理：[`repo-status-final.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/repo-status-final.txt)、[`cleanup.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/cleanup.txt)、[`cleanup-temp.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/cleanup-temp.txt)、[`flowmodus-route-probes.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/flowmodus-route-probes.txt)、attempt-1/2/3 目录
- 回归/静态：[`cargo-test.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/cargo-test.log)、[`regression-real-nonignored.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/regression-real-nonignored.log)、[`regression-foundation-main-path.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/regression-foundation-main-path.log)、[`static-gates.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/static-gates.log)、[`static-line-budget.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/static-line-budget.log)、[`tuck-build-features.log`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/tuck-build-features.log)
- 密钥：[`secret-scan.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/secret-scan.txt)、[`post-report-key-scan.txt`](assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/post-report-key-scan.txt)
