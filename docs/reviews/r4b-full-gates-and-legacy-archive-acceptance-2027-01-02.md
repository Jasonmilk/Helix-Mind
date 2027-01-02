# R4-B 验收记录：最终全量门与旧内核暂留（2027-01-02）

- **状态**：**lead 自验通过（卡定门 GREEN）；分仓本地提交，2027-01-02 经 Accountable 明确授权 push（“同意push!”）**。Accountable 2027-01-02 已明确接受卡定门之外的既有旧内核手动集成失败为残余并继续 R4-B，并已复核、授权 push。签收范围仅 **R4-B**：卡定最终全量门、guard 既有锚点获批修复、phyt-DNA 旧内核暂留与指针登记。**不签**旧内核物理删除、R5、默认切换（R4-A 已签）。
- **执行与验收**：lead 按 Accountable 2027-01-02 授权自行执行、留证与自验；Accountable 为最终复核与 push 授权人。
- **目标卡**：[R4-B 执行卡](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-r4b-full-gates-and-legacy-archive-2027-01-02.md)。执行中因 `config-fields-classified` guard 既有锚点失效，Accountable 明确选择“允许仅修该 guard 锚点，继续 R4-B”；范围批准已写入执行卡。
- **基线（开工时）**：`Tuck 150005b`、`anaphase-helix 2528404`、`helix-mind 8d475fa`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix 9c1e004`；六仓 clean、本地=`origin/rs`。
- **提交（分仓本地提交；本轮经 Accountable 明确授权 push）**：
  - `anaphase-helix`：`53e572c`（`ci/guards.toml`，仅获批 guard 锚点，+6/−2）、`b928a80`（`docs/DEPRECATE.md` DEP-004，+9）；HEAD `b928a80`。
  - `helix-mind`：`2e34777`（HANDOFF 一行指针）；本验收记录与 R4-B 归档随后随本地验收提交（不写自指 hash，见 `git log`）。
  - 其它四仓未改：`Tuck 150005b`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix 9c1e004`。
- **归档**：[R4-B 报告](assets/r4b-full-gates-and-legacy-archive-2027-01-02/REPORT-r4b-full-gates-and-legacy-archive-2027-01-02.md) · [执行卡](assets/r4b-full-gates-and-legacy-archive-2027-01-02/CARD-r4b-full-gates-and-legacy-archive-2027-01-02.md) · [db-evidence](assets/r4b-full-gates-and-legacy-archive-2027-01-02/db-evidence/) · [lead 执行脚本](assets/r4b-full-gates-and-legacy-archive-2027-01-02/lead-run/)。

## 1. 结论

**lead 自验通过（卡定门 GREEN）。** 卡定命令均完整运行、exit 0、原始日志与计数已归档：

- Tuck 构建成功；Tuck 全量 **524 passed / 0 failed / 8 ignored**。
- Anaphase all-targets **757 passed / 0 failed / 32 ignored**；完整 guards **13/13 verified，exit 0**；`up_tool_catalog_e2e --ignored` **15 passed**；`foundation_main_path --ignored` **3 passed**；`tentacle_caller_key_e2e --ignored` **1 passed**。
- Cellrix 全 workspace **770 passed / 0 failed / 8 ignored**；PTY 三条（`p3_pty_contracts` 5、`pty_child_resets_ignored_signals` 1、`cfg_marker_reaches_the_real_screen` 2）全过、0 ignored。
- 静态 4 项均 rc=0；卡定门未用 `--skip`、未删除/放宽断言、未把失败重试当通过。

**范围与边界**：未删/移/重构 `src/run_cycle`、`src/pipeline`、legacy HTTP/stdio 或旧测试；未复制旧内核正文到 archive/handoff/DEPRECATE；未改 R4-A 默认/legacy/Tuck 行为；未调用真实外部模型/免费 API/真实 key；未改本机 live 配置/密钥/真实记忆；未做 R5；push 于 2027-01-02 获 Accountable 明确授权（“同意push!”）。DEP-004 与 HANDOFF 一行指针已落盘；复核/可清理提醒约 **2027-03-02**，实际清理需 Accountable 届时另行批准并补 DEATH-CERT/归档指针。

**必须同时知悉的既有残余**：卡定门之外额外运行的旧内核手动集成 `tentacle_live` 为 **2 passed / 1 failed**，`tentacle_live_run_cycle` 断言 ledger 1 条实际 0 条；单测复跑同红（exit 101）。`src/run_cycle`、`src/pipeline`、该测试在 R4-A、R4-B 均未改，至少在本轮基线即存在，非 R4-B 引入；不在卡定门及写范围内。Accountable 2027-01-02 选择“接受为既有残余，继续完成 R4-B（不 push）”；随后同日另行明确授权 push（“同意push!”）；本轮未修复/未改断言/未隐藏。**因此本记录不声明“全部 ignored/全部旧内核手动集成全绿”。**

## 2. 自验读数与重试历史

完整命令、耗时、日志文件名见 [R4-B 报告 §2](assets/r4b-full-gates-and-legacy-archive-2027-01-02/REPORT-r4b-full-gates-and-legacy-archive-2027-01-02.md) 与 `db-evidence/`。

| 范围 | 结果 |
|---|---|
| Tuck 构建 + 全量 | rc=0；**524 passed / 0 failed / 8 ignored**（20 条 test-result；17 二进制 + 3 Doc-tests） |
| Anaphase all-targets | rc=0；**757 passed / 0 failed / 32 ignored**（73 条 test-result / 73 测试二进制；64m49s） |
| Anaphase guards | rc=0；**13/13 verified，0 skipped**；CI-7 956.9s（超 240s 预算 WARN，非失败；墙钟 16m00s） |
| Anaphase ignored 本地默认路径/调用者密钥 | up 15 + foundation 3 + caller-key 1，**19 passed**，各自 exit 0 |
| 额外旧内核手动集成 `tentacle_live` | **2 passed / 1 failed**，exit 101；单测复跑同红；既有残余，不修 |
| Cellrix 全 workspace | rc=0；**770 passed / 0 failed / 8 ignored**（103 条 test-result；99 二进制 + 4 Doc-tests；75m07s） |
| 静态门 | line budget rc=0（8 既有过期 waiver WARN）；ADR refs 537 处全解析；ci144 profile rc=0；工作树 `git diff --check` rc=0。归档原始日志末尾空行使暂存 `git diff --cached --check` 报 6 条 `new blank line at EOF`；未改写日志，非代码/文档空白错误 |
| 敏感扫描 | 归档前 46 个文件 0 hits；归档后对归档 43 文件 + 验收/报告（共 45 文件）补扫 0 hits；详见报告 §6 / `db-evidence/logs/secret_scan_*.txt` |

**重试历史**：guards 首次在预检报 `config-fields-classified` 锚点 0 次（未进入变异），按批准修锚点后完整重跑一次通过；其余卡定门均一次完整运行、无失败重试。额外 `tentacle_live` 首次失败后仅单测复跑一次，同红；未隐藏、未修。`up` 两个 real-mind 场景清理阶段 stderr 有 `kill: <pid>: No such process`，测试结果 15 passed / 0 failed，未重试。

**环境**：macOS 15.8.3 / Darwin 24.6.0 arm64；rustc/cargo 1.98.1；node v22.23.2；短 `TMPDIR`（`/tmp/r4b-lead-*`）；`CARGO_TERM_COLOR=never`；`RUST_TEST_THREADS` 未设置（默认并行）。各全量门按卡串行，无并发测试套件；Cellrix 编译期间短时运行静态检查与文档整理，非并发测试。详见 `environment.txt`。

## 3. 文档与指针核对

- [DEPRECATE.md](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/DEPRECATE.md) 新增 **DEP-004**（legacy runtime；deprecated / temporarily retained；复核/可清理日期约 2027-03-02；替代 Foundation/R3 与 ADR-0062/ADR-0061；指回 HANDOFF）。不复制旧内核正文。
- [HANDOFF.md](/Users/jason/Developer/Jasonmilk/helix-mind/docs/helixECO/handoff/HANDOFF.md) 第 62 行仅追加一行旧内核暂留指针（位于“下一件（2027-01-02）”与“新对话启动”之后、“旧下一件（2026-12-03）”之前）；不覆盖人写“下一件/批次”，不写“已删除/已归档正文”。
- 新增指针目标全部存在。`helix-mind/tools/doc-pointers.py` 对两文档整体仍 rc=1，因为历史内容已有 **16 处缺失**（DEPRECATE 1、HANDOFF 15）；基线副本对照 73 引用/16 缺失，修改后 78 引用/16 缺失，**新增 5 处引用全部解析**，无新增缺失/越界。历史悬空不在写范围，已留证未修。
- 未新增第二事实源或重复清单；未创建旧内核副本到 `archive/`。

## 4. 未删旧代码与边界证明

证据：`legacy-retention-proof.txt`（2027-01-02 18:32:20 +0800；anaphase HEAD `b928a80`）。

- 相对基线 `2528404..HEAD` 的全部改动仅 `M ci/guards.toml`、`M docs/DEPRECATE.md`；`src/`、`tests/` 差异为空；无文件删除；工作树 clean。
- `src/run_cycle` 基线/当前 HEAD tree 均为 `2c6d8a093a457568c2b3ad8ff95273a4e65a3920`（13 个跟踪文件、工作树 13 个）；`src/pipeline` 均为 `3544728b24f1c7b16730e95606e939a61f3f01fe`（1 个跟踪文件、工作树 1 个）。
- `src/run_cycle/mod.rs`、`src/pipeline/mod.rs`、`src/main.rs`、`src/foundation_entry.rs` 均存在。
- 未写 DEATH-CERT；未将暂留写成删除。guard 锚点是唯一获批的测试基础设施改动，未改产品代码/测试语义。

## 5. 未运行项与残余

- **未运行（Anaphase 10 个 ignored）**：真实外部 free-model 2、Bing `web_search` 1、写 live 记忆 1、`plugin_live` 3（缺 learned plugins）、`ci144_live` 1、K15 目标判据 1、`ci_guards` 1（由完整 guards 运行覆盖）；逐条原因见报告 §4。
- **Cellrix 8 个 ignored**：6 个源码 ignored（真实链/模型、真实 Tuck gateway、live-agent 真实传输、真实 PTY chain geometry、真实链 selected row、per-frame cost reading）与 2 个协议 doctest；未改 ignore、未单独补跑。
- **Tuck 8 个 ignored**：均为 `tuck-core` doctest。
- **既有旧内核手动集成红**：`tentacle_live_run_cycle`，已按 Accountable 2027-01-02 决定接受为残余；不修旧内核；是否后续另立项由 Accountable 掌握。
- **R4-A 补测建议未落**：`start_flowmodus_for_preflight` 分支仍无专用直接测试；R4-B 写范围不含新增测试，未观察到既有门因此变红。
- **旧内核提示措辞**：`src/main.rs` 仍保留 R4-A 的 `planned archive in R4-B` 提示语，与现行“暂留 + 2027-03-02 复核”不一致；按不改代码边界未改，留待后续措辞校正。
- **既有未动项**：本机 live 配置/密钥未改（当前配置无显式 `reasoning_route_binding`，默认启动按设计具名失败）；257 个既有 `anaphase-up-fail-*` 目录未清理；既有长驻 Chrome/tentacle/live-agent 未处置；R5 未做。
- **未签**：旧内核实际删除/清理、DEATH-CERT、R5；实际清理约 2027-03-02 之后另议并需 Accountable 另行明确批准。

## 6. Accountable 授权与后续

1. Accountable 2027-01-02 已复核并回复“同意push!”，明确授权本次 `anaphase-helix`（`53e572c`、`b928a80`）与 `helix-mind`（`2e34777` + 本次验收/归档提交）push。
2. 推送按仓库 fast-forward 执行，结果记入路线；本记录随授权提交推送，不在自身内写自指 hash。
3. 旧内核暂留、不删除；约 2027-03-02 复核，届时另行决定是否清理并补 DEATH-CERT/归档指针；R5 继续后置。
