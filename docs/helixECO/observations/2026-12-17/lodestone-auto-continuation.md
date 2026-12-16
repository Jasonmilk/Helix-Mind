# Lodestone 自动接续（引擎级 caller loop）· 2026-12-17

> owner 提醒：续接可参考主流，不要闭门造车。本轮借的是**循环结构**，没有引入框架或照抄文案。

## 从巨人路径借的结构

- ReAct：推理与行动交替，行动后拿 observation 再推理，直到任务完成
  （[ReAct](https://react-lm.github.io/)）。
- OpenAI Agents SDK 的 runner 循环：模型输出若是 final output 则结束；
  若产生 tool calls，就执行工具、把结果追加到输入、再跑循环
  （[Running agents](https://openai.github.io/openai-agents-python/running_agents/)）。
- Plan-and-Execute / ReWOO 把“计划”与“观察”分开，减小重复思考；
  本轮先借它的**观察回填**精神，不引入独立 planner
  （[LangChain: Plan-and-Execute](https://www.langchain.com/blog/plan-and-execute-agents) ·
  [ReWOO](https://arxiv.org/abs/2305.18323)）。

采用的结构只有三条：**tool-round → 追加真实 observation → 再推理；无工具调用即停；
有界轮数。**

## 落地

- `anaphase-helix/src/run_cycle/mod.rs` 新增 `AgentLoop::run_cycle_continued(input)`：
  先跑一个正常 period；若该轮真的用过工具（`context.calls` 非空），把
  到目前为止的工具结果（`evidence.tool/ok/data`）与原始目标拼进**下一条 user 输入**，
  再跑一个 period；最多 `cycle_cap` 个 period。
- 每次续接前清 `context.calls`（判断“这一轮有没有调工具”，不能拿上一轮遗留值）；
  `session_events=None` 让 `run_cycle` 为新 period 开新的事件流。
- `/v1/chat` 的 JSON 与 SSE 两条路径都调用 `run_cycle_continued`；其它调用方继续用
  单 period 的 `run_cycle`。没有新端口、没有新框架、没有新协议字段。
- **首版 bug（已修）**：没有在续接前清 `context.calls`，自然语言收尾轮没有解析到
  calls、旧值仍在 ⇒ 循环一路跑到 cap，最后一次还遇到上游瞬时失败而 `impasse=true`。
  修复后：工具轮的下一轮如果没有工具调用，就正常停止。

## 证据

- 确定性回归测试：
  `cargo test --all-features --test run_cycle_pipeline continued_loop` → **1 passed**
  （第一轮发 `numbers` 工具，续接轮返回“全部完成”；断言恰好 1 次续接、
  收尾轮后 `context.calls` 为空。）
- **真 LLM（Agnes 2.5 flash，免费；无手工“继续”）**：
  `/tmp/lode-live-autoloop-20261217`，目标是一句完整的 Lodestone 收敛 prose。
  - `run-3bcc56211cff4c92-p006b22e89a000001`：第 1 轮，2 个 `add_lode`（2/2 ok）→ loop 自动续。
  - `run-d51c7d6e006f72f0-p006b22e8a4000002`：第 2 轮，6 个调用
    （absorb→converge→self_sign→compress→move_pointer→read，6/6 ok）→ loop 自动续。
  - `run-e6b525156be3a2f9-p006b22e8a9000003`：第 3 轮无工具调用 → **自动停止**。
  - 最终 `/v1/chat` 返回 `success=true`、`impasse=false`，耗时约 19.85s；
    `autoloop2-slice` 为 aligned、摘要 `Settled.`、指针移动。
- live 事件：`/tmp/lode-live-autoloop-20261217/events/`（3 个 period 文件）。

## 边界（仍要处理）

- **period 身份**：续接每次都是新的 period（新的 period id；续接的 user 输入不同，
  `derive_job_id` 也会不同）。`/v1/chat` 返回的外层 `job_id` 仍是原始输入的 job_id，
  `period_id` 是最后一轮。这个血缘/恢复规则需在 UI/账里明确；本轮未改身份协议。
- `cycle_cap`（默认 7）现在是自动轮数上限；到顶的停止和“完成”要能区分（当前只有 loop
  结束后最后一个周期 outcome）。
- 真 LLM 仍是**给步骤**的半自主；自动接续解决的是“一轮结果出来后继续”，不是选择目标。
- live 证据仍不在 CI（确定性回归测试在 CI）。
