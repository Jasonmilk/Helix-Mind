# SD-01 / Tuck 基线原始证据（2026-12-30）

对应报告：[sd01-tuck-baseline-and-options-2026-12-30.md](../../sd01-tuck-baseline-and-options-2026-12-30.md)

| 文件 | 是什么 |
|---|---|
| `tuck-pre-snapshot.txt` | 运行前快照：Tuck 分支/HEAD/工作树、账本行数与 sha256、工具链与机器 |
| `verify-run.txt` | `bash tools/verify.sh` 的原始 stdout+stderr、开始/结束时间、exit code、耗时、前后 HEAD/status |
| `expected-red-output.txt` | `tools/expected-red.py` 的输出（`/tmp/tuck_verify_tests.log` 原样副本） |
| `cargo-test-workspace-all-features.txt` | `cargo test --workspace --all-features --no-fail-fast` 原始输出（`/tmp/tuck_expected_red.log` 原样副本） |
| `clippy-all-features.txt` | `cargo clippy --workspace --all-features` 原始输出（`/tmp/tuck_verify_clippy.log` 原样副本） |
| `tuck-post-snapshot.txt` | 运行后快照：Git 状态不变；gitignored 账本追加的 1 行在末尾 |

运行环境说明：本机非登录 shell 的默认 `PATH` 没有 cargo；运行前把
`/opt/homebrew/Cellar/rustup/1.29.4/bin` 前置到 `PATH`（rustc/cargo 1.98.1，与 Tuck 既有账本行一致）。
没有联网安装任何东西，没有改动 Tuck 任何被 Git 跟踪的文件。

原始日志在 `/tmp` 生成时后缀是 `.log`；因 `helix-mind/.gitignore:27` 忽略 `*.log`，
入库副本按既有证据目录惯例（如 `anaphase-baseline-readonly-2026-12-29/*.txt`）改名为 `.txt`，内容逐字节未改。