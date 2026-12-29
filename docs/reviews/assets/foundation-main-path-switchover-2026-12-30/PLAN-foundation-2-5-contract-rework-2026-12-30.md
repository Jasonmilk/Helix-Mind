# Foundation 2.5 返修（接口契约 ADR + 恢复口径 + 测试断言）— 实施计划（2026-12-30）

- **执行 owner**：db-agent；**验收 / 合并**：lead
- **对象**：`/Users/jason/Developer/Jasonmilk/.foundation-main-path/anaphase-helix` 分支 `db-agent/foundation-switchover` @ `fe9e636560d951c6ff47561b8ef3ce19e414203d`（基线 `anaphase-helix rs@7647767`）
- **依据**：`/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-rework-foundation-2-5-contract-2026-12-30.md`、`/Users/jason/Developer/Jasonmilk/临时资料存放/JW-Zen 工程哲学-v4.md`
- **不做**：不重写续聊/历史/identity 实现；不切默认、不删/归档旧 `run_cycle`/`pipeline`；不改 Cellrix 或其他仓；不 push/合并；无 live/真实凭据/付费外网。

## 结论先行

沿用 lead 已定方向：**保留 Foundation 显式 opt-in 的新 `/v1/chat` 契约**（`job_id` = 唯一 period 锚点，`replay_job_id` = 派生摘要，legacy 原样不变），新增 **ADR-0057（Proposed）** 正式记录模式差异、与 ADR-0026 / ADR-0041 双身份的关系、直接 chat 与 `/v1/sessions` 两条消费路径及 `/v1/runtime/period` 只读响应契约；同步把真实消费端恢复路径的边界写进仓库设计说明与返修报告（明确未改 `Cellrix`、`/v1/sessions.job_id` 仍为摘要、重复输入可能 `parent_ambiguous`，建议恢复锚点用 `period_id`）；补测试断言与重复输入回归，并把旧测试名/注释改准确。

## 优先级、判据、测量与停止线

| 优先级 | 工作项 | 判据 / 阈值 | 测量命令 | 处置 |
|---|---|---|---|---|
| P0 | ADR-0057 落盘并登记索引 | 下一个可用号 0057；不修改 ADR-0026/0041 原文；文件含：Foundation `/v1/chat` 字段契约（`job_id`/`replay_job_id`/`period_id`/`parent_period_id`/`memory` JSON 字符串/`identity_degraded`/SSE 单帧与 JSON 同构）、legacy 差异、与 ADR-0041 §7.2/§7.6 双身份关系、选择理由、直接 chat 与 `/v1/sessions` 恢复两条路径、`/v1/runtime/period` 响应字段（含 `input`、`parent_period_id`）；README 决策索引新增 0057 行且状态一致；`python3 ci/check_adr_refs.py` 无新增违规（exit 0） | `python3 ci/check_adr_refs.py`；人工核对 ADR 与索引 | 缺项/无索引/旧 ADR 被改写 → 停下修复；仅返修范围内修改 |
| P0 | 恢复口径与设计说明对齐 | `docs/design/FOUNDATION-main-path-2026-12-30.md` 明确：直接 chat 路径已验证；`GET /v1/sessions` 的 `job_id` 仍为派生摘要、`period_id` 为身份；`Cellrix/live-agent` `fetch_session_jobs`+`resume_session` 当前用 `/v1/sessions.job_id`，Foundation 重复输入下会 `parent_ambiguous`；建议消费者优先用 `period_id` 作为恢复锚点；不宣称完整 live-agent 兼容；`/v1/runtime/period` 响应字段表完整；旧报告/新报告口径一致 | 阅读核对 + `git diff` | 口径仍过宽 → 修正后复跑测试 |
| P0 | 测试断言补齐 | 三轮真实二进制续聊测试每轮断言 `replay_job_id == derive_job_id(message)`；同测试内补重复相同 message 场景：两次相同输入得到不同 `period_id` 与不同响应 `job_id`，各自 `replay_job_id` 等于同一派生摘要，且能用返回的 `job_id` 继续下一轮 200 成功并带正确 `parent_period_id`；旧测试名/说明不再带误导性 `kernel_resume`；新增 `/v1/runtime/period` 字段（`input`/`parent_period_id`）断言 | `cargo test --test foundation_main_path -- --nocapture` | 任一断言失败 → 停下，不弱化断言 |
| P1 | 全量回归与行预算 | `cargo test --all-targets` exit 0（基线 634 passed / 0 failed / 11 ignored）；`python3 ci/check_line_budget.py --root .` exit 0 / PASS；如测试/ADR 引起需登记的预算，按实测更新 `ci/baseline.toml` 且不手改 `ratchet.gen.toml` | 两条命令 + 原始日志 | fail → 按规则登记后复跑，仍 fail 则停 |
| P1 | 交付证据与提交 | 更新/新增返修计划、返修报告、仓库设计说明与 ADR；原始日志入 `evidence/rework_foundation25_*.txt`；本地 worktree 提交到同一分支；`git status --short` 干净；四仓/只读参考未改 | `git status --short`、`git rev-parse HEAD`、各仓状态 | 交付后停下等 lead 复核，不 push/不合并 |

## 设计要点

1. **ADR 形态**：新增 `docs/decisions/ADR-0057-foundation-chat-contract.md`，状态 `Proposed`（按本仓流程由 lead 验收时决定是否转 `Active`；不自批），并新增 README 决策索引行（`0057`、标题、`Proposed`、`2026-12-30`）。不修改 ADR-0026/0041 原文；在 ADR-0057 中具名说明它如何在显式 foundation 模式限定 `/v1/chat` 的 `job_id` 字段命名，legacy 与旧 ADR 继续有效。
2. **契约内容**：
   - 直接 chat：`POST /v1/chat` 响应/SSE 单帧字段表；Foundation 返回 `job_id` = 唯一 `period_id`、`replay_job_id` = `derive_job_id(input)`、`period_id`、`parent_period_id`、`memory` JSON 字符串（`run_cycle::memory_summary`: `{nodes,newest,colloid,tools}`）、`identity_degraded`、`reply`/`model`/`route` 等；legacy 仍 `job_id` = 派生摘要、`period_id` = 唯一 period id。
   - 会话恢复：`GET /v1/sessions` 行的 `job_id` 仍为派生摘要、`period_id` 为身份；两条路径分开写，明确 Foundation 下用 `/v1/chat` 返回 `job_id`（即 `period_id`）续聊；从会话列表恢复应优先用 `period_id` 作为锚点；当前 `Cellrix/live-agent` `resume_session` 用 `/v1/sessions.job_id`，重复输入产生相同摘要的多个 period 时 `/v1/chat` 返回 `parent_ambiguous`，本返修不改 Cellrix（缺口登记、消费者侧建议）。
   - `/v1/runtime/period` 只读响应：记录新增字段 `input`（kernel 已落盘/已脱敏输入，只读回显）与 `parent_period_id`（直接续聊父 period），连同既有 `period_id`/`status`/`job_status`/`reply`/`failure_reason`/`reason`/`rows`/`journal_path`/`ok`/`legacy_read_only`/`missing_kernel_payload`；不静默改变含义。
3. **文档/报告口径**：仓库 `docs/design/FOUNDATION-main-path-2026-12-30.md` 新增“真实消费端两条路径与已知缺口”段和 `/v1/runtime/period` 字段表；返修报告明确区分已验证的直接 chat 路径与未验证的 `/v1/sessions` 恢复路径；对上一轮报告/方案中可能被读成完整 live-agent 兼容的措辞作限定（不夸大）。
4. **测试**：在 `tests/foundation_main_path.rs` 的三轮测试中加每轮 `replay_job_id == derive_job_id(message)`；同测试追加重复相同 message（两次无 `job_id` 请求）场景 + 用第二个响应的 `job_id` 继续下一轮，并断言两个 `period_id`/`job_id` 不同而 `replay_job_id` 相同；断言 `/v1/runtime/period` 返回 `ok/status/input/parent_period_id`；重命名旧 `http_chat_rejects_unresolvable_parent_job_ids_and_kernel_resume` 为准确名称并修正注释。
5. **预算**：预计只改 docs/README 与 tests，不改 `src/` 生产代码，行预算可能零变化；仍须实跑并按实测登记（若需变更）。

## 停止线

- 任何 P0 判据不达标、`check_adr_refs.py` 新增违规、或需要改 `Cellrix`/其他仓 → 停下报告，不跨仓。
- 完成后只提交到本地分支 `db-agent/foundation-switchover`，不 push、不合并、不切默认、不删旧路径；交付后停下等 lead 复核。