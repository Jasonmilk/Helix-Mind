# default-switch-3b 完整真实工具链验收记录（2027-01-02）

- **状态**：`ACCEPTED_AND_MERGED_LOCALLY`（仅本地提交，**未 push**）。本记录只签 **完整 3b 真实工具链**（真实免费模型 + Foundation C2 工具链 + Tuck 唯一门），不签默认 runtime 切换、旧内核归档、R3 逐 Turn 重路由或 R5。
- **执行**：Accountable 委派的执行者（交付报告与原始证据见下）；**独立验收 / 分仓本地合入 / 记录**：lead。
- **目标卡**：[db-agent-handoff-default-switch-3b-full-real-toolchain-2027-01-01.md](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-default-switch-3b-full-real-toolchain-2027-01-01.md)。该卡到交付时仍为 Draft 且保留旧“总预算 ≤10”文本；执行期间 Accountable 于 2027-01-02 将免费模型**总预算追加到 50、限流口径改为 ≤10 次/分钟**（计划与账本已同步）；验收以 Accountable 该口径为准，lead 在验收时更新目标卡状态注记。
- **本地提交**：`anaphase-helix rs@94dcd20`（基线 `1c54af5`；仅 `tests/foundation_real_flowmodus_tuck_e2e.rs`，+831 / −0；原最小文本链测试未改）。`helix-mind` 本记录与归档随后提交形成下一本地提交（本记录写就时尚未包含自身提交哈希）。其余四仓只读且 clean：`Tuck 74404fa`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`。
- **交付物归档**：[REPORT（归档）](assets/default-switch-3b-full-real-toolchain-2027-01-01/REPORT-default-switch-3b-full-real-toolchain-2027-01-01.md)；[PLAN（归档）](assets/default-switch-3b-full-real-toolchain-2027-01-01/PLAN-default-switch-3b-full-real-toolchain-2027-01-01.md)；**原始证据**：[db-evidence](assets/default-switch-3b-full-real-toolchain-2027-01-01/db-evidence/)（158 文件）；**lead 独立核对**：[lead-independent-verification](assets/default-switch-3b-full-real-toolchain-2027-01-01/lead-independent-verification/)。

## 1. 验收结论

**GREEN**：attempt 5 的 ignored 真栈测试 `foundation_real_flowmodus_auto_tuck_gateway_free_model_full_toolchain` 一次通过（`1 passed; 0 failed; 0 ignored; 1 filtered out`，exit 0）。实际链路：

**真实 FlowModus `mode=auto` 免费选路（`agnes-ai / agnes-3.0-flash @ https://apihub.agnes-ai.com/v1`，`tier=free`、`estimated_cost_usd=0.0`）→ 真实 Tuck gateway（仓库外 0600 临时配置注入上游凭据、临时 caller key、gate auth、严格 `access_observe_only=false` + 单条 `allow-numbers-anaphase` 规则，chat/gate 共享同一 `audit_path`）→ 真实免费模型 2 次请求（规划 + 最终答复）→ 真实 Anaphase `--runtime foundation` `POST /v1/chat` HTTP 200 → 本地 HITL（低风险 `allowed_once`）→ Tuck `/v1/security/gate` 唯一策略/审计门（`pass` / `permits=true` / `rule=allow-numbers-anaphase` / `observe_only=false`）→ 真实 Tentacle `numbers` 工具恰好执行 1 次 → 真实 Tuck 审计链 0→5 行并通过 `tuck --verify-chain`（exit 0，`records=5`，`first_break=null`）**。

- 链结构（seq 0..4）：2 条 gateway request + 2 条 response（均 `status=200`、`model=agnes-3.0-flash`）+ 1 条 `security_gate`（`tool=numbers`、`decision=pass`、`job_id` 对齐 period、`trace_id=<period>#0`、`http_status=200`）。
- Journal（19 行）：`plan_recorded`=1（`calls[0].tool=numbers`），`memory_observed`=1（空临时 Mind 库，`node_ids=[]`、`degraded=null`），`safety_checked`=1（`high_risk=false`、`hitl_outcome=allowed_once`、`cleared=true`、`audit_outcome=moved_to_tuck_gate`），`security_gate_checked`=1（`verdict=pass`、`permits=true`），`step_started`=1、`step_finished`=1（真实 numbers series 证据）、`job_completed`=1；无本地 safety-audit、无 mock LLM / mock FlowModus、无 27B 回退、无 paid 模型。
- 记忆按 Accountable 口径：仅独立临时空库、不维护记忆数据、不写真实库；测试后清理。
- 变更范围严格限于测试夹具：`git status` 仅 `M tests/foundation_real_flowmodus_tuck_e2e.rs`；未改生产代码、配置、registry 或其他五仓；未 commit/push/merge（验收前）。`ci/baseline.toml`/`ci/pits.toml` 未改（`tests/` 不在行预算 ratchet 内）。

## 2. 预算、失败尝试与限流

- 真实模型请求合计 **13/50**（剩余 37）：attempt 1–5 分别 2 / 3 / 5 / 1 / 2 次；全部计入，未重置历史。本地 27B 回退 0 次，paid 0 次；FlowModus `/api/route` 预检不耗模型额度但逐次记录。
- 历史失败均如实入账：attempt 1 是夹具断言路径写错（真实链路本身已跑通，后修夹具）；attempt 2/3 是模型在更简单提示词下重复调用 `numbers`（执行 2/4 次，夹具“恰好一次”断言失败）；attempt 4 `agnes-2.5-flash` 上游首轮 HTTP 500（1 次请求，无 gate/工具）；attempt 5 用证据感知提示词 D 通过。未使用 mock、手写计划、常量 allow 或 paid 回退。
- **限流**：按 Accountable 2027-01-02 口径 ≤10 次/分钟。lead 独立从五条 Tuck 链的 request 行读取时间戳并重算：任意不足 60 秒滑动窗口最大 **5 次**（attempt 3，`2027-01-01T15:43:49Z..15:44:01Z`），全程合规。合规性是**事后按链时间戳审计**；harness 未实现主动节流（见残余）。

## 3. lead 独立核对（未重跑真实模型）

- **未重跑 live E2E**：为避免继续消耗免费额度（交付已用 13/50），lead 以离线原始证据核验为主。独立重跑 `tuck --verify-chain` 五条链：attempt 1/2/3/4/5 分别为 5/8/14/2/5 行，全部 exit 0、`ok=true`、`first_break=null`。
- 独立统计请求：五条链 request 行 2+3+5+1+2=13，与账本一致；独立滑动窗口重算最大 5 次（≤10/分钟）。详见 [lead 汇总](assets/default-switch-3b-full-real-toolchain-2027-01-01/lead-independent-verification/summary.txt)、[链验证明细](assets/default-switch-3b-full-real-toolchain-2027-01-01/lead-independent-verification/chain-verify.txt)、[限流重算](assets/default-switch-3b-full-real-toolchain-2027-01-01/lead-independent-verification/rate-limit-recompute.txt)。
- 核对成功证据：`/v1/chat` HTTP 200、`success=true`、`done=true`、`runtime=foundation`、`model=agnes-3.0-flash`、回复非空；journal 中 plan/HITL/gate/step/job 事件与真实值一致；Tentacle 日志 `execute tool=numbers` 计数 0→1；根链 5 行且 gate 行含 `rule=allow-numbers-anaphase`、`observe_only=false`、`decision=pass`；`tuck --verify-chain` exit 0；sanitized Tuck 证明与真实 access 规则文件（单条 allow）一致。
- 静态与回归：`rustfmt --check` exit 0；`git diff --check`/`git show --check` exit 0；行预算检查 exit 0；ADR 引用 511 处可解析；`cargo test --test foundation_real_flowmodus_tuck_e2e --no-run` exit 0；现有本地 C2 回归 `foundation_main_path` **17 passed / 3 ignored**（47.17s，无真实模型调用）。
- 敏感扫描：lead 扫描归档/报告/计划/测试夹具（已知四个本地 FlowModus registry 密钥值的精确命中 0；私钥、sk-like、GitHub token、JWT、authorization 值、凭据赋值形态均 0；报告/计划/证据/夹具无私有文档引用；仅目标卡有禁令式引用且不入归档）。详见 [secret-scan.txt](assets/default-switch-3b-full-real-toolchain-2027-01-01/lead-independent-verification/secret-scan.txt)。
- 卫生：attempt 5 自清理通过（4 进程停止、4 端口关闭、临时 caller keys/work dir 删除；harness 删除 0600 临时 Tuck 配置与 access rules）。lead 另发现 attempt 1–4 因断言提前退出遗留在 `/tmp` 的 4 个 `ds3b-full-work-*` 临时目录（32 个合成文件，无密钥），核对后已清除；无本轮新进程残留。详见 [leftover-cleanup.txt](assets/default-switch-3b-full-real-toolchain-2027-01-01/lead-independent-verification/leftover-cleanup.txt)。
- 未跑：1377s `ci/check_guards.py`、`cargo test --all-targets`、Cellrix 全量（按卡只跑受影响专项）。

## 4. 残余与边界（如实披露）

1. **成功仅限本场景与提示词 D**：`If tool results are shown, report the numbers series in text. Else call numbers once (args {}).`。attempt 2/3 说明同一免费模型在更简单提示词下会重复调用 `numbers`；本验收不宣称通用模型规划稳定性，也不是任意提示词的可靠性证明。生产 planner prompt/解析未改，提示词是夹具输入。
2. **恰好一次断言**：夹具要求 1 次 plan / 1 次 `numbers` 执行 / 1 条 gate 行；attempt 5 满足。attempt 1–3 因夹具断言或模型重复调用计为失败并计入 13 次预算；attempt 4 上游 500 也已计入。
3. **安全审批范围**：`numbers` 为低风险，`allowed_once` 来自既有低风险规则，不是新增绕过；高风险人工批准与 Tentacle Critical 审批未在本卡验证。
4. **非 R3**：FlowModus auto 只负责选出免费模型与端点，随后绑定进 Tuck 上游与 Anaphase 配置；**没有**实现逐 Turn FlowModus 调路 / Tuck endpoint 重绑定，R3 另卡且未开工。
5. **限流与预算**：合规为事后链时间戳证明（最大 5/60 秒），harness 无主动限流或硬预算上限；未来重跑须主动控制或重新审计。当前剩余免费预算 37/50。
6. **失败尝试清理缺口**：attempt 1–4 遗留 4 个 `/tmp/ds3b-full-work-*` 合成目录，lead 已核对并删除；说明夹具在断言失败时未走 teardown，属卫生债，建议后续让夹具/harness 在失败路径也清理。R2-C2 历史残留（`$TMPDIR` 下 `tuck-d1-*` 2、`anaphase-mainpath-*` 384）仍保留为旧残余，本轮未触碰。
7. **目标卡状态口径**：交付时目标卡文件仍为 Draft 且写着旧总预算 ≤10；执行依据是 Accountable 最新口径与执行 PLAN（总 50、≤10/分钟）。lead 验收后已把目标卡标为已验收并注明修订；不回溯改写报告/计划原文。
8. **验证边界**：lead 未再次调用真实免费模型；验收基于原始链/日志、独立离线复算、编译/静态门与本地 C2 回归。未运行全量 guard、all-targets 或 Cellrix 全量。
9. **未签**：默认 runtime 仍为 legacy；旧内核未归档；R3、R5 未开始。R5 仍然后置，lead 只负责在时机合适时向 Accountable 报告，不开工。

## 5. 关联状态

- `anaphase-helix 94dcd20` 与 `helix-mind` 本验收提交均为本地提交，**未 push**；推送需 Accountable 明确授权。其余四仓同步且 clean。
- 完整 3b 真实工具链验收通过；`ADR-0009`/`ADR-0060`（已 Active）无需改动。R2-C2 收口、3b 最小真实文本链与本卡合并后，3b 的真实模型/工具/审计联调闭合（限定于本记录场景）；后续按路线为 R3 设计卡、R4 默认切换收口（legacy 以弃用/归档为主、Tuck access 部署配置、全量门与卫生），R5 后置。
