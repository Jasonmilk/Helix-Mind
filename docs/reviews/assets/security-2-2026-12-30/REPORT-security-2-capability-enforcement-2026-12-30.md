# Security-2 交付证据卡：受支持路径网络 / 文件系统 / 资源能力真实强制（2026-12-30）

- 状态：**代码/测试/文档完成，停在本地工作树等待 lead 验收**；未 commit/push/merge。仅写 `helix-tentacle`（基线 `rs@c37bbc8`，只读五仓未改）。
- 范围：`NativeHttp`（`targeted_scraper`）allowlist 出网；WASM preopen 硬化；WASM/JS `max_memory_mb`/`max_cpu_time_ms` 真实封顶且 unary/stream 具名一致；未闭环字段继续具名 `PermissionDenied`。不做 OS 沙箱、不改 trust-layer、不做 SD-05、SD-03 未全关。

## 1. 结论与关键强制点（文件:行号）

- 权限语法/裁定单一来源：`crates/tentacle-core/src/network.rs:40`（`from_entries`）、`:97`（`check_url_parts`）、`:157`（`filter_resolved_ips`）；`crates/tentacle-core/src/permission.rs:149`（`authorize_native_http`）、`:202`（`authorize_unified`）、`:325`（filesystem 校验）、`:377`（资源校验）。
- NativeHttp 强制：`crates/tentacle-http/src/lib.rs:64`（`PolicyResolver` DNS 复核+过滤）、`:119`（`build_controlled_client`：`.no_proxy()`、逐跳同源 redirect ≤5、策略 resolver）、`:215`（`with_policy`）、`:242`（`validate_url`）；`crates/tentacle-tools/src/targeted_scraper.rs:243`（execute 先过门并重建受控客户端）、`:68`（scrape 全 URL 预校验、错误映射、403）。
- WASM 硬化/资源：`crates/tentacle-wasm/src/lib.rs:179`（`prepare_preopen` canonicalize/拒绝 symlink 根/非目录）、`:441`（`store.limiter` StoreLimits）、`:465`（epoch deadline）、`:499`（CPU 具名映射）。
- JS 资源：`crates/tentacle-js/src/lib.rs:212`（任务级 `set_memory_limit`）、`:301`（CPU 取消原因具名）、`:459`（`execute_with_quota_params` 更紧 deadline 与兜底）。
- 传输一致：`crates/tentacle-transport-http/src/lib.rs:233`（stream 非权限失败 500 JSON 保留 `e.to_string()` 具名文本，与 unary 一致）；stdio/gRPC/MCP 同走 `execute_authorized`。
- 文档：新增 `docs/decisions/ADR-0005-capability-enforcement-network-filesystem-resources.md`（Draft 待验收）；同步 `README.md`、`README.zh-CN.md`、`docs/spec/{safety,architecture,contract}.md`；ADR-0002/0003/0004 原文未改。

## 2. 测试与故障注入读数（真实命令/exit code，日志在 `evidence/security-2/`）

| 项 | 命令 | 结果 | 日志 |
|---|---|---|---|
| 全量 | `cargo test --workspace` | **exit 0，222 passed / 0 failed**（基线 199，+23） | `02-full-cargo-test-workspace.log` |
| tools scraper feature | `cargo test -p tentacle-tools --features scraper` | **exit 0，32 passed / 0 failed**（含 `targeted_scraper` 14） | `03-tools-scraper-tests.log` |
| Security-2 主二进制 E2E | `cargo test -p tentacle --test security2_capability_e2e` | **exit 0，3 passed**（stdio 超限/恢复/加载期拒绝；HTTP unary+stream 具名一致/恢复；trust-layer 回归） | `05g-redteam-e2e-security2.log` |
| Security-1 回归 | `cargo test -p tentacle --test security_permission_e2e` | exit 0，4 passed | `05h-redteam-e2e-security1-regression.log` |
| 专项 | core network 6 / http 11 / scraper 14 / wasm 13+doc1 / js 17+doc1 / runtime_loader 12 | 全部 exit 0 | `05a`–`05f` |
| 故障注入 F1–F7 | 备份+sha256 → 注入 → 对应测试红 → 恢复 → sha 一致 → 复跑绿；覆盖 host 校验、redirect、DNS filter、`.no_proxy`、WASM memory limiter、preopen symlink、WASM CPU 具名、JS memory、JS CPU 具名（9 次注入） | **全部 PASS**（红色 exit 101，恢复 sha 一致，绿色 exit 0） | `fault-injection-summary.txt` + `fault-injection-F*.log` |
| 红队自查 | 18 项攻击面：未声明出网、host/IP literal/userinfo、跨源 redirect、DNS rebinding/localhost、代理 env、WASM preopen/`..`/绝对路径/symlink/悬空、非 WASM fs、内存/CPU 超限、非法 0 声明、stream 绕过、trust-layer 边界 | 全部被拒绝/具名失败/边界保持；`cargo test` 佐证 | `red-team-self-review.md` |
| 静态检查 | `git diff --check` exit 0；新增 `network.rs`、`security2_capability_e2e.rs` rustfmt clean；既有修改文件有基线漂移未全仓格式化 | 通过/如实记录 | `06-git-diff-check.log`、`04-rustfmt-check-*.log` |

## 3. 改动与最终状态

- `git diff --stat`（已跟踪 14 文件）：**2001 insertions(+), 200 deletions(-)**；未跟踪 3 文件：`network.rs` 567 行、`security2_capability_e2e.rs` 590 行、`ADR-0005` 84 行。
- 最终 `git status --short`：`M README.md`、`M README.zh-CN.md`、`M crates/tentacle-core/src/{lib,permission}.rs`、`M crates/tentacle-http/{Cargo.toml,src/lib.rs}`、`M crates/tentacle-js/src/lib.rs`、`M crates/tentacle-tools/src/{runtime_loader,targeted_scraper}.rs`、`M crates/tentacle-transport-http/src/lib.rs`、`M crates/tentacle-wasm/src/lib.rs`、`M docs/spec/{architecture,contract,safety}.md`；`?? crates/tentacle-core/src/network.rs`、`?? crates/tentacle/tests/security2_capability_e2e.rs`、`?? docs/decisions/ADR-0005-capability-enforcement-network-filesystem-resources.md`（原样见 `06-final-repo-status.txt`）。
- 证据根：`/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/security-2/`（基线 `00/01`、全量/专项 `02/03/05*`、故障注入 `fault-injection-*`、红队 `red-team-self-review.md`、状态 `06*`；不随仓提交）。

## 4. 未验证项 / 已知边界（如实声明）

1. 非 OS 沙箱：WASM/JS 进程内运行时强制；CPU 为 epoch/协变中断封顶执行时长，不是 OS 级 CPU 记账；trust-layer 仍不检查/不强制 `permissions`（非沙箱），SD-03 未全部关闭，SD-05 OPEN。
2. DNS 系统 resolver 是信任起点（未做 DoH/DNSSEC）；普通 hostname 仅公网单播、私有地址仅显式 IP 字面量、`localhost`/`*.localhost` 仅 loopback；每次连接解析经 `PolicyResolver` 不再二次查询；redirect 仅同源。
3. 仅本地回环/临时目录/合成 WAT+JS 测试，未做真实公网 DNS/站点/凭据端到端；gRPC/MCP 资源超限未单独加 E2E（代码共用 `execute_authorized`，错误文本保留；HTTP/stdio 已真机验证，gRPC stream 权限门既有回归通过）。
4. `targeted_scraper` 是唯一受支持 NativeHttp 路径；`IdentityHttpClient::new()`/`with_identity_labels()` 仅兼容非受控路径，仓库静态检查未发现其它业务出网调用方。
5. WASM/JS 失败后逻辑回收与复用已验证，未做 OS RSS/CPU 外部审计；公网 IP 直连成功仅由 core 分类单测/resolver 路径覆盖。
