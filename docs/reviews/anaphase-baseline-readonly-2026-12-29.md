# Anaphase 只读基线 · cargo test 与变化共现（2026-12-29）

- **状态**：`READ_ONLY_BASELINE`；不是施工令、不是重构方案、不是测试验收签字。
- **授权**：Accountable 2026-12-29「同意! 执行!」——三块只读拼图之二（另两块：跨仓盘点、
  waiver/K-033 选项纸）。
- **事实底座**：`/Users/jason/Developer/Jasonmilk/anaphase-helix`，分支 `rs`，HEAD `d25f713`，
  开工前/后工作区干净；本轮**只读、未改任何 Anaphase 源文件、未修测试、未拆 main、未解环、未进 P3**。
- **结论摘要**：
  - `cargo test --all-targets` **未通过**：最终运行退出码 **101**；已运行的 45 个测试二进制共
    **550 passed / 5 failed / 6 ignored**。5 个失败都在 `tests/run_cycle_pipeline.rs`。
  - cargo 在首个失败目标处停止，`tests/` 下另有 **11 个集成测试文件未运行**（见 §1.2）。
  - 默认调用与 `-j4` 首次尝试在本机编译阶段停滞（环境现象，因果未证）；最终先由串行非增量构建完成，
    再用 `-j4` 复用产物运行测试（见 §1）。
  - **这不是绿色基线**；后续不得以“测试全绿”为由开始重构。
- **变化共现**：90 天生产源码最强共变对为 `run_cycle/mod.rs ↔ run_cycle/reasoning.rs`（17 次，ratio 0.65）
  与 `adapters/mind.rs ↔ adapters/mod.rs`（16 次，ratio 0.73）；`ci144 ↔ run_cycle` 这个静态环在生产共变中
  只有 6 次（ratio 0.22）。详见 §2。

## 1. `cargo test --all-targets` 真基线

### 1.1 首次调用（默认参数）——编译停滞，未得到测试结果

- 命令：在 `anaphase-helix` 执行 `cargo test --all-targets`（默认增量、默认并行），
  stdout+stderr 重定向到 `/tmp/anaphase-cargo-test-2026-12-29.log`。
- 开始时间：**2026-12-29 18:41:34**。日志副本：
  [cargo-test-default-stalled.txt](assets/anaphase-baseline-readonly-2026-12-29/cargo-test-default-stalled.txt)。
- 日志只到：`warning: anaphase (lib) generated 21 warnings` → `Compiling anaphase v0.1.0 (...)`；
  **没有测试运行、没有 `test result:`、没有 `EXIT_CODE=`**。约 8 分钟无有效进展（10 个 rustc 处于睡眠，
  累计 CPU 各约 3.6s 后不再增长；增量 `dep-graph.part.bin` 停在 0 字节）。
- 诊断：对 `target` 与 `target/debug/deps` 的最小写入探针都成功；`ps` 显示 rustc 睡眠；
  系统 `syspolicyd` 观察到约 90% CPU 且 `stuck`（与本构建的因果关系**未证**，只记现象）。
- 处置：于约 18:49:45 终止这次无进展的构建（没有改代码/配置）。**这是一次“没有拿到结果”的运行，
  不是测试失败，也不是通过。**
- 证据：上述日志文件、时间与进程状态为本轮实测；未保留 rustc 栈（`sample` 也在 I/O 上超时/被终止）。

### 1.2 重试、串行构建与最终失败结果

1. **第二次尝试（关闭增量、`-j4`）**：`CARGO_INCREMENTAL=0 cargo test --all-targets -j 4`，
   18:49:59 开始；两个编译 `src/lib.rs`（lib 与 test lib）的 rustc 在约 2.5–2.7s CPU 后再次停滞，
   于约 18:52:50 终止。日志：[cargo-test-noincr-stalled.txt](assets/anaphase-baseline-readonly-2026-12-29/cargo-test-noincr-stalled.txt)
   （仅 2 行，无 `EXIT_CODE`）。**未得到测试结果。**
2. **第三次尝试（关闭增量、`-j1` 串行构建）**：`CARGO_INCREMENTAL=0 cargo test --all-targets -j 1`，
   18:52:53 开始。rustc 逐步推进，日志出现
   `Finished \`test\` profile [unoptimized + debuginfo] target(s) in 14m 58s`（14 分 58 秒），随后测试开始；
   为避免 52 个测试二进制逐个启动的长等待，在约 19:18 终止该次运行。终止时日志已有 12 个 `test result:` 行、
   0 failed（**只是部分读数，不作最终结论**）。日志：
   [cargo-test-serial-partial.txt](assets/anaphase-baseline-readonly-2026-12-29/cargo-test-serial-partial.txt)。
3. **最终运行**：`CARGO_INCREMENTAL=0 cargo test --all-targets -j 4`，**19:18:36 开始，19:44:52 结束**。
   cargo 复用第三次已完成的构建产物（`Finished \`test\` profile ... in 0.43s`），随后运行测试。
   日志：[cargo-test-final-failed.txt](assets/anaphase-baseline-readonly-2026-12-29/cargo-test-final-failed.txt)。
   - **`EXIT_CODE=101`**
   - 已运行的 45 个测试二进制：**550 passed / 5 failed / 6 ignored**
     （4 个 lib/bin 单元测试目标 + 41 个集成测试文件）。
   - 失败目标 `tests/run_cycle_pipeline.rs`：24 tests，**19 passed / 5 failed / 0 ignored**；
     5 个断言失败如下（`left/right` 来自日志原文；本轮**未分析根因、未改测试/代码**）。

| 失败测试 | 失败位置 | 日志断言 |
|---|---|---|
| `finalize_reasks_once_then_accepts_the_answer` | [`tests/run_cycle_pipeline.rs:502`](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/run_cycle_pipeline.rs#L502) | `left: 4`, `right: 3`，message：`plan + finalize + one bounded re-ask` |
| `finalize_never_leaks_a_tool_plan_as_the_reply` | [`tests/run_cycle_pipeline.rs:468`](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/run_cycle_pipeline.rs#L468) | `the last ledger verdict must be Unmet after finalize failure` |
| `run_cycle_full_chain_met` | [`tests/run_cycle_pipeline.rs:128`](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/run_cycle_pipeline.rs#L128) | `left: 0`, `right: 1` |
| `run_cycle_full_chain_unmet` | [`tests/run_cycle_pipeline.rs:148`](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/run_cycle_pipeline.rs#L148) | `left: 0`, `right: 1` |
| `continued_loop_stops_on_a_b_a_cycle_too` | [`tests/run_cycle_pipeline.rs:789`](/Users/jason/Developer/Jasonmilk/anaphase-helix/tests/run_cycle_pipeline.rs#L789) | `left: 27`, `right: 3`，message：`it stopped on the second A, not after a turn cap` |

   - 该二进制在 0.03s 内报出这 5 个断言失败；**不是超时/网络等待**的形态。
   - cargo 默认在首个失败测试目标处停止。**以下 11 个集成测试文件没有运行**（结果未知，不按通过计）：
     `run_cycle_snapshot.rs`、`security_gate.rs`、`session_convergence.rs`、`session_events_snapshot.rs`、
     `sse_frames_have_no_duplicate_keys.rs`、`stage_events.rs`、`tentacle_live.rs`、
     `tentacle_live_web_search_p0g.rs`、`tuck_gate.rs`、`upstream_live.rs`、`wakeup_trigger.rs`。
   - 本轮未隔离环境变量，未分析这 5 个失败是否与环境/并行测试有关；未只重跑失败目标。

### 1.3 其他事实与限制

- 首次调用在 lib 阶段报告 **21 条 lib warnings**（多数为 dead_code / unused；见日志）——warnings 不是失败，
  但也不是“干净”。
- 测试运行日志中另有 14 条 lib test warnings（含重复）及若干集成测试 warnings；不再逐条列。
- `git -C anaphase-helix status --short` 在测试启动前、首次运行终止后、最终运行结束后均为空；`target/` 属于构建产物，
  未被纳入 git。**本轮没有任何 Anaphase 代码/配置改动。**
- 本机此前已有近似卡住记录：2026-12-16 的
  [本地观察页](../helixECO/observations/2026-12-16/convergence-instruments-and-real-cycle.md#L67)
  写到 `cargo test` 编译 `anaphase` lib 时 0% CPU 卡住约 3 分钟、未宣称本地测试通过（不同提交 `b90dda7`）；
  本次的停滞与那次是相似的**环境现象**，不是本次测试红的原因。**5 个断言失败来自实际运行到测试阶段的结果。**
- 结论：**基线未绿**；任何“先确认基线全绿再拆 main / 解环”的计划当前**不满足前提**。

## 2. 变化共现分析（90 天为主）

### 2.1 方法与限定（先把口径写死）

- 窗口：以 HEAD `d25f713`（提交日期 2026-12-22）为终点的最近 **90 天**；
  `git log --no-merges --since='90 days ago' --name-only`。
- **90 天事实**：共 **363** 个非 merge 提交；变更文件数分布：1 个文件 148、2–4 个 166、5–9 个 40、
  10–29 个 5、**30+ 个 2**；共出现 144 个不同文件。
  上下文：30 天 171、180 天 624、365 天 665 个非 merge 提交（**只为量级参照**，不在这里展开 180/365 天细节）。
- 两种口径：
  1. **全部文件**：所有被提交改到的文件（含 tests、proto、ci/*.toml、docs）。
  2. **生产源码**：仅 `src/**/*.rs`，排除路径含 `tests` 的文件、`src/lib.rs`，并剔除 2 个一次改 30+ 文件的
     大提交；剩 **361 个提交进入该统计**（不是 361 个都改了生产源码），出现 **40 个生产源文件**。
- `co` = 同一提交中同时出现两文件的提交数；`ratio = co / min(count_a, count_b)`。
- 完整证据与可复现数据：[cochange.json](assets/anaphase-baseline-readonly-2026-12-29/cochange.json)
  （sha256 `a679e9a7d2b6810cce81d0302314909a8549e0b50d6b15cf500fe8bb49fadb97`）。
- **限定**：共变是**风险线索**，不是因果、不是职责/所有权证明，也不能单独为重构授权；重命名未归一化；
  小分母的 ratio 容易放大；30+ 文件提交的剔除是人为口径；CI/测试文件与生产文件混排时会看到治理耦合。

### 2.2 生产源码：最常变的文件

| 文件 | 90 天提交数 |
|---|---:|
| `src/main.rs` | 69 |
| `src/run_cycle/mod.rs` | 68 |
| `src/ci144/mod.rs` | 27 |
| `src/run_cycle/reasoning.rs` | 26 |
| `src/adapters/mind.rs` | 25 |
| `src/adapters/mod.rs` | 22 |
| `src/session_events/mod.rs` | 18 |
| `src/pipeline/mod.rs` | 16 |
| `src/session_events/types_and_stream.rs` | 16 |
| `src/config.rs` | 15 |
| `src/run_cycle/reflection.rs` | 12 |
| `src/run_cycle/memory_retrieval.rs` | 11 |
| `src/run_cycle/usage.rs` | 11 |
| `src/ci144/server.rs` | 11 |
| `src/session_events/convergence.rs` | 10 |

### 2.3 生产源码：最高共变对（co ≥ 4）

| 文件对 | co | ratio | 各自提交数 |
|---|---:|---:|---:|
| `src/main.rs` ↔ `src/run_cycle/mod.rs` | 22 | 0.32 | 69 / 68 |
| `src/run_cycle/mod.rs` ↔ `src/run_cycle/reasoning.rs` | 17 | 0.65 | 68 / 26 |
| `src/adapters/mind.rs` ↔ `src/adapters/mod.rs` | 16 | 0.73 | 25 / 22 |
| `src/adapters/mod.rs` ↔ `src/run_cycle/mod.rs` | 13 | 0.59 | 22 / 68 |
| `src/adapters/mind.rs` ↔ `src/main.rs` | 12 | 0.48 | 25 / 69 |
| `src/adapters/mind.rs` ↔ `src/run_cycle/mod.rs` | 11 | 0.44 | 25 / 68 |
| `src/main.rs` ↔ `src/session_events/mod.rs` | 10 | 0.56 | 69 / 18 |
| `src/adapters/mod.rs` ↔ `src/main.rs` | 8 | 0.36 | 22 / 69 |
| `src/main.rs` ↔ `src/run_cycle/reasoning.rs` | 8 | 0.31 | 69 / 26 |
| `src/run_cycle/mod.rs` ↔ `src/run_cycle/usage.rs` | 8 | 0.73 | 68 / 11 |
| `src/config.rs` ↔ `src/main.rs` | 7 | 0.47 | 15 / 69 |
| `src/config.rs` ↔ `src/run_cycle/reasoning.rs` | 7 | 0.47 | 15 / 26 |
| `src/adapters/mind.rs` ↔ `src/run_cycle/memory_retrieval.rs` | 7 | 0.64 | 25 / 11 |
| `src/adapters/mod.rs` ↔ `src/run_cycle/memory_retrieval.rs` | 7 | 0.64 | 22 / 11 |
| `src/run_cycle/memory_retrieval.rs` ↔ `src/run_cycle/mod.rs` | 7 | 0.64 | 11 / 68 |
| `src/session_events/gc.rs` ↔ `src/session_events/mod.rs` | 7 | 0.70 | 10 / 18 |
| `src/main.rs` ↔ `src/pipeline/mod.rs` | 6 | 0.38 | 69 / 16 |
| `src/ci144/mod.rs` ↔ `src/main.rs` | 6 | 0.22 | 27 / 69 |
| **`src/ci144/mod.rs` ↔ `src/run_cycle/mod.rs`** | **6** | **0.22** | **27 / 68** |
| `src/run_cycle/mod.rs` ↔ `src/pipeline/mod.rs` | 5 | 0.31 | 68 / 16 |
| `src/ci144/band.rs` ↔ `src/ci144/mod.rs` | 5 | 0.83 | 6 / 27 |
| `src/run_cycle/mod.rs` ↔ `src/run_cycle/plan_extract.rs` | 4 | 0.80 | 68 / 5 |
| `src/run_cycle/mod.rs` ↔ `src/session_events/mod.rs` | 2 | 0.11 | 68 / 18 |

（生产源码 `co ≥ 4` 共 **34** 对，全部见 JSON 的 `pairs_min_co_4_all`；上表列出主要对与
两个高 ratio 的小分母对，避免只看 ratio 误读。）

### 2.4 全部文件：测试、proto、CI 也一起变

| 文件对 | co | ratio | 各自提交数 |
|---|---:|---:|---:|
| `src/main.rs` ↔ `src/run_cycle/mod.rs` | 24 | 0.34 | 71 / 70 |
| `src/run_cycle/mod.rs` ↔ `src/run_cycle/reasoning.rs` | 19 | 0.68 | 70 / 28 |
| `src/adapters/mind.rs` ↔ `src/adapters/mod.rs` | 17 | 0.74 | 26 / 23 |
| `src/run_cycle/mod.rs` ↔ `tests/run_cycle_pipeline.rs` | 16 | 0.62 | 70 / 26 |
| `src/run_cycle/mod.rs` ↔ `src/run_cycle/tests.rs` | 15 | 0.75 | 70 / 20 |
| `src/adapters/mind.rs` ↔ `tests/mind_integration.rs` | 15 | 0.75 | 26 / 20 |
| `ci/baseline.toml` ↔ `src/main.rs` | 14 | 0.30 | 47 / 71 |
| `ci/baseline.toml` ↔ `src/run_cycle/mod.rs` | 14 | 0.30 | 47 / 70 |
| `src/adapters/mod.rs` ↔ `src/run_cycle/mod.rs` | 14 | 0.61 | 23 / 70 |
| `ci/baseline.toml` ↔ `ci/pits.toml` | 14 | 0.44 | 47 / 32 |
| `src/adapters/mind.rs` ↔ `src/main.rs` | 13 | 0.50 | 26 / 71 |
| `proto/helix_mind.proto` ↔ `tests/mind_integration.rs` | 13 | 0.76 | 17 / 20 |
| `proto/helix_mind.proto` ↔ `src/adapters/mind.rs` | 13 | 0.76 | 17 / 26 |
| `src/adapters/mind.rs` ↔ `src/run_cycle/mod.rs` | 12 | 0.46 | 26 / 70 |
| `src/adapters/mind.rs` ↔ `src/run_cycle/tests.rs` | 11 | 0.55 | 26 / 20 |

全部文件视角里 `ci/baseline.toml`（47 次，全部文件第 3）与 `ci/pits.toml`（32 次）、
`ci/ratchet.gen.toml`（25 次）都是高频变化文件，和源码高频同现；它们属于治理/行预算记录，
不是生产代码，但说明**每次功能/修复常伴随门禁账本的改动**。

### 2.5 读数能支持什么、不能支持什么

1. **最强、最稳定的生产共变对**（同时看 co 与 ratio）：
   - `run_cycle/mod.rs ↔ run_cycle/reasoning.rs`：co 17、ratio 0.65（68/26）；
   - `adapters/mind.rs ↔ adapters/mod.rs`：co 16、ratio 0.73（25/22）；
   - 同族的小分母高 ratio：`run_cycle/mod.rs ↔ run_cycle/usage.rs` 8/0.73（68/11）、
     `run_cycle/memory_retrieval.rs ↔ run_cycle/mod.rs` 7/0.64（11/68）。
   这些说明它们**经常被一起修改**；可能指向共享变化轴，但不证明应该合并/拆分，也不等于所有权。
2. **`main.rs ↔ run_cycle/mod.rs`**：co 22 是所有文件/生产对里最高（ratio 0.32，69/68）——
   两个最大文件频繁同改；但这同样可能来自“每个功能都碰装配 + 引擎”的工作方式，不能单独证明二者应拆。
3. **`adapters/mind.rs` 与 proto / main 的同现**：全部文件口径下
   `proto/helix_mind.proto ↔ adapters/mind.rs` 13/0.76、`proto ↔ tests/mind_integration` 13/0.76，
   说明 Mind 适配器变更常跨 proto、主装配与集成测试；是“跨层缝”的候选线索，不是拆多仓的授权。
4. **静态环与共变是两个轴**：全仓静态依赖环是 `ci144 ↔ run_cycle`（另有解剖报告），但生产共变中
   `ci144/mod.rs ↔ run_cycle/mod.rs` 只有 **6 次、ratio 0.22（27/68）**，并不在前列；反过来
   `run_cycle ↔ reasoning` 共变高，却不在静态环上。⇒ **不能只看 import 环，也不能只看共变；两者各自回答不同问题。**
5. **测试/治理文件与代码同变**：`run_cycle/mod.rs ↔ tests/run_cycle_pipeline.rs` 16、`↔ tests.rs` 15；
   `ci/baseline.toml ↔ pits.toml` 14、`baseline ↔ main/run_cycle` 各 14。任何边界手术若只改源码、
   不算测试与账本的同变成本，会低估改动面。
6. **不能从这些数据得出**：共变的原因、谁“应该”拆、拆了会更好、环是否该先解、性能/安全是否改善。
   这些需要 ADR 与行为回归；本报告不授权任何重构。

## 3. 本轮没有做/没有声称

- 没有改 Anaphase 代码/测试/配置；没有拆 `main.rs`、没有解 `ci144 ↔ run_cycle`、没有建新 crate、没有进 P3。
- 没有跑三仓（Tuck/helix-tentacle/FlowModus）测试；跨仓事实见
  [跨仓盘点](anaphase-crossrepo-inventory-2026-12-29.md)。
- 没有把共变当因果；两次停滞的运行与串行部分运行都没有当作最终结果；最终读数来自
  19:18:36–19:44:52 的 `cargo test` 运行（exit 101）；没有用旧测试数代替本轮读数，也没有把失败/未运行写成通过。
- 待 Accountable 的决策（过期 waiver 收口、K-033 两路径）见
  [选项与裁决请求](anaphase-waiver-k033-options-2026-12-29.md)；在签字前不改对应代码。
