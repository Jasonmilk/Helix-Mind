# 证据说明 · Anaphase 只读基线（2026-12-29）

母报告：[Anaphase 只读基线 · cargo test 与变化共现](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/anaphase-baseline-readonly-2026-12-29.md)。
最终结果：[Anaphase 最终 0-failure 基线](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/anaphase-final-0failure-baseline-2026-12-29.md)。
修复前基线 HEAD `d25f713`，最终全量 HEAD `a0a8953`；`anaphase-helix/rust-toolchain.toml` 固定 `channel = "1.98.1"`。
测试诊断阶段没有改 Anaphase 源码/测试/配置；后续 D1/D2 与 9 个失败的修复均见各自独立提交。

## 文件

| 文件 | 内容 | 状态/用途 |
|---|---|---|
| `cochange.json` | 90 天变化共现（含全部 `co >= 4` 的生产源码对）与 30/180/365 天提交量；sha256 `a679e9a7d2b6810cce81d0302314909a8549e0b50d6b15cf500fe8bb49fadb97` | 最终证据；方法见母报告 §2 |
| `cargo-test-default-stalled.txt` | 第 1 次：默认 `cargo test --all-targets`，start 2026-12-29 18:41:34，约 18:49:45 终止；日志只到编译 lib 后 | **未得到测试结果**；无 `EXIT_CODE`；不得当作通过/失败 |
| `cargo-test-noincr-stalled.txt` | 第 2 次：`CARGO_INCREMENTAL=0 cargo test --all-targets -j 4`，start 18:49:59，约 18:52:50 终止 | **未得到测试结果**；无 `EXIT_CODE` |
| `cargo-test-serial-partial.txt` | 第 3 次：`CARGO_INCREMENTAL=0 cargo test --all-targets -j 1`，start 18:52:53；`Finished test profile [...] in 14m 58s` 后测试开始；约 19:18 为改用 `-j4` 而终止 | **仅部分**（12 个 `test result:` 行、0 failed，不是最终结论）；用于证明构建已完成 |
| `cargo-test-final-failed.txt` | 第一段（45 个目标）：`CARGO_INCREMENTAL=0 cargo test --all-targets -j 4`，19:18:36–19:44:52；复用第 3 次产物（`Finished ... 0.43s`）；**`EXIT_CODE=101`** | 45 个测试目标，550 passed / 5 failed / 6 ignored；停在 `tests/run_cycle_pipeline.rs`；当时还有 11 个集成测试目标未跑 |
| `cargo-test-remaining11-nofailfast.txt` | 补跑剩余 11 个集成目标：`CARGO_INCREMENTAL=0 cargo test --no-fail-fast -j 4 --test ...`，22:12:46–22:21:37；复用产物（`Finished ... 0.51s`）；**`EXIT_CODE=101`** | 11 个目标，41 passed / 4 failed / 5 ignored；新增失败在 `run_cycle_snapshot`、`security_gate`、`stage_events` |
| `cargo-test-all-targets-final-0failure.txt` | **最终全量**（含 D1/D2 与 9 个修复）：`CARGO_INCREMENTAL=0 cargo test --all-targets --no-fail-fast -j 4`，22:53:48–23:44:24；构建 `Finished ... in 4m 24s`；**`EXIT_CODE=0`** | **56 个测试目标（4 unittests + 52 集成），599 passed / 0 failed / 11 ignored，0 FAILED**；最终 0-failure 基线 |

说明：两次停滞的日志在进程终止前没有写出 `EXIT_CODE`，所以没有写；不要把缺失的退出码补成 0。
19:18 那次运行是在已构建产物上执行的（没有再编译）；当时的构建成功由第 3 次日志的
`Finished test profile [...] in 14m 58s` 证明。
两段 + 补跑合计覆盖全部 56 个测试目标：**591 passed / 9 failed / 11 ignored**；不是一个单次运行，
完整失败清单与诊断见 [只读诊断](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/anaphase-run-cycle-pipeline-failures-diagnosis-2026-12-29.md)。
修复后最终全量（单次运行）为 **599 passed / 0 failed / 11 ignored，exit 0**，见上表最后一行。
第一段日志已扫描 `api_key/secret/bearer/password/authorization/sk-...`，唯一命中是测试名
`route_error_is_named_without_response_secrets`；补跑日志扫描命中 0；最终全量日志同样只命中该测试名，
均未见凭据值。
