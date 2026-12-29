# Gemini 四份提案 · 审查与证据登记（2026-12-29）

- **状态**：`REVIEW_RECORD`；不是新规范、不是实施授权。
- **来源**：[提案 1/4](/Users/jason/Downloads/gemini提案-2026-12-29/提案1-4.md)、[提案 2/4](/Users/jason/Downloads/gemini提案-2026-12-29/提案2-4.md)、[提案 3/4](/Users/jason/Downloads/gemini提案-2026-12-29/提案3-4.md)、[提案 4/4](/Users/jason/Downloads/gemini提案-2026-12-29/提案4-4.md)（Accountable 2026-12-29 交阅）。
- **审查者**：本 agent；Accountable 尚未拍板归位；**未改这四个源文件**。

## 1. 总判

`CONDITIONAL REVIEW`：1/2 可作候选哲学/边界稿；3 不另起来源（与已签 rollout 重复且状态过时）；4 独立挂起、术语与边界先修。
GM 已接受硬错与修改方向。**无实施授权；P2 Gate 2 已窄签（Accountable 2026-12-29），P3 仍未进。**

## 2. 硬冲突与已收口修法

| 问题 | 事实 | 处置 |
|---|---|---|
| **AITL 撞名** | 既有 [AITL-CONTRACT.md](../helixECO/canon/AITL-CONTRACT.md) 定义 AITL=助理 agent 在环（权限边界）；提案 4 把它改成“跨 Agent 身份核验” | GM 撤回重定义；新层占位 `CallerVerify`（全仓已搜无此名）。正式名待查重+新 ADR。**此后 Accountable 进一步澄清：AITL 的原始意图本就比权限表更广**（社会代理/中介/握手），见 [AITL 原始意图](<../guidance/AITL-ORIGINAL-INTENT-2026-12-29.md>)；旧 AITL 契约只作权限子集，不是完整 AITL |
| **把已签 O1-A/O2/O5 重列待拍板** | 提案 3 第 97–102 行仍列；但 [v4 计划](../PLAN-job-runtime-v4-prototype-2026-12-26.md) 第 8–11 行早已签 | 删除“待拍板”；已签基线不动。真正待裁：`helix-mind:O3-B` 与阶段门槛。`anaphase O-3`（stage 事件持久化）**已完成**（`anaphase-helix/docs/PLAN.md:84`），不是 `helix-mind:O3` |
| **“哲学在上”压过事实** | 提案 1 第 10 行；[VISION.md](../VISION.md) 第 20、216–220 行（2026-12-19 更正）说事实有最终判决权 | 改为“**哲学约束方向、提出可证伪假设；可重放事实/外部证据拥有最终判决权**；技术违背方向时改技术，原则推断违背事实时改原则或明列例外” |
| **9 公理 vs 现有 7 承诺重复** | `COLLABORATIVE-MIND.md` 已有 7 承诺 + 2 关系 + 5 问；提案 1 另立 9 公理 + 7 问 | 不另立第二本宪章；只把新增 2 条（信任/感知/执行分离、机制稳固/策略可换/自主渐进）+ 新否决问做 diff 合并，**待 Accountable 确认归位** |
| **低风险免扰 vs O1-A** | 提案 4 的“低风险免扰”若涵盖 StopJob，会和已签“所有 StopJob 须人类 AllowedOnce”冲突 | GM 已明写：**StopJob 绝不适用“低风险免扰”**。其他普通操作可另按风险分级 |
| **重启不可重刷** | 提案 4 写成已就绪；实际只有 O3-A 的 `boot_epoch` 仿真失效 | 明写真实持久消费待 **O3-B**；未签前不声称已做到 |
| **触手拆分 / 全部出站经 Tuck / 无直连公网** | 是目标边界，不是已核现状 | 标为“待 Tuck/Tentacle 只读盘点”，不是既成事实；不进入 Gate 2/3 |

## 3. 边界稿与状态修正

- **提案 2** 保留为边界候选底稿；`helix-runtime` **仅未来概念名**，未批为包/新仓/workspace；`Tuck/Tentacle` 待扫描。其“先对账并修真病灶，再拆边界”的顺序与 12-28 解剖一致。
- **提案 3** 废除平行正文，改为引用已签 [rollout 计划](../PLAN-rightbrain-prefrontal-rollout-2026-12-27.md) 的指针；不再另起一份 R0–R5。
- **提案 4** 移出原 AITL 名称、独立挂起。**`CallerVerify` 在 helix-mind/anaphase 全仓搜无撞名（2026-12-29）**，仍是临时占位；正式定名要查重 + 新 ADR。
- **当前状态**：P2 独立轻复核首轮 `REQUEST_CHANGES` → 5 个阻断 + 1 个计划旧排序已修复 → **复审 `PASS_WITH_NOTES`**；
  当前 30/30、mutants 21/21；result sha `c1457f2cfa7ddc198bb290f87dd0a2a50cc28835752ae28244291ec50b080120`；
  **Accountable 2026-12-29「窄签确认!」→ Gate 2 已窄签（仅 P2 内存语义证据）；未进 P3**（详见 [P2 修复回应](rightbrain-task-p2-review-response-2026-12-29.md)、[复审](rightbrain-task-p2-independent-light-review-recheck-2026-12-29.md)）。

## 4. 外部研究数字：本轮核到什么程度

**方法限制**：2026-12-29 再试 `web_search`/`advanced_search`，搜索恢复；但 `web_fetch` 直抓官方 PDF/arXiv 仍被本地 DNS 私网解析（198.18.x）挡掉（SSRF），**没有读完一手全文**。以下“已核”指官方页索引摘要 + 多家独立报道/会议页/arXiv 元数据交叉一致；不能替代正式引用前的原文页码核验。

| 声称 | 本轮结果（2026-12-29） |
|---|---|
| DeepMind *Security Oversight Agent*，2026-12 | **存在**：[官方 PDF](https://deepmind.google/documents/63/SecurityOversightAgent.pdf)；[The New Stack](https://thenewstack.io/deepmind-security-oversight-agent/) |
| >30m calls / 7 days / 65.5% 无 LLM / 1.43% flagged / $0.0014 per call / 跨会话 80.0% | **有来源支持**：官方摘要 + [The New Stack](https://thenewstack.io/deepmind-security-oversight-agent/) + [ANTM 拆解](https://www.antm.ai/articles/deepmind-security-oversight-agent-tool-calls-1-43-percent-flagged-read-closely)。4× 是 against AI-only；3×/2.2× 的口径有报道争议，勿混用 |
| `multi-CaMeL` arXiv 2610.05640，ASR **12.9% → 0.2% → 0.0%** | **已核**：[arXiv](https://arxiv.org/abs/2610.05640)、[NeurIPS 页面](https://neurips.cc/virtual/2026/loc/paris/175598) |
| `PMPA` arXiv 2609.13889，OpenClaw **55.5%**、Claude Code **81.7%** | **有来源**：[arXiv](https://arxiv.org/abs/2609.13889) 及独立报道/索引标题 |
| `ChronoMem` 2607.27773、`FIDES` 2505.23643、`A-MemGuard` 2510.02373 | **存在**：[ChronoMem](https://arxiv.org/abs/2607.27773)、[FIDES](https://arxiv.org/abs/2505.23643)、[A-MemGuard](https://arxiv.org/abs/2510.02373) |
| `A-MemGuard` 100→2.13 | 是 **EHRAgent 场景**；有二手来源。不要外推成所有场景“均降>95%” |
| Meta *Agents Rule of Two*（2025-10-31） | **存在**：[Meta 官方博客](https://ai.meta.com/blog/practical-ai-agent-security) |
| `postmark-mcp` 1.0.16 BCC 外寄 | **确认**：[Postmark 官方声明](https://postmarkapp.com/blog/information-regarding-malicious-postmark-mcp-package)、Palo Alto/Qualys 报道 |
| FIDES 安全标签可伪造 | 有 [Trust Me, Bro 研究](https://labs.apisec.ai/research/articles/trust-me-bro-forging-security-labels-fides) 支持方向；**“Case 126767”未找到** |
| Anthropic 0.1%→5–6% / 84%、Unit 42 78.3%、LLMail 16.6%、Ona/Falco、EchoLeak | **仍未核**（GM 亦注明） |

- 数字/论文仍**不能直接写进 ADR 或当作 Helix 的验证结果**；需主源链接/页码/表号，且不能把前沿论文当实践已证。
- 不依赖论文真假也可保留为“待验证的工程方向”：确定性规则优先的瀑布、上下文外污点状态、工具描述哈希、记忆写入机械盖来源戳。它们是假设，**不是 Gate 2/P2 的证明**；不进入当前主线。

## 5. 未做/不声称

- 未改四份提案源文件、未改 `COLLABORATIVE-MIND.md` / `VISION.md`（本记录只是 review）；不把“审查通过/建议”当已合入。
- 未做 `Tuck/Tentacle` 现状盘点（B 未开工）；未运行 Anaphase `cargo test`。P2 独立轻复核已做并复审 `PASS_WITH_NOTES`。
- 未批准 `helix-runtime`、`CallerVerify` 正式名、任何安全实现。

## 6. 后续补记（2026-12-29）

- 按 Accountable「同意! 执行!」完成只读拼图：[跨仓盘点](anaphase-crossrepo-inventory-2026-12-29.md)、
  [只读基线（cargo test 尝试 + 变化共现）](anaphase-baseline-readonly-2026-12-29.md)、
  [waiver / K-033 选项](anaphase-waiver-k033-options-2026-12-29.md)。§5 的“未做盘点/未运行 cargo test”是
  **成稿时**状态；现在以这三份报告为准，本稿对提案的审查结论不改。
  **后续已闭环：9 个既有失败按独立提交修复；最终全量 exit 0，56 个测试目标
  599 passed / 0 failed / 11 ignored（单次运行）。见 [最终 0-failure 基线](anaphase-final-0failure-baseline-2026-12-29.md)；
  修复前清单与诊断见 [只读诊断](anaphase-run-cycle-pipeline-failures-diagnosis-2026-12-29.md)。**
