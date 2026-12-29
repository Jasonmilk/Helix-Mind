# Foundation 2 返修计划：续聊 parent `job_id` 不可静默降级（2026-12-30）

依据：`/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-rework-foundation-2-continuation-2026-12-30.md`
对象：`db-agent/foundation-main-path` @ `27361fab42afbb0b2bb686f6707dd7fa364db19c`（worktree `/Users/jason/Developer/Jasonmilk/.foundation-main-path/anaphase-helix`）

## 1. 目标与边界

- **目标**：Foundation 模式下 `/v1/chat` 的非空 `job_id` 必须被唯一解析；解析不到、歧义、读取/检查失败时，在任何模型调用、Tuck 检查、Tentacle 行动、adapter 构造、新 period 创建之前显式拒绝，返回具名 409（`done:false`、`success:false`），不再落成新会话。
- **保留**：可唯一解析的旧 period → `409 legacy_read_only`（`MissingKernelPayload`、文件不改）；可唯一解析的 kernel period → `409 resume_not_supported`；空白 `job_id` 仍按未提供处理。
- **不做**：不实现 kernel period 续聊/跨进程续跑；不切默认、不删旧 `run_cycle`/`pipeline`、不改旧 period、不改其他仓、不碰 SD-03/SD-05、不 push、不合并。
- **仓库内说明**：新增 `docs/design/FOUNDATION-main-path-2026-12-30.md`，写明开关、foundation 配置与部署层 env、父引用边界、旧 period 只读、`resume_not_supported` 已知限制、显式 opt-in/legacy 默认/未归档现状与安全边界。

## 2. 实施项与优先级

### P0：统一父引用解析结果并显式拒绝

1. 在 `src/foundation_entry.rs` 抽出 `resolve_parent_period`（或同等单点 helper），直接消费 `session_events::resolve_period(PeriodRef::parse(key))` 的三态与 I/O 错误：
   - `Resolved::One(id)` → 原有 `inspect_period` 逻辑（legacy → `legacy_read_only`；kernel → `resume_not_supported`）；`inspect_period` 失败映射为具名 409 `parent_unreadable`（不落新会话）；
   - `Resolved::Ambiguous(candidates)` → 409 `parent_ambiguous`，detail 复用 `session_events::ambiguous_error`（含候选 period id）；
   - `Resolved::None` → 409 `parent_not_found`，detail 复用 `session_events::not_found_error`；
   - `Err(io)` → 409 `parent_resolution_failed`，detail 含原始读取/解析错误。
2. 将父引用解析移到 `health::gate_ok` 与 adapter 构造之前（配置必填项检查之后），保证拒绝发生在任何门探测、模型调用、账本/Tentacle 行动、新 period 创建之前。
3. 保持空白 `job_id` 视为未提供；不把 `parent_not_found` / `parent_ambiguous` 伪装成 `legacy_read_only` 或 `resume_not_supported`。

### P1：真实二进制集成回归测试

在 `tests/foundation_main_path.rs` 新增一个实时二进制测试函数（复用现有本地契约兼容服务与配置 helper）：
1. 两个 legacy period 共用同一 `job_id`（`run-1e6a0c`）→ POST `/v1/chat` 带该 `job_id`：HTTP 409、`runtime:"foundation"`、`done:false`、`success:false`、`error:"parent_ambiguous"`、detail 含候选；LLM/Tuck/Tentacle/audit 计数均不增；events 目录 `.events.jsonl` 数量不增。
2. 不存在的 `job_id`（如 `run-deadbeef`）→ 409 `parent_not_found`，同样无新 period / 无外部调用。
3. 读取失败路径：在 events 目录放入一个 `broken.events.jsonl` 目录使 Job 解析读文件失败 → 409 `parent_resolution_failed`，无新 period / 无外部调用。
4. 先成功跑一次真实 `/v1/chat` 产生 kernel period，再用其 `period_id` 请求续聊 → 409 `resume_not_supported`，计数与文件数不增（若原测试未覆盖则补上）。
5. 原有单个 legacy period → `legacy_read_only` + 文件字节不变的测试保留不动；空白 `job_id` 仍按新会话处理（成功链测试中无 `job_id` 已覆盖）。

### P2：仓库文档、预算与交付

1. 新增 `docs/design/FOUNDATION-main-path-2026-12-30.md`（简短、可运维）。
2. 实测后更新 `ci/baseline.toml` 中 `src/foundation_entry.rs` seed 与 `src/` split_window allowance（同一 pit `FOUNDATION-MAINPATH-02`，写明实测 delta）；不手改 `ci/ratchet.gen.toml`。
3. 原始日志写入项目目录 `evidence/`：全量 `cargo test --all-targets`、主入口专项 `cargo test --test foundation_main_path -- --nocapture`、`python3 ci/check_line_budget.py --root .`、最终 `git status --short`（均带 exit code）。
4. 项目目录写返修证明报告（含新回归测试读数、626/630 基线与新全量计数对比、行预算调整、范围/风险/未验证项），在 worktree 提交（不 push、不合并），停下等 lead 复核。

## 3. 判据 / 命令 / 阈值 / 处置

| 项 | 命令 | 阈值 | 不满足处置 |
|---|---|---|---|
| 全量测试 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH CARGO_NET_OFFLINE=true cargo test --all-targets` | exit 0，0 failed；passed 数 ≥ 630 + 新回归测试数 | 修复真实原因；禁止删弱断言 |
| 主入口专项 | `cargo test --test foundation_main_path -- --nocapture` | exit 0；新回归测试通过；既有 2 个保持通过 | 修复；不放宽判据 |
| 行预算 | `python3 ci/check_line_budget.py --root .` | exit 0，PASS ratchet held | 仅按实测登记 seed/allowance，不 broad re-base、不手改 ratchet.gen |
| 回归不变量 | 新测试断言 | 歧义/不存在/读取失败均 409 具名；LLM/Tuck/Tentacle/audit 计数不增；events 无新文件；legacy 文件字节不变；kernel 续聊 409 | 修复；不得返回 legacy_read_only/resume_not_supported 冒充不存在/歧义 |
| 停止线 | 任一硬语义无法在真实二进制上证明；需改其他仓或实现续聊 | — | 停下报告缺口，不超范围 |

## 4. 执行顺序

1. 改 `foundation_entry.rs` 父引用解析与错误映射 → 编译检查。
2. 新增真实二进制回归测试 → 跑专项。
3. 新增仓库内设计/运维说明。
4. 跑全量 + 预算，登记实测预算，保存原始日志与 git 状态，提交并写报告；停下等 lead。