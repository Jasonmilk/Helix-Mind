# R4-B 执行卡（lead）：最终全量门与 phyt-DNA 旧内核暂留归档（2027-01-02）

- **状态**：**自验完成并已获推送授权（lead，2027-01-02；卡定门 GREEN）**：R4-B 卡定最终全量门已通过；额外旧内核手动集成红经 Accountable 接受为既有残余；已分仓本地提交；Accountable 2027-01-02 已复核并回复“同意push!”，授权本轮 push。
- **依据**：[R4 预研与分期建议（含裁定与 phyt-DNA 口径）](R4-preplan-default-switch-closure-2027-01-02.md)、[R4-A 目标卡](db-agent-handoff-r4a-default-switch-and-deployment-2027-01-02.md)、[phyt-DNA README](/Users/jason/Developer/Jasonmilk/phyt-DNA/README.md)、[phyt-DNA VISION_self](/Users/jason/Developer/Jasonmilk/phyt-DNA/VISION_self.md)、[ECOSYSTEM](/Users/jason/Developer/Jasonmilk/helix-mind/docs/helixECO/ECOSYSTEM.md)、`phyt-DNA/DEPRECATE.md`、`phyt-DNA/archive/README.md`、`helix-mind/docs/helixECO/handoff/HANDOFF.md`。
- **前置与新基线（2027-01-02，R4-A 已验收并推送）**：`Tuck 150005b`、`anaphase-helix 2528404`、`helix-mind 8d475fa`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix 9c1e004`；六仓 clean 且本地=`origin/rs`。R4-B 全量门与旧内核暂留指针均以此为基线。
- **写范围**：
  - `anaphase-helix`：仅 `docs/DEPRECATE.md` 退役/暂留条目及必要指针/文档（不改代码、不删旧代码、不改默认、不改测试语义）；另经 Accountable 2027-01-02 批准，仅修 `ci/guards.toml` 的 `config-fields-classified` 既有失效锚点（见“R4-B 范围批准记录”）；若全量门暴露必须的测试/修复且在本卡停止线内，先停下报告范围。
  - `Cellrix`：仅在 Q4 已授权范围内继续修 PTY flake / 全量门暴露的相关最小测试问题；其他失败停下报告。
  - `Tuck`：默认只读（若全量门暴露回归且确属 R4 引入，停下报告范围）。
  - `helix-mind`：只读（验收记录/归档由 lead 写；`handoff/HANDOFF.md` 指针由 lead 起草并经 Accountable 确认/写入，db-agent 不直接改）。
  - `FlowModus`、`helix-tentacle`：只读。**不 commit / push / merge。**
- **不做**：**旧内核暂不维护、不删除/不移动/不重构旧 `run_cycle`/`pipeline`/旧内核代码与测试**；不复制旧内核正文到 archive/handoff/DEPRECATE；不改 R4-A 默认/legacy opt-in/Tuck 行为；不做 R5；不调真实外部模型/免费 API/真实 key；不改本机 live 配置/密钥；不新增第二事实源/重复清单。

## 已定口径（Accountable 2027-01-02）

- **归档 = 暂时留着**：按 phyt-DNA 方法，**先留指针在 handoff**，旧代码保留；等 Accountable 试稳后，**先定约 2 个月之后再评估删除**（暂定 2027-03-02；若稳定试跑更晚则顺延，以 Accountable 通知为准）。实际删除不在 R4-B 执行，需后续 Accountable 明确批准。
- **phyt-DNA 原则**：状态现量、不抄成正文；`HANDOFF.md` 是“指针，不是容器”，其“下一件”由人写（agent 不擅自覆盖）；副本只能是投影+指针、不得成为第二事实源；归档不是删除、退役/清理要有日落/复核与后续死亡证明；授权须具名并留痕。
- **Q5 全量门**：R4-B 做最终一次全量门（Anaphase all-targets、1377s guards、ignored E2E、Tuck 全量、Cellrix 全 workspace 全量），R4-A 不重复全量。**签收前必须至少一次全量真实 exit 0，不能用“未跑全量”签默认切换完成。**
- **治理（吸收 YB）**：**本卡 R4-B 已获 Accountable 2027-01-02 授权由 lead 自行决定**；获批卡内技术自决项留记录（改了什么/依据/读数），Accountable 可翻账、叫停、回滚；自决范围仅限本卡并带日落；范围/默认/跨仓变更回 Accountable。

## R4-B 范围批准记录（Accountable，2027-01-02）

- **触发**：全量门运行 `python3 ci/check_guards.py` 时，`config-fields-classified` 报 CHECKER ERROR：原 `from` 锚点在 `src/governance_tests.rs` 出现 0 次。lead 核查确认该失效在 R4-A 推送前基线 `aba390d` 即已存在（SD-09 提交 `aa00d85` 在 `bind_state_path` 与 `events_log_path` 之间插入 `cap_http_bind`），不是 R4-A 回归；13 个 guard 中其余 12 个锚点唯一。
- **Accountable 决定**：在 R4-B 范围问答中明确选择 **“允许仅修该 guard 锚点，继续 R4-B”**。
- **批准的最小改动**：仅修改 `anaphase-helix/ci/guards.toml` 的 `config-fields-classified` 条目：`from` 从 `bind_state_path` + `events_log_path` 改为相邻的 `judge_model` + `bind_state_path`；`to` 从 `events_log_path` 改为 `judge_model`；仍通过移除 `bind_state_path` 验证同一字段分类 invariant，`test`/`file`/`k_id` 不变；附注释说明 SD-09 原因。验证新 `from` 在源文件恰好出现 1 次。
- **边界**：不改产品代码、不改测试语义、不弱化或跳过 guard；其余超范围问题仍按停止线停下报告。该范围扩展以本记录与 R4-B 验收报告/验收记录为准，Tuck 全量门在此决定前已在后台启动，不受影响。

## 额外手动测试失败的 Accountable 决定（2027-01-02）

- **发现**：lead 在卡定门之外额外运行本地旧内核手动集成 `tentacle_live`（`cargo test --test tentacle_live -- --ignored --test-threads=1`）：**2 passed / 1 failed**，`tentacle_live_run_cycle` 在 `tests/tentacle_live.rs:172` 断言 ledger 1 条实际为 0；`--exact` 复跑同红。`tentacle_live_met`、`tentacle_live_unmet` 通过。R4-A 与 R4-B 均未修改 `src/run_cycle`、`src/pipeline`、`tests/tentacle_live.rs` 等相关路径（`git diff aba390d..2528404` 为空；R4-B 无 `src/`/`tests/` 改动），属既有旧内核手动集成红，不在卡定门与写范围内。
- **Accountable 决定**（问答选项原文）：**“接受为既有残余，继续完成 R4-B（不 push）”**。即：不修旧内核、不改断言、不隐藏；把它作为卡定门之外、既有且不修的残余完整记录；继续完成必需门、报告、验收与本地提交；仍须 Accountable 另行明确授权才 push。
- **报告口径**：只能写“卡定最终全量门通过”，并同时逐项披露上述既有旧内核手动集成红；不得写成“全部 ignored/全部本地测试全绿”。该项保留在 R4-B 报告与验收记录的残余中。

## 必做

### A. 最终全量门（R4-A 之后；按此顺序，构建 Tuck 先行）
1. 基线核对：六仓 clean 且本地=远端；记录 hash；先构建 `Tuck`（`cargo build -p tuck --bin tuck --features gateway,access,audit_chain`）。
2. **Tuck 全量**：`cargo test --workspace --all-features --no-fail-fast`（按仓规；exit 0；记录 suite/通过数）。
3. **Anaphase 全量**：
   - `cargo test --all-targets --no-fail-fast`（约 50 分钟；最终必须 exit 0；记录 suites/passed/failed/ignored 与耗时）；
   - `python3 ci/check_guards.py`（约 1377 秒；必须 13/13 verified、exit 0；记录耗时/WARN）；
   - ignored 本地 E2E：`cargo test --test up_tool_catalog_e2e -- --ignored --test-threads=1`（约 14 条，按 R4-A 结果；exit 0），以及 R4-A 新增/指定的其他本地真实默认路径 E2E；**排除调用真实外部免费 API 的测试**（如 `foundation_real_flowmodus_tuck_e2e -- --ignored` 需要真实外部模型/额度），在报告中逐条列明未跑项与原因；
   - 静态：`python3 ci/check_line_budget.py --root .`、`python3 ci/check_adr_refs.py`、`python3 ci/check_ci144_profile.py`、`git diff --check` 等（按 R4-A 后仓规）。
4. **Cellrix 全 workspace**：`cargo test --workspace --all-features --no-fail-fast`，**必须 exit 0**（Q4：不接受环境边界；如 3 条 PTY 或相关失败复现，按 R4-A 已授权范围修复后重跑完整 workspace，不用单项通过替代全量；其他失败停下报告）。记录 suites/passed/failed/ignored、环境（安静/串行/并发）。
5. 若全量门发现 R4 引入的回归：允许在写范围内最小修复并重跑受影响及最终全量；不得通过忽略/删除测试、放宽断言、`--skip` 等变绿；若需超出写范围，停下报告。最终证据须是一次完整干净 run（含所有命令/退出码/原始日志）。

### B. phyt-DNA 旧内核暂留归档（不删代码）
1. **不删/不移/不重构旧内核**：`src/run_cycle`、`src/pipeline`、legacy HTTP/stdio、旧测试全部保留（legacy 只在 R4-A 后作为显式弃用 opt-in；默认仍 Foundation）。R4-B 不签“旧内核已删除”。
2. **`anaphase-helix/docs/DEPRECATE.md` 条目**：新增 legacy runtime 退役/暂留条目（拟 DEP-004，按现有格式），至少含：对象（`run_cycle`/`pipeline`/legacy 入口）、原因、替代（Foundation/R3 路径）、状态（deprecated / temporarily retained）、**复核/可清理日期 ≈ 2027-03-02（两月后；按 Accountable 稳定试跑确认，可顺延）**、指针（ADR-0062/ADR-0061、handoff 指针）。**只留指针与摘要，不复制旧内核正文/状态快照到本文件**。
3. **`handoff/HANDOFF.md` 指针（人维护文件）**：Accountable 已确认落点为生态办公室的 `helix-mind/docs/helixECO/handoff/HANDOFF.md`。由 **lead** 在该文件留**一行指针**（指向上述 DEPRECATE 条目/ADR-0062 与复核日期），只放指针，不复制正文、不写易腐状态；不覆盖既有“下一件/批次”内容。db-agent 不直接改 HANDOFF.md；指针文案作为 R4-B 验收的一部分归档。
4. **无第二事实源/无重复**：不创建旧内核副本放入 `archive/`，不在 handoff/README 再写一份退役正文；指针路径必须可解析（可用既有 doc-pointers 检查；如有悬空必须修正/报告）。
5. **后续清理（不在 R4-B 执行）**：约 2 个月后（暂定 2027-03-02 为提醒/复核点）**到期再议**；实际清理需 Accountable 届时再决定，不自动删除。若届时决定清理，按 phyt-DNA `DEPRECATE.md` 补死亡证明/归档指针并移除旧内核代码/测试；R4-B 报告须记录此提醒日期/未来动作，不把未删说成已归档完成。

### C. 证据、报告与验收
1. 报告：`/Users/jason/Doubao/chats/2026-12-30/new-chat/REPORT-r4b-full-gates-and-legacy-archive-2027-01-02.md`；原始日志/证据：`…/assets/r4b-full-gates-and-legacy-archive-2027-01-02/db-evidence/`。
2. 报告必须含：六仓基线与最终状态、全量门各命令/退出码/耗时/通过/失败/忽略计数（含原始日志文件名）、环境与重试历史（任何重试都记）、静态门结果、Cellrix 3 条 PTY/全量门结果、DEPRECATE 条目与 HANDOFF 指针文案/落点、未删除旧代码证明、指针路径解析检查、敏感扫描 0、残余与未做项（尤其实际删除未做）。
3. 只签“最终全量门 + phyt-DNA 暂留/指针归档”；**不签**旧内核物理删除、R5、默认切换（R4-A 已签）。
4. lead 验收后分仓本地提交（文档/有限修复）、写 helix-mind 验收记录与归档；未获 Accountable 明确授权不 push。

## 停止线
- 需要删除/移动/重构旧内核、修改 R4-A 默认/legacy/Tuck 行为、改 FlowModus/helix-tentacle、做 R5 → 停下报告。
- 全量门失败需要超出写范围修复、或只能靠改测试语义/跳过/忽略/放宽断言变绿 → 停下报告，不假绿。
- 需要调用真实外部模型/免费 API/真实 key、修改本机 live 配置 → 停下报告。
- 需要改写 HANDOFF.md 的人写“下一件/批次”或覆盖既有内容 → 停下报告；指针落点已由 Accountable 确认，由 lead 追加一行指针（不覆盖）即可。
- 任何把“指针/暂留”写成“已删除/已归档正文”的表述 → 停止并改正。

## 执行治理
- R4-B 已获 Accountable 2027-01-02 授权由 lead 自行执行（不再逐项送审）；R4-A 已验收并推送，本卡按新基线执行。
- 获批卡内技术自决项留记录（改了什么/依据/读数）；Accountable 可翻账、叫停/回滚；自决范围带日落至此卡验收；范围/默认/跨仓变更回 Accountable。
- lead 分仓本地提交本卡允许的文档/验收（测试暴露的有限修复须在写范围内另记）；未获 Accountable 明确授权不 push；ADR/文档按仓规登记。

## 已定 / lead 决定（Accountable 2027-01-02 回答）

1. **handoff 指针落点**：确认放在生态办公室 `helix-mind/docs/helixECO/handoff/HANDOFF.md`；由 lead 留一行指针，不覆盖人写“下一件”。R4-B 开工时由 lead 起草/落盘。
2. **2 个月后到期再议**：暂定 2027-03-02 为提醒/复核点（若稳定试跑更晚可顺延）；有指针与提醒，到期再议，不自动删；实际清理届时另定。
3. **全量门范围/命令（lead 决定）**：直白说，就是把各仓“全部本地测试各跑一遍，必须 exit 0”：Anaphase all-targets + guards + 本地 ignored E2E、Tuck 全量、Cellrix 全 workspace 全量；不包含会调用真实外部免费 API 的测试（逐条列明未跑项）。这不是新增产品功能门槛，而是补上此前只跑专项留下的“未全量验证”缺口；约 1.5 小时，排队在 R4-B 最终一次做，失败不签 R4 完成。详细命令见 A 节。
4. **R4-B 由 lead 自行决定**：Accountable 2027-01-02 授权；R4-B 不再等你逐项批复。lead 仍按 R4-A 必须先验收的前置推进，R4-A 验收后按新基线复核本卡再派发/执行；Board 记录/证据/分仓提交由 lead 负责，Accountable 仍可随时查账、叫停或回滚。
5. **旧内核暂不维护**：有指针在，不会一忘；R4-B 不做清理、不加安全投入；只做 DEPRECATE 条目 + HANDOFF 指针；实际清理到期再议。

> 90/10 分工：db-agent 负责本卡实现/全量门证据（90%）；lead 负责独立抽验、handoff 指针落盘、验收记录、分仓本地提交（10%）。本卡只签 R4-B；不签实际旧内核清理、R5。

## 执行结果（lead，2027-01-02）

- **卡定门**：Tuck 构建 rc=0、全量 **524 passed / 0 failed / 8 ignored**；Anaphase all-targets **757 passed / 0 failed / 32 ignored**；完整 guards **13/13 verified，exit 0**；`up_tool_catalog_e2e --ignored` **15 passed**；`foundation_main_path --ignored` **3 passed**；`tentacle_caller_key_e2e --ignored` **1 passed**；Cellrix 全 workspace **770 passed / 0 failed / 8 ignored**；静态 4 项 rc=0。全部卡定命令一次完整运行（guards 预检锚点按批准修正后完整重跑一次）。
- **额外旧内核手动集成**：`tentacle_live` **2 passed / 1 failed**（`tentacle_live_run_cycle`，ledger 0≠1；单测复跑同红）。不在卡定门、非 R4 引入；Accountable 2027-01-02 已接受为既有残余并继续 R4-B（不 push），不修、不改断言、不隐藏；随后同日另行明确授权 push（“同意push!”）。
- **文档**：`anaphase-helix/docs/DEPRECATE.md` 新增 DEP-004（暂留；约 2027-03-02 复核；实际删除另行批准）；`helix-mind/docs/helixECO/handoff/HANDOFF.md` 第 62 行仅追加一行指针；新增引用全部可解析（历史 16 处既有悬空未动）。
- **未删旧代码**：`src/run_cycle`、`src/pipeline` tree 对象与基线相同（13/1 文件），`src/`、`tests/` 相对基线无差异，无删除文件；未写 DEATH-CERT。
- **本地提交（本轮获授权 push）**：`anaphase-helix` `53e572c`（guard 锚点）、`b928a80`（DEP-004）；`helix-mind` `2e34777`（HANDOFF 指针）+ 验收记录与归档（46 files，本地验收提交）。Tuck/Cellrix/FlowModus/helix-tentacle 未改。
- **证据与记录**：R4-B 报告与验收记录已归档至 `helix-mind/docs/reviews/assets/r4b-full-gates-and-legacy-archive-2027-01-02/` 与 `helix-mind/docs/reviews/r4b-full-gates-and-legacy-archive-acceptance-2027-01-02.md`；敏感扫描 0 hits。
- **未做/未签**：旧内核物理删除、DEATH-CERT、R5、默认切换（R4-A 已签）；push 于 2027-01-02 获 Accountable 明确授权（“同意push!”）。
