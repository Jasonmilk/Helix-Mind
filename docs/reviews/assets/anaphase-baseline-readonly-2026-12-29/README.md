# 证据说明 · Anaphase 只读基线（2026-12-29）

母报告：[Anaphase 只读基线 · cargo test 与变化共现](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/anaphase-baseline-readonly-2026-12-29.md)。
Anaphase-Helix `rs` HEAD `d25f713`；`anaphase-helix/rust-toolchain.toml` 固定 `channel = "1.98.1"`。
本轮没有改 Anaphase 源码/测试/配置。

## 文件

| 文件 | 内容 | 状态/用途 |
|---|---|---|
| `cochange.json` | 90 天变化共现（含全部 `co >= 4` 的生产源码对）与 30/180/365 天提交量；sha256 `a679e9a7d2b6810cce81d0302314909a8549e0b50d6b15cf500fe8bb49fadb97` | 最终证据；方法见母报告 §2 |
| `cargo-test-default-stalled.txt` | 第 1 次：默认 `cargo test --all-targets`，start 2026-12-29 18:41:34，约 18:49:45 终止；日志只到编译 lib 后 | **未得到测试结果**；无 `EXIT_CODE`；不得当作通过/失败 |
| `cargo-test-noincr-stalled.txt` | 第 2 次：`CARGO_INCREMENTAL=0 cargo test --all-targets -j 4`，start 18:49:59，约 18:52:50 终止 | **未得到测试结果**；无 `EXIT_CODE` |
| `cargo-test-serial-partial.txt` | 第 3 次：`CARGO_INCREMENTAL=0 cargo test --all-targets -j 1`，start 18:52:53；`Finished test profile [...] in 14m 58s` 后测试开始；约 19:18 为改用 `-j4` 而终止 | **仅部分**（12 个 `test result:` 行、0 failed，不是最终结论）；用于证明构建已完成 |
| `cargo-test-final-failed.txt` | 最终：`CARGO_INCREMENTAL=0 cargo test --all-targets -j 4`，19:18:36–19:44:52；复用第 3 次产物（`Finished ... 0.43s`）；**`EXIT_CODE=101`** | **最终读数**：45 个测试二进制，550 passed / 5 failed / 6 ignored；停在 `tests/run_cycle_pipeline.rs`；11 个集成测试文件未运行 |

说明：两次停滞的日志在进程终止前没有写出 `EXIT_CODE`，所以没有写；不要把缺失的退出码补成 0。
最终一次运行是在已构建产物上执行的（没有再编译）；构建成功本身由第 3 次日志的 `Finished test profile [...] in 14m 58s` 证明。
最终日志已扫描 `api_key/secret/bearer/password/authorization/sk-...`，唯一命中是测试名
`route_error_is_named_without_response_secrets`；未见凭据值。
