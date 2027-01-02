# R4-A 验收记录：默认切换与部署收口（2027-01-02）

- **状态**：**技术验收通过；Accountable 2027-01-02 已追认目标卡并授权 push**。签收范围仅 **R4-A**：默认 runtime/up 切换、显式 deployment binding、Tuck 非密钥 preflight、Cellrix PTY 稳定化、R3 卫生与文档/ADR-0062。**不签** R4-B（全量门、旧内核/phyt-DNA 归档、最终 R4 验收）。
- **执行**：Accountable 委派的执行者交付；**独立验收、文档小修、分仓本地提交、验收记录与归档**：lead。
- **目标卡**：[db-agent-handoff-r4a-default-switch-and-deployment-2027-01-02.md](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-r4a-default-switch-and-deployment-2027-01-02.md)。Accountable 于 2027-01-02 确认“我审查完直接交给它人落地了”，追认 R4-A 目标卡并确认全部治理项；交付时卡面原写 **Draft** 的历史与执行报告中的授权说明一并保留。
- **基线（交付时）**：`Tuck e0ee673`、`anaphase-helix aba390d`、`Cellrix c970462`、`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`helix-mind bfd1476`；`helix-mind` 之后另有 lead 的生态入口提交 `1332154`（已 push，与本 R4-A 验收无关）。
- **提交（均分仓；Accountable 2027-01-02 已授权本轮 push）**：
  - `Tuck`：`e0ee673..150005b`（5 files，+120/−4）。
  - `anaphase-helix`：`aba390d..2528404`（25 files，+2470/−221；包含 lead 的 ADR-0062 Active 化与文档口径修正）。
  - `Cellrix`：`c970462..9c1e004`（3 files，+118/−13）。
  - `helix-mind`：本验收记录 + [R4-A 归档](assets/r4a-default-switch-and-deployment-2027-01-02/)（本地验收提交；随本轮授权 push）。
- **ADR**：[anaphase-helix ADR-0062](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0062-default-runtime-and-deployment-binding.md) 交付 Draft；lead 独立复跑通过后转 **Active**。[Tuck ADR-0010](/Users/jason/Developer/Jasonmilk/Tuck/docs/decisions/ADR-0010-strict-route-tier-upstream-binding.md) 保持 Active，只追加文档补记。
- **归档**：[REPORT](assets/r4a-default-switch-and-deployment-2027-01-02/REPORT-r4a-default-switch-and-deployment-2027-01-02.md) · [PLAN](assets/r4a-default-switch-and-deployment-2027-01-02/PLAN-r4a-default-switch-and-deployment-2027-01-02.md) · [db-evidence](assets/r4a-default-switch-and-deployment-2027-01-02/db-evidence/) · [lead 独立复跑](assets/r4a-default-switch-and-deployment-2027-01-02/lead-independent-rerun/) · [证据总览](/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/r4a-default-switch-and-deployment-2027-01-02/db-evidence/summary.json)。

## 1. 验收结论

**技术验收通过（GREEN）。** 实现符合 Q1–Q6 与 R4-A 范围：

- **默认 runtime/up**：省略/空值/`foundation`/`kernel` → Foundation；`legacy`/`old` 显式进入 Legacy 并打印弃用；未知值 exit 2；`up` 默认 Foundation WebUI/live-agent，仅在显式 legacy 下走 stdio；旧 `run_cycle`/`pipeline` 保留，未归档。
- **显式 binding 与 preflight**：代码层 `binding_plan` 默认 direct 不变；Foundation 启动/`up` 部署要求显式 `reasoning_route_binding`，缺/空为 `reasoning_route_binding_required`；显式 direct 告警后放行；显式 tuck 共享本地非密钥 preflight，覆盖 strict/upstream/access/gate-auth 与 FlowModus contract 对账；缺项均在绑 HTTP/写 state/启动栈前 exit 2、上游 0。
- **Tuck 边界**：仅 `StrictRoute` Debug 脱敏、测试断言、README/zh-CN 文档与 ADR-0010 补记；无行为/API/安全 gate 改动。
- **Cellrix 边界**：仅 PTY transport 根因（清继承 signal mask）与相关测试（READY 同步、内容等待/稳定帧/stop_and_reap）；无其他 Cellrix 变更。
- **R3 卫生**：主要临时目录清理与夹具 RAII 完成，历史 257 个 `anaphase-up-fail-*` 未越权删除；R3 E2E 的运行顺序已写入部署文档。

## 2. lead 独立复跑

完整命令/原始日志：`lead-independent-rerun/`（[README](assets/r4a-default-switch-and-deployment-2027-01-02/lead-independent-rerun/README.md)）。所有复跑均为本机 loopback/合成凭据，无真实外部模型/API/key。

| 范围 | lead 独立结果 |
|---|---|
| Anaphase `cargo test --lib` | **401 passed** |
| `cap_http_auth` / `foundation_main_path` | **9 passed** / **17 passed, 3 ignored** |
| `r3_route_binding` / `r3_flowmodus_tuck_e2e` | **23 passed** / **3 passed**（重试；见下） |
| `up_fail_closed` / `up_tool_catalog_e2e` 非 ignored | **12 passed** / **2 passed, 15 ignored** |
| `r4a_preflight_real_process` | **3 passed**；13 个 red case 全部 exit 2、无 HTTP 监听/state、FlowModus route/contract 0、上游 0、无秘密泄漏；explicit direct 告警后到 HTTP bind；`up` strict=false 在 state/子进程前 exit 2 |
| Tuck `strict_route_tier` / `tuck-core config::` | **8 passed** / **26 passed**（两个集成二进制 0 tests） |
| Cellrix PTY（3 条相关测试各 5 次） | `p3_pty_contracts` 5×5 + `pty_child_resets_ignored_signals` 1×5 = **30 passed**；`cfg_marker_reaches_the_real_screen` 2×5 = **10 passed** |
| ignored 真实栈（default success / default tuck strict / default Chrome / explicit legacy / 3c SIGTERM） | 各 **1 passed** |
| 静态 | line budget exit 0（有既有 8 个过期 waiver 警告）；ADR refs 537 处全部解析；新测试 rustfmt exit 0；三仓 `git diff --check` exit 0 |
| 敏感扫描 | lead 对改动、未跟踪文件与原始证据扫描 155 文件：**0 hits**；归档后对 254 个归档文件补扫：**0 hits** |

**复跑插曲（如实）**：一次 `r3_flowmodus_tuck_e2e` 进程在进入 `main` 前卡在 dyld（`sample` 只见 `_dyld_start`、无子进程、非代码路径），lead 终止它后重试同一二进制为 **3 passed**。原始诊断/重试日志均保留，不作为实现失败。其余测试无未解释失败。

## 3. lead 验收中修正的文档/状态（不改实现行为）

1. [ADR-0062](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0062-default-runtime-and-deployment-binding.md) 两处状态由 **Draft → Active**；`docs/decisions/README.md`、README、design、deploy 文档的 Draft 指针同步。
2. ADR D3 的缺省/空白 binding 错误名修正为实际实现 `reasoning_route_binding_required`（此前误写为 `route_binding_config_invalid: reasoning_route_binding_required`；未知值仍为 `route_binding_config_invalid`）。
3. [FOUNDATION 部署说明](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/deploy/FOUNDATION-deployment.md) 将“不读取 `key_sha256` 原文”改为实际口径：`key_sha256` 读入后立即转内部指纹做重复检测，不保存/不打印原文；并注明 `allowed_scopes` 需单行数组（受限 secretless TOML 读取器会 fail-closed）。
4. 未改任何产品代码/测试断言；文档小修合入 anaphase-helix 的本地验收提交 `2528404`。

## 4. 已核对偏差与残余

- **`up_tool_catalog_e2e` 本地 safety audit 断言**：改为断言不调用，依据已验收的 ADR-0060（Foundation 唯一 Tuck gate）；接受。
- **额外清理**：卡面只点名授权 `tuck-d1-*`、`anaphase-mainpath-*` 两类历史目录；执行另清理 R3/R4 合成测试产物 `anaphase-r3-*` 195、`/tmp/au-*` 64、`anaphase-test-tentacle-keys-*` 32。lead 核对均为测试夹具工件且有前后计数，属无害卫生；**超出卡面枚举，Accountable 2027-01-02 已以“全部同意”追认**。257 个既有 `anaphase-up-fail-*` 未删。
- **未覆盖/未运行**：`foundation_real_flowmodus_tuck_e2e` 2 条 ignored（需 REAL_* 外部环境）；`up_tool_catalog_e2e` 其余 ignored 未跑（共 15 ignored，R4-A 仅跑目标 5 条）；完整 R4-B 全量门未跑。
- **测试覆盖观察（不阻塞 R4-A 签收，R4-B 应补）**：`up` 在 tuck preflight 中“FlowModus 尚未运行时按 `chain.json` 自动起本地读面”的分支（`start_flowmodus_for_preflight`）未被本次任一测试直接触发；默认 strict E2E 使用已可达的 FlowModus mock。代码复用既有 FlowModus 启动路径并带失败清理，但缺专用测试。
- **读取器边界**：secretless Tuck 配置读取器是受限 TOML 子集；gate-auth 的 `allowed_scopes` 需单行数组，其余形态按具名 `tuck_config_malformed` fail-closed；部署文档已注明。Tuck 真实行为/access 语义未改。
- **本机 live 配置未改**：`Tuck/config.toml`、`anaphase-helix/config.toml`、`~/.helix/*` 未修改；当前本机 `config.toml` 尚无显式 binding，默认启动会按设计具名失败，操作者需按部署文档配置。

## 5. Accountable 确认与下一步

1. Accountable 2027-01-02 审查并确认 R4-A 目标卡，明确授权将本次三仓提交 + 本记录/归档 push（“全部同意”）。
2. Accountable 已追认上式额外清理偏差；如日后不接受，可单独 revert/保留，不影响技术实现。
3. 之后 R4-B 按 R4-A 验收后的新基线复核并执行：最终全量门、Cellrix 全 workspace、旧内核 phyt-DNA 暂留指针/归档；不在本次记录内。
