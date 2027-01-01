# PLAN · default-switch-3b 完整真实工具链（真实免费模型 + Foundation C2 + Tuck 唯一门）

- 日期：2027-01-01
- 任务卡：`/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-default-switch-3b-full-real-toolchain-2027-01-01.md`
- 结论：基线六仓全 clean 且 HEAD == origin/rs，符合开工条件；本轮只写 `anaphase-helix` 测试夹具（`tests/foundation_real_flowmodus_tuck_e2e.rs` 或同目录新测试文件）及必要 `ci/baseline.toml`/`ci/pits.toml`；不 commit / push / merge，不改生产代码，不改其余五仓。
- 预算硬约束（初始 ≤10；2027-01-01 用户追加到 ≤50、每分钟 ≤10 次请求）：真实免费模型请求总计 ≤50（含失败/重试/重跑）；每次尝试登记；FlowModus `/api/route` 不耗模型额度但逐次记录；本地 27B 回退最多 2 次且仅在免费 API 429/401/403/超时/不可用时，默认不触发。

## 优先级 P0：只读核对与零模型预检

- 动作：
  - 复核基线/工作树（已核对：Tuck `74404fa`、anaphase-helix `1c54af5`、helix-mind `18d309f`、FlowModus `94d5f22`、helix-tentacle `7c94999`、Cellrix `c970462`，均 clean）。
  - 读 `foundation_real_flowmodus_tuck_e2e.rs`、`foundation_main_path.rs` C2 本地工具链测试、`prompt.rs`、ADR-0009/0060、Tuck 配置和 FlowModus route 契约。
  - 确认真实二进制存在：FlowModus、Tuck（需带 gateway/access/audit_chain 重新构建，不改源码）、Helix-Mind、Tentacle。
  - 启动临时 FlowModus serve，**只调用 `/api/route`（不调用模型）**，用最终短提示词候选探测免费池自动选路；记录每次 route 响应（不打印 key），选择能自动选到可用免费模型的提示词（不手挑模型）。
- 判据/阈值：
  - 六仓 clean 且 HEAD==origin/rs；缺一即停。
  - FlowModus route `mode=auto`、`policy=auto_text_pipeline`、`supplier_id=agnes-ai`、`tier=free`、`pricing=null`、`estimated_cost_usd=0.0`、`endpoint_url=https://apihub.agnes-ai.com/v1`。
  - 候选提示词必须无害且明确要求使用 `numbers` 工具一次；不修改生产 prompt/解析/路由。
- 处置：若 route 选择已知不稳定的免费模型，换等价提示词重测 route（不耗模型额度），仍不手挑模型；若无法拿到合法免费 route，停止并报告。
- 停止线：基线不符、需改 registry/其他仓/生产代码。

## 优先级 P1：新增完整真栈 ignored 测试夹具

- 实现位置：`anaphase-helix/tests/foundation_real_flowmodus_tuck_e2e.rs` 新增一个 `#[ignore]` 测试（保留原最小链路测试不破坏），复用现有 `REAL_*` 环境契约与辅助函数，或同目录新增测试文件。
- 有效路径（无 mock LLM / 无 mock FlowModus）：
  1. 真实 `flowmodus serve`：`GET /api/contract` + `POST /api/route`（auto，仅 `allowed_supplier_ids=["agnes-ai"]`），验证 free 合同并记录自动选中模型；Tuck 上游必须等于该 route 的 endpoint。
  2. 真实 Tuck gateway（`gateway,access,audit_chain` 构建）：使用仓库外 0600 临时配置（由仓外 harness 写入 `upstream_key`，测试不读取/打印）；`access_rules_path` 为非空、默认拒绝、仅 `scope=anaphase` 的 `numbers` allow，`access_observe_only=false`，配置 `[[gateway.gate_auth_keys]]`；新鲜审计链初始 0 行。
  3. 真实 Tentacle：`--plugins-dir helix-tentacle/fixtures`（含 `numbers` 及 calc 等）、临时 caller key 0600。
  4. 真实 Helix-Mind：独立临时空库（不写记忆、不维护记忆、不碰真实库）；若 Foundation 强制非空记忆而失败，停下报告，不伪造记忆。
  5. 真实 Anaphase：显式 `--runtime foundation`，真实 HTTP `/v1/chat`，`reasoning_endpoint={tuck}/v1`、`reasoning_model={FlowModus route model}`，`ANAPHASE_REASONING_API_KEY` 只注入临时 Tuck caller key，**不设置 `ANAPHASE_SAFETY_AUDIT_URL`**。
- 成功路径断言：
  - 一次真实 `/v1/chat`（无害短提示，要求用 `numbers` 一次）→ HTTP 200、`success=true`、`done=true`、非空回复，模型 == FlowModus auto 选路模型。
  - journal：`safety_checked`（high_risk=false、hitl_outcome=allowed_once、cleared=true、audit_outcome=moved_to_tuck_gate）、`security_gate_checked`（verdict=pass、permits=true）、`step_started`/`step_finished`（numbers 证据）、`job_completed`；无 `audit_rejected`/本地审计调用证据。
  - Tentacle 日志 `execute tool=numbers` 前后恰好 +1。
  - Tuck 链：before 0 → after 5（2 次模型请求各 request+response = 4 行 + 1 条 gate 行）；chat trace 与 period 对齐；gate 行 `decision=pass`、`tool=numbers`、`job_id=period_id`、`trace_id={period_id}#0`、`observe_only=false`；`tuck --verify-chain` exit 0 且 ok=true；保存链副本/验链输出。
  - 实验记录 `free_model_requests`（由 Tuck chat audit request 行计数推断）、mock_llm_on_path=false、mock_flowmodus_on_path=false、memory synthetic/empty 说明、清理记录。
- 测试负例/卫生：断言启动前 chain 为空；结束后 kill 子进程、端口关闭、临时 Tuck 配置与临时 Mind 库删除；证据目录留脱敏文件。
- 判据/阈值：测试编译通过；`rustfmt --check` 新文件/修改新段；仅测试文件与预算登记有 diff；`git diff --check` 通过；`cargo test --test foundation_real_flowmodus_tuck_e2e --no-run` exit 0。
- 处置：若测试自身断言路径写错（非模型输出问题），可在**未触发模型请求前**修正夹具并重编；一旦真实 `/v1/chat` 发出，每次调用计入总预算，失败需具名记录后谨慎决定是否重跑。
- 停止线：需要改生产代码/其他仓/registry；需要 mock LLM 或手写工具计划；真实 Mind 强制非空记忆。

## 优先级 P2：仓外 harness 与单次真实 E2E

- 脚本：`assets/default-switch-3b-full-real-toolchain-2027-01-01/db-evidence/run-real-full-toolchain.py`（不落密钥）：
  - 从 `FlowModus/flowmodus-rs/registry/.secrets/free-agnes-ai.json` 只读读 `api_key` 入内存，写入 `/tmp` 0600 临时 Tuck 配置 `upstream_key`；配置包含 gateway、access rules、gate_auth_keys；记录脱敏配置证明；退出时删除临时配置目录。
  - 启动真实 FlowModus serve（指定端口，记录 log），调用 `/api/route` preflight 记录（不耗模型）；写 `attempts.json` 记录本次模型调用预算（首次目标 2 次：plan + final；最多允许有限重试至 10）。
  - 设置 `REAL_*` env 运行目标 ignored 测试一次（`--ignored --nocapture --test-threads=1`），保存完整 cargo log、Tuck 日志、Tentacle 日志、Anaphase 日志、journal、Tuck 链、验链输出、清理记录。
  - 结束后杀 FlowModus、确认端口释放、删除临时密钥配置、检查子进程/临时目录；对证据+报告+diff 做脱敏扫描。
- 判据/阈值：
  - 首次运行成功：模型请求数 = 2（由 Tuck 审计 request 行/Tuck 日志确认），总预算 ≤10；无 27B 回退（0 次）。
  - Tuck 链 0→5 行且验链通过；gate 行恰好 1；Tentacle `execute tool=numbers` 0→1；journal 事件齐全。
  - 证据中无 `api_key`/`upstream_key` 明文值、无 Bearer/Authorization 凭据、无私有文档正文。
- 处置：若失败，先分析日志区分：模型格式不合法 / 上游网络故障 / 夹具配置错误。仅当失败属于免费 API 临时故障或提示词可改进时，根据剩余预算决定是否重试一次，并在 attempts.json 记录每次调用；不得重试风暴、不切 paid、不 mock 补齐。若需触发 27B 回退，须满足卡片条件且最多 2 次，单独记录。
- 停止线：免费调用达到 10 次仍不成功；Tuck 链不增长/验链失败；gate 非 pass 或 observe-only 放行；Tentacle 未执行；密钥泄漏风险。

## 优先级 P3：专项回归、扫描与交付

- 命令（仅受影响专项，不跑 1377s `ci/check_guards.py` / `--all-targets` / Cellrix 全量）：
  - `cargo test --test foundation_real_flowmodus_tuck_e2e --no-run`（Anaphase）
  - `python3 ci/check_line_budget.py --root .`（若需预算登记则更新 `ci/baseline.toml`/`ci/pits.toml`，不手改 `ratchet.gen.toml`）
  - `git diff --check`、新测试文件 `rustfmt --check`
  - 报告/证据/diff 敏感扫描（已知 key 值精确匹配为 0；通用形状命中仅允许扫描器规则自述，不能含凭据值）
- 交付：`/Users/jason/Doubao/chats/2026-12-30/new-chat/REPORT-default-switch-3b-full-real-toolchain-2027-01-01.md`；证据落 `assets/default-switch-3b-full-real-toolchain-2027-01-01/db-evidence/`；`present_files` 交付计划与报告（证据目录可附关键文件）。
- 判据/阈值：报告含基线/写范围、真实进程与端口、命令/退出码、调用计数、journal 关键事件、Tuck 链行数/验链输出、脱敏配置证明、扫描 0、残余与未验证项；明确“未改生产代码”，不 commit/push。
- 停止线：任何需要越界修改、无法满足诚实证据、或预算耗尽未成功时，如实停止并交付 blocked 报告，不假绿。

## 执行结果（最终 GREEN / 2027-01-02 00:02 CST 收口）

- **状态：PASS / GREEN**（详见同级报告 `REPORT-default-switch-3b-full-real-toolchain-2027-01-01.md`）。
- P0 完成：六仓基线 clean；零模型 FlowModus `/api/route` 预检完成（`preflight/route-candidates*.json`）；最终提示词 `If tool results are shown, report the numbers series in text. Else call numbers once (args {}).` 自动选路 `agnes-ai / agnes-3.0-flash @ https://apihub.agnes-ai.com/v1`（free / zero-estimated）。
- P1 完成：`tests/foundation_real_flowmodus_tuck_e2e.rs` 新增完整真实工具链 ignored 测试（最终 `+831/-0`，1961 行，未改生产代码）；最终夹具 `cargo test --no-run`、`rustfmt --check`、`git diff --check`、`ci/check_line_budget.py` 均 exit 0。
- P2 完成：真实 harness 共 5 次 attempt，真实 FlowModus auto → Tuck gateway（0600 仓外临时配置、严格单条 allow 规则、gate auth）→ 真实免费模型 → Anaphale Foundation `--runtime foundation` `/v1/chat` → HITL → Tuck `/v1/security/gate` → 真实 Tentacle `numbers` → Tuck 审计链增长，每次链验均 exit 0：
  - attempt 1（2 请求）：真实单步链路完整跑通（链 0→5、单次 numbers、chat 200），夹具断言路径 bug 导致测试失败；归档原始数据 16 项校验全 PASS（非 live 变绿）。
  - attempt 2（3 请求）：模型 continuation 重复 numbers，执行 2 次，夹具“恰好一次”断言失败。
  - attempt 3（5 请求）：模型连续重复 numbers，执行 4 次，夹具断言失败；达到当时 10 次上限后按停止线报告 blocked。
  - 用户追加预算到 50（≤10 次/分钟）后继续：
  - attempt 4（1 请求，`agnes-2.5-flash`）：上游首轮 HTTP 500，chat 失败，链 1 req+1 resp(500)，无 gate/tool；停止对该模型重试。
  - **attempt 5（2 请求，GREEN，`agnes-3.0-flash` + 证据感知提示词 D）**：`cargo test` exit 0，`test result: ok. 1 passed; 0 failed; 0 ignored; 1 filtered out`；HTTP 200、单次 `numbers`、HITL `allowed_once`→Tuck gate `pass`、Tuck 链 0→5、verify-chain exit 0；Tentacle `execute tool=numbers` 0→1；清理完成、脱敏扫描 0 命中。
- 预算账本：累计真实免费请求 **13/50**（2+3+5+1+2），剩余 **37**；本地 27B 0 次、paid 0 次；每次 attempt 独立随机凭据与临时配置均退出删除；未超 10 次/分钟。
- P3 完成：根目录为 attempt 5 绿色原始证据，attempt 1–4 归档在 `attempts/attempt-{1..4}/`；聚合账本 `call-budget.json`（status GREEN）；最终卫生扫描与六仓状态记录；未 commit / push / merge，其他五仓 clean，等待 lead 验收。