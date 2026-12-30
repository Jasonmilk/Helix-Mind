# Default-switch-1 交付证据卡：Anaphase → Tentacle 每调用方 Key 适配（2026-12-30）

- 状态：**代码/本地测试/证据完成，停在本地工作树等待验收**；未 commit/push/merge。仅改 `anaphase-helix`（基线 HEAD `56dad940ae76`）；只读五仓 `helix-tentacle@7c94999f8b38`、`Tuck@b2389ce4ce64`、`helix-mind@d0e5fc62ffe0`、`Cellrix@567e416448fe`、`FlowModus@94d5f22fb3d4` 均 clean。
- 范围：`anaphase` 所有发往 Tentacle 的 gRPC RPC 统一带 SD-05 调用方 key；`tentacle_endpoint` 已配置但缺 key/空 key/非法 key/不安全文件源时 fail-closed，不建匿名连接、不静默回退。未做 Critical 审批/续接客户端集成、未切默认 runtime、未改 config DATA-ONLY。

## 1. 实现与关键行号

- `src/adapters/tentacle.rs:28` `TentacleCallerCredential`（仅 `key_id.secret`；`from_env()` 只读 `ANAPHASE_TENTACLE_CALLER_KEY`/`_FILE`，双源冲突/缺失/空/非法/文件权限过宽具名失败；`Debug` 脱敏；无 `Display`/访问器）；`:181` 客户端通道 `with_interceptor` 对每个 RPC 注入 `Authorization: Bearer <key>`；`:151` error 映射保留 `Unauthenticated`/`PermissionDenied`/`Unavailable` 具名 code，不含 metadata/secret。
- `src/pipeline/mod.rs:609` `resolve_binding` 仅在 endpoint 非空时读凭据；`:619` `resolve_binding_with_credential` 缺凭据直接返回 `BindingState::Unreachable`，不建立 Tentacle 连接；`:631` 警告改为 `Tool execution will be refused.`，删除 legacy 回退文案。
- `src/foundation_entry.rs:225` `/v1/chat` 在任何 Tentacle 连接/健康检查前先取凭据，失败返回 `tentacle_unavailable: ...`；`src/bin/foundation_run.rs:79` 启动阶段同样提前失败；`src/identity_prompt.rs:81` 工具目录探测改为具名 degraded；`src/main.rs:1158` 保留 `Unreachable` 三态不被覆写为 `Unbound`（`:1219` 未绑定补写也排除 Unreachable）。
- 行预算登记（未手改生成 ratchet）：`ci/baseline.toml` 更新 3 个 seed、`pipeline/mod.rs` fix cap 34→42、新增 `tentacle.rs` fix 47 + bounded split 80、`src/` fix 81→92（全部引用既有 `SD-01` pit）。

## 2. 测试读数（命令与 exit code 见 `evidence/default-switch-1/commands-and-exit-codes.txt`）

| 项 | 命令 | 结果 | 日志 |
|---|---|---|---|
| 新凭据/mock 集成 | `cargo test --test tentacle_caller_key -- --nocapture` | **exit 0，6 passed / 0 failed**（Debug 脱敏、非法格式不 echo、缺/空/双源/权限、匿名 RPC 拒+零副作用、生产 `resolve_binding` 缺 key 不连） | `caller-key-unit.log` |
| 真实 Tentacle + 真实 Tuck gate E2E | `cargo test --test tentacle_caller_key_e2e -- --ignored --nocapture` | **exit 0，1 passed**（`key_count=4`；正确 key 发现/执行；仅 read scope 执行 `INSUFFICIENT_SCOPE`；错/撤销/过期 `Unauthenticated/INVALID_TOKEN`；真实 Tuck gate Pass/403/401；日志、audit chain、key 文件 secret 与 `Bearer ` 命中 0） | `caller-key-real-e2e.log` |
| 真实 Anaphase+Tentacle+Tuck `/v1/chat` E2E | `cargo test --test foundation_main_path foundation_http_chat_real_tentacle_caller_key_and_real_tuck_gate -- --ignored --nocapture` | **exit 0，1 passed（1.01s）**（正确 key：真实 `/v1/chat` 执行 `numbers`、gate pass、reply `The answer is 14.`；缺/空 key：503、`tentacle_caller_key_missing`、无 period/LLM/audit/Tuck 新记录；全量日志 secret 与 `Bearer ` 0） | `real-e2e-raw.log` |
| 相关回归（已跑部分） | `cargo test --test execution_gate` | exit 0，3 passed | `blocked-host-start-delay-foundation-main-path.log` |
| 行预算/空白/格式 | `check_line_budget.py --root .`；`git diff --check`；新文件 `rustfmt --check` | **全部 exit 0** | `line-budget.log`、`git-diff-check.log` |

说明：新测试两份日志在最终 `rustfmt` 之前跑出（随后只做纯空白格式化）；未再重跑。`cargo test --all-targets` 与 `foundation_main_path` mock 回归复跑被本机进程启动策略阻塞：每个新编译测试二进制首次 exec 在 `_dyld_start` 等待 25s–5min+，4 个 mock 测试仅报 `anaphase did not become ready; stderr=`（8s ready 宽限内子进程未进入 main，尚未发请求/断言），非逻辑断言失败；同一 `anaphase` 二进制已跑通上表真实 E2E。如实列为未验证项。

## 3. 红队自查（`red-team.log`）

- 匿名路径：`GrpcTentacleAdapter::new` 必须传凭据（类型强制，无匿名构造/开关）；mock 匿名 RPC 返回 `Unauthenticated` 且不增 manifest/执行计数；真实 Tentacle 对错误/撤销/过期/无 scope key 全部拒绝且错误不泄露 secret。
- 回退面：`tentacle_endpoint` 已配置而缺/空 key 时 `resolve_binding` 在打开 TCP 连接前失败（本地监听测试 + 真实 `/v1/chat` 503，无 LLM/Tuck/audit/Tentacle 副作用）；`main.rs` 保留 `Unreachable` 状态；`identity_prompt` 降级具名。
- 密钥泄露：`TentacleCallerCredential` 无 `Display`/访问器，`Debug` 固定 `<redacted>`；真实 E2E 汇总扫描 Tentacle/Tuck stdout+stderr、Tuck audit chain、临时 caller-key 文件、Anaphase 日志，secret 与 `Bearer ` 命中 0；Tuck gate token 与 Tentacle caller key 环境变量完全独立。

## 4. 改动与最终状态

`git diff --stat`（已跟踪 20 文件，**718 insertions(+), 81 deletions(-)**）：`ci/baseline.toml` +31/-12；`src/adapters/tentacle.rs` +177/-21；`src/pipeline/mod.rs` +24/-3；`src/main.rs` +11/-5；`src/bin/foundation_run.rs` +4/-2、`src/foundation_entry.rs` +4/-2、`src/identity_prompt.rs` +7/-4；`tests/common/mod.rs` +75/-4；`tests/foundation_main_path.rs` +283/-1；`tests/replay_guard.rs` +68/-10；其余迁移测试文件共 +36/-26（详见 `git-diff-stat.txt`）。未跟踪 2 文件：`tests/tentacle_caller_key.rs`（185 行）、`tests/tentacle_caller_key_e2e.rs`（466 行）。

最终 `git status --short`：`M ci/baseline.toml`；`M src/adapters/tentacle.rs`、`src/bin/foundation_run.rs`、`src/foundation_entry.rs`、`src/identity_prompt.rs`、`src/main.rs`、`src/pipeline/mod.rs`；`M tests/common/mod.rs`、`tests/execution_gate.rs`、`tests/foundation_main_path.rs`、`tests/foundation_vertical_slice.rs`、`tests/irreversible_matrix.rs`、`tests/mock_tentacle.rs`、`tests/pipeline_e2e.rs`、`tests/plugin_live.rs`、`tests/replay_guard.rs`、`tests/run_cycle_pipeline.rs`、`tests/security_gate.rs`、`tests/stage_events.rs`、`tests/tuck_gate.rs`；`?? tests/tentacle_caller_key.rs`、`?? tests/tentacle_caller_key_e2e.rs`（原样见 `git-status-short.txt`）。

## 5. 未验证项 / 环境边界（如实声明）

1. 全量 `cargo test --all-targets` 未跑完；`foundation_main_path` 其余 4 个 mock 回归与 `plugin_live`/`mock_tentacle`/`pipeline_e2e`/`security_gate`/`tuck_gate`/`stage_events`/`run_cycle_pipeline`/`irreversible_matrix`/`replay_guard` 等目标虽已完成编译与调用点迁移，但本机首次启动阻塞导致未取得绿读数，验收前应在正常环境复跑。
2. 新增两份测试在最终 `rustfmt` 前执行；`rustfmt` 为纯格式变更，未改动断言/逻辑，但未再次运行（受同一启动阻塞影响）。
3. 未做真实 `foundation_run` 二进制全链路（本单真实 E2E 走 `anaphase --runtime foundation`）；未验证 Critical 审批/续接客户端集成、默认 runtime 切换；这些均超出本单边界。
4. 真实 E2E 使用本地临时生成合成凭据与临时 key 文件，未触碰任何 live/生产凭据；只读五仓未改。
