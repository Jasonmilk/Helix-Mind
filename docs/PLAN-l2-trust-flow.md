# L2 trust, provenance & turn-flow plan (2026-12-22)

用户同意上一轮建议后的执行计划。目标不是再堆 claim，而是让 L2/记忆“可信、可解释、看得见”，并修掉 live 里已证实的伪记忆污染。

红线：**不启动 v2**；不把 mock/隔离测试说成 live；不把 L2/L3 合成一个真相库；不做无签名自动准入。

## P0 — 切断 startup smoke 记忆污染（hotfix） — DONE 2026-12-22

现状：live DB 有 20 条 L3 + 1 条 L1 `Calculate 2 to the power of 10` 烟雾记忆；最新一条在
2026-12-21T16:39:01Z（本轮多次重启后新增）。这些记忆的 session 已不在 index，Cellrix 证轨把它们标为
`来源未知`。这不是 Helix 的错觉，是系统持续泄漏。

- 启动 smoke（无 `--input` 时）不得写 memory/L3/life_records；仅清 `session_events_dir` 不够。
- 对现有 smoke 节点做一次可回滚的 retire/清理（先备份 DB）；验收：重新启动后不新增、检索不再命中。
- Cellrix：session 不在 index 的旧记忆标为 `旧经历已归档 / 当前索引未收录 + session id`，不叫 `来源未知`。
- 测试：两次启动无新 smoke memory；正常记忆仍可写；UI 标签断言。
- **出口**：live 重启后 `Calculate 2` 记忆不再被检索；新产生数为 0。

## P1 — Instruction / Claim / Episode 三泳道契约与溯源 — DONE 2026-12-22

- `Instruction`（CLAUDE.md 类）≠ `Claim`（L2）≠ `Episode`（L1/L3 记忆）。
- 保留独立存储/规则；统一 context manifest：每条标明 `kind`、来源、是否进入 prompt、是否被预算截断。
- L2：保持 Citable/署名/版本/slot/formal/撤回 + 推导；不能自动把记忆当 claim。
- L3：增加结构化 source 信息（session id、turn/seq、说话人、时间、原文片段），不再只靠正文 `Session:` 字符串。
- 文档：`docs/spec/l2-context-lanes-v0.md`；trace 里能看出 memory 与 claims 各占什么、被截掉什么。
- **出口**：同一轮 trace 能区分三类来源；“来源未知”不再混指三类。

## P2 — memory → claim 候选桥 + 受控滚雪球 — DONE (pending proposal + formal snowball; no auto-promote)

- 记忆只能成为 **candidate/proposal**：标 `claim_kind=observation`，带 memory provenance；
  未走签名/准入前不可 Citable，不可当 premise。
- 已有 `verify_derivation` 给 green 候选；补清晰的人工/签名准入路径（已有 `L2AdmitDerivation`），
  让“候选 → 签名准入 → 变 Crystal → 下一轮前提”可演示；不自动准入。
- 测试：候选未准入不可用；准入后可作前提；撤回后退出 Citable。
- **出口**：一条可复核的“memory observation → candidate → signed admit → premise”证据链。

## P3 — 来源优先（web_search）+ 解释型知识 — DONE 2026-12-22

- 对需要外部/时效事实的问题，若没有 Citable L2 来源，先 `web_search`；不能凭模型默认答。
- 搜索落 `SourceRecord`（URL/oldid/时间/摘录/hash）再成为 claim candidate；不能直接把搜索当已验证。
- L2 `verify_derivation` 只做 algebra-v0 多项式验证；补 `claim_kind=model/mechanism` 的解释/推导预期说明，
  不把 green 写成“理解为什么”。
- **出口**：trace 可见 search call 与来源；spec 写清“代数验证 ≠ 机制理解”。

## P4 — Cellrix turn-level 信息流（借 DSH 的语义，不借像素） — DONE 2026-12-22

- 每个 Turn 明确投影：`user → context(injection；默认折叠) → process(思维/工具/commentary；按 step 折叠) →
  final_answer → usage`。
- 加显式 `phase: commentary | final_answer`（不再由 UI 猜 `attempt` vs `reply`）。
- 最后一条最终答案固定展开；新过程插入中间默认折叠；旧过程自动收起；证轨保留原始顺序。
- 保持原始 event log 为 truth，UI 只是 projection；不重排、不改写事件。
- **出口**：Cellrix 页面测试 + live 会话可见；最终答案在刷新/多步后仍保留。

## 实施顺序

1. P0（必须先做，live 先止损）
2. P1（契约 + 溯源；与 P0 联合验收）
3. P2（候选桥/准入；有证据后）
4. P3（搜索触发 + 解释型）
5. P4（Cellrix）

每阶段都：写代码/文档 → 跑测试 → live 实测/重启 → 记录证据 → commit，才标 done。

## P4 follow-up (after user screenshot review, 2026-12-22)

- User rejected the first P4 result as nested "套娃" and default-open memory list. Reworked:
  one `turnproc` per message with flat event rows (`procLineHtml`); separate compact `上下文注入`
  fold derived from context_manifest; no `loopstep`/`procgroup` groups; context 三泳道 default
  collapsed; episode list in its own `memlist` with one-line excerpt summaries.
- Evidence: docs/evidence/l2-ui-review-2026-12-22.md + screenshots.

## P4 follow-up 2 — DSH-derived aesthetic pass (2026-12-22)

Read actual DSH host chat CSS/TSX from the installed asar and the user-provided dsh-claude-style
plugin. Moved CSS into the *main* page (earlier CSS was wrongly inserted into `/frame`), removed
assistant card chrome, adopted 14/13px quiet rows with 14px icons and hairlines, 33px process row,
24px reasoning/tool rows, 141px code-styled context body with direct compact memory rows. Details:
docs/evidence/l2-ui-review-2026-12-22.md + screenshots.
