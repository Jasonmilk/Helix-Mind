# 真 LLM 回合 · Lodestone 全链（2026-12-17 01:55–01:58 CST）

> 这次不是只到 gRPC 单测：真实的 Anaphase 回路 + llama-swap 的 `coder-3b`
> + Tentacle + Helix-Mind（临时库）跑了一轮 `/v1/chat`，模型发出 8 个
> `lodestone` 工具调用，全部执行。**但计划是 prompt 里给定的；不是 Helix 自主决定收敛方案。**

## 条件（全部临时：`/tmp/lode-live-20261217`）

- 推理：`llama-swap -config ~/llama-swap/config.yaml -listen 127.0.0.1:8080`，模型 `coder-3b`。
- 工具：`helix-tentacle/target/debug/tentacle --transport grpc --grpc-port 50051 --plugins-dir ./fixtures`。
- Mind：`helix-mind-cli -c /tmp/.../helix-mind.toml run`；临时 sqlite/wal/lodestone_dir。
- 身体：`anaphase --config /tmp/.../anaphase2.toml`，`ANAPHASE_SESSION_EVENTS_PATH=/tmp/.../events2`；
  `mind` / `tentacle` / `reasoning` health 均 `ok=true`；**tuck 未配置（ungoverned，测试态）**。
- 请求：`POST http://127.0.0.1:50061/v1/chat`，prompt 是“Reply with ONLY this JSON in a ```json fence …”+ 8 个给定 calls。

调用计划：`add_lode`(live2 topic) → `add_lode`(live2 slice) → `absorb` → `converge` →
`self_sign`(helix) → `compress` → `move_pointer` → `read depth=lodes`。

## 两次读数的差别（真实发现）

1. **首轮** `job_id=run-78708d40f96b6ea2`：8 个工具调用确实执行；前 7 个 ok，
   第 8 个 `read` 的 **工具结果 JSON 没有顶层 `ok`**，所以 `Expect::Ok` 判 `exec_ok` 失败
   ⇒ `verdict=Unmet`、`turn/end.success=false`（尽管存储里的状态早已对齐）。
   **修复**：`GrpcMindAdapter::lodestone` 的 `list` / `read` 返回加 `"ok": true`；
   adapter 测试加断言。
2. **第二轮**（修复后，fresh session/events；同一临时 Mind 库）`job_id=run-13495049c5783b1c`：
   - `tool/call=8`，`tool/result ok=8`；8 个 check 全部 pass。
   - **`verdict=Met`，`turn/end.success=true`，`model=coder-3b`**。
   - `/tmp/.../response2.json`：`success:true`。
   - 最终卡：`sessions/live2-20261217.md`；`live2-slice` = `aligned`，有
     `summary: The settled conclusion.`，旧正文在 `# 沉淀区` 的 `live2-slice-full`（compress）。
   - `pointers.json`：`live2-topic → live2-slice`；
     `lodestone-events.jsonl`：`self_sign`（signer=helix, reason="I stand on this now"）seq 12，
     `move_pointer` seq 14。

## 证据文件（临时，重启清理会丢）

- `/tmp/lode-live-20261217/events2/run-13495049c5783b1c-p006b22d0f1000001.events.jsonl`
- `/tmp/lode-live-20261217/response2.json`、`prompt2.txt`
- `/tmp/lode-live-20261217/data/lodestone/sessions/live2-20261217.md`
- `/tmp/lode-live-20261217/data/lodestone/pointers.json`
- `/tmp/lode-live-20261217/data/lodestone/lodestone-events.jsonl`

## 诚实边界

- ✅ 真实的 **LLM → 工具调用 JSON → Anaphase loop → lodestone builtin → Mind gRPC →
  mddag → 自签/指针 → 证据/verdict** 已跑通；`coder-3b` 真模型出的 tool call。
- ❌ 计划由 prompt 给定，**不是** Helix 自主选择话题/片/阈值/收敛时机；
  不能把这个记成“自主语义决策已验证”。
- ❌ 没有 threshold 计数/自动提示、没有人类补签路径、没有跨会话 library/index；
  没有改真实根数据（全在 `/tmp`）。

## 额外自然语言探针（不是成功样本）

- 第二轮成功之后，发了一条自然语言：“请用 lodestone 工具读取 … live2 卡的 lodes 概览
  （depth 用 lodes）… 片 live2-slice 现在是什么状态？”
- `job_id=run-d0aa51eec669cf26`：模型**只调了 `op=list`**（返回卡名），没有调 `op=read`；
  随后答“片 live2-slice 现在是活动状态。”（存的真实状态是 `aligned`）。
  **`/v1/chat` 仍返回 `success:true`** —— 因为现有 check 只看工具执行 `ok`，不看答案对不对。
- 结论：**“自主选择读深度/依据状态回答”仍没有成立**；`success:true` 不能当语义正确。
  已把工具描述改得更明确：“要读状态、概览必须用 `op=read`，不要用 `op=list`”；
  需下一轮真跑复核（此处不把改文案当已验证）。
- 事件：`/tmp/lode-live-20261217/events2/run-d0aa51eec669cf26-p006b22d163000002.events.jsonl`

## Agnes 3.0 flash 复核（2026-12-17 02:11–02:15 CST，免费上游）

用户提示 3B 可能坑了我们，改用 Agnes 的 flash 免费模型（经 FlowModus 免费供应商 key；
临时目录 `/tmp/lode-live-agnes-20261217` / `reasoning_model="agnes-3.0-flash"`，
没有 llama-swap；服务：Tentacle + Helix-Mind + Anaphase）。实际读数：

- **8 步给定计划**（同一份 JSON plan，只是卡片换成 `sessions/agnes-20261217.md`）：
  `job_id=run-2113556666485284`，`model=agnes-3.0-flash`，`tool/call=8`，
  `tool/result ok=8`，`verdict=Met`，`success=true`，5.1s；指针
  `agnes-topic → agnes-slice`、`self_sign` 等 journal 正确。**与 3B 的给定计划结果一致。**
- **自然语言读取探针**（“读取 … 的 lodes 概览，再回答片 agnes-slice 状态”）：
  `job_id=run-991129add6844919`：**这次真的调了 `op=read depth=lodes`**
  （3B 当时错调了 `list`）；结果里 `agnes slice [aligned]` 真实出现。回复是原始工具 JSON，
  没按“一句中文”转述，但读对了。`verdict=Met`、`success=true`。
- **自由目标整链**（只给目标、给步骤，不给 JSON）：`job_id=run-2e0c6289deed797d`
  模型只发了第一步 `add_lode open-topic`，然后自己说“无法在一个回答里把后续步骤全部执行完”；
  `success=true`（因为那一步工具 ok）。继续一句“继续”后 `job_id=run-7b3003850514bafb`
  只调了 `list`，仍没把剩余步骤做完。
  ⇒ **agnes 比 3B 更会按提示选对 read；但“自主一发完成整链”仍未成立**；
  并且 `success=true` 仍只表示本轮工具执行通过，不等于目标完成。

证据（临时，服务已停止；含 key 的临时 config 已删除）：
`/tmp/lode-live-agnes-20261217/{events,response_plan.json,response_nl.json,response_open.json,response_open2.json}`。
