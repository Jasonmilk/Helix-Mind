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
  再跑一个 period；**直到无工具调用自然停止**。**默认不设固定轮数上限**
  （owner 2026-12-17 纠正：`cycle_cap=7` 是拍脑袋常数，不能拿来做自动接续的天花板）。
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
- **无默认轮数上限回归**：
  `continued_loop_has_no_small_default_turn_cap` → passed：伪模型连续 8 轮都要用工具，
  第 9 轮才收尾；loop 仍能走完（旧的 7 轮 cap 会提前停）。
- **真 LLM（Agnes 2.5 flash，免费；无手工“继续”）**：
  `/tmp/lode-live-autoloop-20261217`，目标是一句完整的 Lodestone 收敛 prose。
  - `run-3bcc56211cff4c92-p006b22e89a000001`：第 1 轮，2 个 `add_lode`（2/2 ok）→ loop 自动续。
  - `run-d51c7d6e006f72f0-p006b22e8a4000002`：第 2 轮，6 个调用
    （absorb→converge→self_sign→compress→move_pointer→read，6/6 ok）→ loop 自动续。
  - `run-e6b525156be3a2f9-p006b22e8a9000003`：第 3 轮无工具调用 → **自动停止**。
  - 最终 `/v1/chat` 返回 `success=true`、`impasse=false`，耗时约 19.85s；
    `autoloop2-slice` 为 aligned、摘要 `Settled.`、指针移动。
- live 事件：`/tmp/lode-live-autoloop-20261217/events/`（3 个 period 文件）。

## 按需刹车：不重复同一轮

- loop 记录每轮的 signature：**这轮工具调用（含 args） + 这轮工具结果**。
- 若 signature 之前出现过 ⇒ 没有新进展：停止，`success=false`、`impasse=true`，
  并把理由写进 `reasoning_output`（“同样的工具调用与结果重复，无法看到新进展”）。
- 这不是固定轮数上限；参数不同或结果变化都算新观察。`seen` 记录**整段 loop 的历史**
  （不是只比相邻两轮）：A→B→A 的重复同样会被抓住；测试
  `continued_loop_stops_on_repeated_tool_rounds_without_new_result` 和
  `continued_loop_stops_on_a_b_a_cycle_too` 通过（后者在第 3 次推理停止，不是轮数上限）。
- 还不够：token / 时长预算、用户取消；“不断产生全新 signature”的无限新调用仍无刹车。

## 边界（仍要处理）

- **period 身份（2026-12-17 补链）**：续接每次仍是新 period；续接前设置
  `context.resume_period = 上一轮 period_id`，所以该轮的 `context/inject.resume_from`
  指向前一轮，**续接 period 不再各自成根**。`/v1/chat` 返回的外层 `job_id` 仍是
  原始输入的 job_id，`period_id` 是最后一轮；UI/恢复是否按 period 链取，仍需确认。
- **不再用 `cycle_cap` 当自动接续上限**。停止条件是“这一轮没有工具调用”（或重复无进展）；
  安全边界
  应是用户取消 / 预算 / 显式运维刹车，而不是隐藏的小常数（对照：OpenAI Agents SDK
  新 runtime 默认 `max_turns=None`；LangGraph 默认递归上限 10,007，而不是 7）。
  token/时长/用户取消还没做；无进展刹车已做（见上）。
- 真 LLM 仍是**给步骤**的半自主；自动接续解决的是“一轮结果出来后继续”，不是选择目标。
- live 证据仍不在 CI（确定性回归测试在 CI）。
