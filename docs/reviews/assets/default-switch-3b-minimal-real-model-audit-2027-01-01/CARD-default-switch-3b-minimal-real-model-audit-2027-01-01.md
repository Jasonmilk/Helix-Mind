# db-agent 目标卡 · default-switch-3b 最小真实链路：FlowModus 免费选路 + 真实模型 + Tuck 网关审计（2027-01-01）

- **状态**：**已验收并合入（仅“最小真实文本链”）**：`anaphase-helix rs@870ecb9`（2027-01-01）；验收记录：[default-switch-3b 最小真实链路验收](../../default-switch-3b-minimal-real-model-audit-acceptance-2027-01-01.md)。**残余**：工具/安全审计未覆盖；Anaphase 未逐 Turn 调用 FlowModus（夹具发起 auto 后注入模型）；免费上游偶发连接失败且 `agnes-2.5-pro-alpha` 部分提示 404；usage 由同模型第二请求证明；未切默认、未 push。本卡仅作历史记录。
- **本轮验收边界（必须先读）**：只验证 **真实 FlowModus 自动选路 → 真实免费模型 → Tuck gateway 真实审计链 → 真实 Anaphase Foundation 文本请求**。**不执行工具**，因此 **不覆盖** Foundation 的 `ANAPHASE_SAFETY_AUDIT_URL` 工具前安全审计适配器；该真实服务仍缺，留作显式残余。不得把本卡签收写成“3b 工具链/安全审计全部完成”。
- **基线与写范围**：唯一可写 `anaphase-helix rs@aa00d85`；只读 `Tuck b2389ce`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`、`helix-mind aa92771`。六仓本地与 `origin/rs` 已一致且 clean。可构建/启动只读仓的二进制，但不得改其源码、registry 或提交。不 commit / push / merge；工作树留待 lead 验收。
- **只读先读**：[Tuck README 网关/上游凭证注入](../../../../../Tuck/README.md)（§Content governance gateway）；[FlowModus route API](../../../../../FlowModus/docs/engineering-manual/route-api-v1.md)；[3c 验收](../../default-switch-3c-sigterm-and-governance-acceptance-2026-12-31.md)；`anaphase-helix/src/foundation_entry.rs`、`src/model_routing.rs`、`tests/foundation_main_path.rs`、`tests/up_tool_catalog_e2e.rs`（真实栈夹具可复用，但必须替换 LLM/FlowModus 替身）。

## 已核实事实与测试路径

1. **FlowModus 只选路，不转发、不保管推理凭据**；选路结果含 `supplier_id`、`model_id`、`endpoint_url`。lead 已真实启动 `flowmodus serve --port 60053` 并调用 `POST /api/route`（`mode=auto`、`allowed_supplier_ids=["agnes-ai"]`、无害短查询），实际返回 **`agnes-ai / agnes-3.0-flash / https://apihub.agnes-ai.com/v1 / estimated_cost_usd=0.0`**。本卡必须真实调用并记录此自动选路，实际调用的模型必须取自该结果，不得手挑其他模型或回落 paid。
2. **Tuck gateway 是 OpenAI 兼容代理，可在本机注入上游凭据**：`[gateway]` 配置 `upstream`、`upstream_key`、`api_key`、`audit_path`；调用方只带 Tuck 身份凭据，离开本机的 Authorization 被替换为 `upstream_key`。见 Tuck README。需以包含 `gateway` 的 feature 构建/启动 Tuck（若复用安全 gate 需 `access`/相应 feature；不得改源码）。Tuck 网关审计链是本卡的真实审计后端。
3. **Anaphase 不存上游免费 API key**：本卡令 `reasoning_endpoint` 指向 Tuck gateway，`reasoning_api_key` 仅是从内存注入的**临时 Tuck 调用凭据**（随机测试 token，不是 Agnes key），不写入 `config.toml`、仓库、报告或日志。`reasoning_model` 使用 FlowModus 自动选出的模型。上游免费 API key 仅由 Tuck gateway 作为 `upstream_key` 持有。
4. **免费模型凭据来源（本次测试限定）**：现有 `FlowModus/flowmodus-rs/registry/.secrets/free-agnes-ai.json` 的 `api_key` 非空。Accountable 已授权“仅测试、怎么方便怎么处理”；允许只读解析该文件，在内存中把该值写入**仓库外、0600 的临时 Tuck 配置**的 `upstream_key` 字段；不得打印、回显、写入 Anaphase 配置/代码/报告/日志/证据包、不得复制进仓库。测试结束删除含密钥的临时 Tuck 配置。若遇到权限/读取/格式问题，停下报告，不得改用其他密钥。
5. **回退**：仅在免费 API 额度耗尽、401/403/429、超时或不可用时，允许改用本地 llama-swap 的 `qwen3.8-27b`（现有 `/Users/jason/llama-swap/config.yaml`，地址 `http://127.0.0.1:8080/v1`，当前未启动）做至多 2 次极短冒烟；Tuck upstream 改为本地地址即可，同样经 Tuck 网关审计。回退必须具名记录，不能掩盖免费 API 的真实失败；不得为了回退改动 FlowModus registry。
6. **安全审计残余**：`ANAPHASE_SAFETY_AUDIT_URL` 未设置，仓库内无生产安全审计服务，也不得用合成 allow 替身。本卡不执行工具；若模型自行产出工具计划或任何路径触发安全审计，按现有 fail-closed 记录为 blocked，不得把阻塞结果当绿，也不得重试到“绿”为止。

## 必做与验收证据

- 真实 `flowmodus serve`（非 stub）与真实 `/api/route` auto 免费选路响应；证明实际调用模型与之相同。
- 真实 Tuck gateway 进程（非 stub）：上游为 FlowModus 返回的免费端点；上游 key 来自上述临时 Tuck 配置；测试前后证明 Tuck 审计链文件真实增长，含该次 LLM 请求/响应及 trace 关联；用 `tuck --verify-chain <audit>` 验链通过。
- 真实 `anaphase` Foundation 进程（`--runtime foundation`，非 legacy）经真实 HTTP `/v1/chat` 发起 1 次极短文本请求（如“只回复 OK”），无工具执行；证明响应非空、真实模型/usage、请求经过 Tuck gateway，且没有任何 mock LLM 或 mock FlowModus 留在有效路径上。可复用现有真实栈夹具，但必须换成真实 FlowModus + Tuck gateway；不得为了接通而切默认 runtime。
- 独立临时事件目录/记忆库：如启动真实 Mind/Tentacle/Tuck gate，可使用真实进程，但记忆必须是**临时独立库 + 合成非空记忆**；绝不使用真实日常记忆库、私有文档、`JW-Zen 工程哲学-v4` 或用户真实数据。
- 密钥卫生：交付前扫描新增 diff、日志、报告、证据包，确认无 `api_key`/`upstream_key`/Bearer/Authorization 明文泄漏；报告仅写来源路径与“已注入”，不得写值。Tuck 临时配置 mode 0600、测试后删除。
- 回归：仅跑受影响专项（如 Foundation 真实文本路径、相关配置/路由单测、`git diff --check`、行预算/ADR 引用/新文件 rustfmt，若改动适用）；**不重跑** 1377s `ci/check_guards.py`、无关 Cellrix 全量或 `cargo test --all-targets`。若未改生产代码，明确说明并给出实际运行命令与退出码。
- 证据卡：报告落 `/Users/jason/Doubao/chats/2026-12-30/new-chat/REPORT-default-switch-3b-minimal-real-model-audit-2027-01-01.md`，原始日志放同目录 `assets/default-switch-3b-minimal-real-model-audit-2027-01-01/db-evidence/`；含命令、关键输出、真实进程/端口、计数、失败与重跑历史、Tuck 审计链增长/验链、密钥扫描 0 命中、残余（安全审计适配器/工具路径未接入）。

## 停止线

- 需要改 Tuck/FlowModus/Tentacle/Cellrix/helix-mind，或需要改 FlowModus registry，或需要新建“安全审计”服务/替身：停下报告。
- 需要改 Anaphase 多模型路由框架、切默认 runtime、旧内核归档、或超出最小夹具改动：停下报告。
- 免费 API 首次即失败且本地 27B 回退也不可用；Tuck gateway 无法在不弱化鉴权的前提下注入上游 key；审计链不能真实增长/验链失败；任何密钥明文泄漏风险：停下报告，不假绿。
- 任何工具执行需求或 `ANAPHASE_SAFETY_AUDIT_URL` 缺失导致阻塞：如实报告为未覆盖的工具/安全审计残余，不以替身补齐。

## 5 条短执行铁律

1. **只在独立临时库 + 合成非空记忆 + 无害短提示上测试；绝不碰真实日常记忆、私有文档或 JW-Zen v4。**
2. **FlowModus auto 只选免费模型（`allowed_supplier_ids=["agnes-ai"]`），最多 10 次极短真实请求（含失败），禁止重试风暴；免费失败具名，回退本地 27B 至多 2 次且单独记录。**
3. **Anaphase 不存上游 API key；上游 key 只由仓库外 0600 临时 Tuck 配置持有；不打印/不落盘/不进报告，交付前密钥扫描 0 命中。**
4. **只跑 3b 真实文本链与受影响专项；不跑 1377s 全量 guard、无关全量或全量 all-targets；不切默认 runtime、不重构多模型框架。**
5. **真实进程 + 真实 FlowModus + 真实模型 + 真实 Tuck 审计链；缺输入、需越界或审计不增长即停，失败具名，不用替身/假绿补。**

> 90/10 分工：db-agent 负责本卡实现/夹具/证据（90%）；lead 负责独立抽验、验收记录、安全总账/路线与是否合入（10%）。本卡只签“最小真实文本链路”，不签完整 3b 工具链或默认切换。
