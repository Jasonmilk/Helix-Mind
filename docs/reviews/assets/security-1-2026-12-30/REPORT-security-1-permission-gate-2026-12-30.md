# Security-1 交付报告：统一权限门与默认拒绝（SD-03 选项 C Phase 1）

- 日期：2026-12-30
- 状态：**代码/测试/文档完成，停在本地工作树等待 lead 验收**；未 commit/push/merge
- 仓库与基线：`helix-tentacle` `rs@1546828`（工作树从该干净基线出发）；只读五仓 `anaphase-helix@56dad94`、`Tuck@b2389ce`、`helix-mind@100c605`、`Cellrix@567e416`、`FlowModus@94d5f22`，最终核对均 clean
- 范围结论：仅完成 Security-1；**SD-03 未全部关闭，SD-05 仍 OPEN，CLI-1 未开工**（CLI-1 明确要求先验收 Security-1 并由 lead 确认基线 commit）

## 1. 结论先行

- 新增唯一权限决策模块 `tentacle-core::permission`（`PermissionGate` / `ExecutionSurface` / `PermissionReceipt` / `PermissionDeniedTool` / `execute_authorized` / `execute_stream_authorized`）。
- 受支持的 `unified-runtime` 路径采用**能力级默认拒绝**：空权限纯计算放行；声明了但当前无强制点的能力一律具名 `PermissionDenied`，**不当 advisory**。
- 覆盖真实可达路径：stdio、HTTP `/execute` 与 `/execute_stream`、gRPC `ExecuteTool` 与 `ExecuteToolStream`、MCP `tools/call`、`RuntimeLoader`、`PluginLoader`、`WasmTool`/`JsTool`/`RuntimeJsTool`/`TrustedProcessTool`/`TargetedScraper` 以及 WASM/JS 沙箱库入口。
- `trust-layer` 保持选项 C 边界：显式 `--trust-layer` 静态 opt-in；**不检查/不强制 `permissions`、不是沙箱、不是失败后的 fallback**；回执/日志显式 `permissions_enforced=false`、`non_sandbox=true`。
- 全量回归：`cargo test --workspace` **exit 0，190 passed / 0 failed**（基线 164 passed，净增 26）；真实主二进制安全 E2E 4 passed；故障注入红→恢复后绿已留证。

## 2. 权限门位置与能力裁定

| 执行面 | 允许 | 具名拒绝（副作用前） |
|---|---|---|
| `UnifiedRuntime(Wasm)` | 空权限纯计算；`filesystem` preopen（校验条目语法，保留既有 WASI 强制） | 非空 `network`；`execute:true`；`max_memory_mb`/`max_cpu_time_ms` 任一 `Some`；非法权限条目 |
| `UnifiedRuntime(JsSandbox)` / `Library` | 仅空权限纯计算 | 任何 `network`/`filesystem`/`execute:true`/资源上限声明；非法条目 |
| `NativeHttp`（`targeted_scraper`） | 无（Security-2 实现 network allowlist 前） | 一律 `network_enforcement_unavailable[...]`，先于参数解析/出网 |
| `TrustLayer` | 仅操作者显式 `--trust-layer <TOOL>` 登记的旧执行体；不检查/不强制 permissions | 未登记仍走既有 `RejectedTool`（`runtime_rejected`）；无名工具拒绝；`.wasm`/沙箱 JS 列名也不切层 |
| `NamedReject` | 不执行；保留 manifest 索引 | 所有执行/流式入口具名拒绝（`PermissionDeniedTool` 或既有 `RejectedTool`） |

要点：

- `execute`：统一 runtime 不提供受控子进程能力，`execute:true` 拒绝；需要旧外部进程只能走显式 trust-layer（不受权限声明保证）。空权限纯计算工具（如既有 `calc`/`numbers`/`rate`）保持可用。
- `network` / `max_memory_mb` / `max_cpu_time_ms`：本单不实现 allowlist/配额硬接线；非空声明在受强制路径具名拒绝，不宣称已限制。
- `filesystem`：WASM 保留 preopen 强制；JS 沙箱 / Library 声明 `filesystem` 具名拒绝。
- Manifest 校验：空名在 `register_manifest`/`scan_plugins`/`PermissionGate::authorize` 拒绝；扫描跳过空 `executable`；控制字符/空权限条目/未知 filesystem 前缀等非法声明拒绝；`trust-layer` 的声明按 C 边界不生效。

### 传输层错误映射（允许与拒绝均有测试）

| 传输 | 拒绝结果 |
|---|---|
| stdio | `ok=false`，`error` 以 `permission denied:` 开头 |
| HTTP `/execute` 与 `/execute_stream` | HTTP `403`，JSON `{"error":"permission denied","code":"PERMISSION_DENIED","detail":...}` |
| gRPC `ExecuteTool` 与 `ExecuteToolStream` | `tonic::Code::PermissionDenied`，消息含 `permission denied:` |
| MCP `tools/call` | JSON-RPC error `-32003`，`message="permission denied: ..."`，`data.code="PERMISSION_DENIED"` |

拒绝发生在工具执行/参数解析/出网之前；其它错误保持既有传输语义。

## 3. 信任层边界与文档诚实化

- 日志/详情：`route=trust-layer`、`permissions 不强制、非沙箱（operator opt-in）`、`[trust-layer] execute ... permission_enforced=false non_sandbox=true`。
- 既有 Foundation 3 no-fallback / legacy 默认拒绝 / `.wasm` 与沙箱 JS 不因列名切层等回归继续通过；新增真实主二进制 canary：未信任的 `.sh` 写 canary 不产生，显式 `--trust-layer` 后才执行并留边界日志。
- 新增 `docs/decisions/ADR-0003-permission-gate-default-deny-and-trust-layer-boundary.md`（**Draft**；ADR-0002 原文未改）；更新 `README.md`、`README.zh-CN.md`、`docs/spec/safety.md`、`docs/spec/architecture.md`、`docs/spec/contract.md`、`crates/tentacle-core/src/manifest.rs` 注释。
- 文档明确：SD-03 未全部关闭、SD-05 仍 OPEN、trust-layer 非沙箱/非权限强制、完整 network allowlist/配额/路径硬化归 Security-2、CLI-1 未做。

## 4. 验证证据（真实命令、exit code、读数）

环境：`PATH="/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH"` + `CARGO_NET_OFFLINE=true`；工作目录 `/Users/jason/Developer/Jasonmilk/helix-tentacle`。原始日志根：`/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/security-1/`。

| 项 | 命令 | 结果 | 原始日志 |
|---|---|---|---|
| 基线 | `git status --short` / rev-parse / 只读仓核对 | `rs@1546828` 干净；五仓 clean | `00-baseline-status.txt` |
| 基线测试 | `cargo test --workspace` | exit 0，**164 passed / 0 failed** | `01-baseline-cargo-test.txt` |
| 最终全量 | `cargo test --workspace` | exit 0，**190 passed / 0 failed**（23 suites，+26） | `02-final-cargo-test-workspace.txt` |
| 安全 E2E | `cargo test -p tentacle --test security_permission_e2e` | exit 0，**4 passed / 0 failed**（stdio / HTTP execute+stream / gRPC unary+stream / trust-layer canary+非强制标注） | `03-final-security-permission-e2e.txt` |
| tools 全 feature | `cargo test -p tentacle-tools --features runtime,scraper` | exit 0，**40 passed / 0 failed**（含 TargetedScraper 本地回环 canary 零连接、RuntimeLoader/PluginLoader） | `04-final-tentacle-tools-runtime-scraper.txt` |
| 传输专项 | `cargo test -p tentacle-transport-http -p tentacle-transport-grpc -p tentacle-transport-mcp` | exit 0，**44 passed / 0 failed** | `05-final-transports.txt` |
| 故障注入红 | 临时让 `authorize_unified` 对非空 `network` 提前放行；跑 core 网络拒绝测试 + 安全 E2E | exit 101；core **0 passed/1 failed**；E2E **1 passed/3 failed**（stdio/http/grpc 拒绝断言失败；trust-layer canary 仍绿） | `06`, `07` |
| 恢复后绿 | 恢复字节一致备份（sha256 校验）后复跑同两条命令 | exit 0；core **1 passed**；E2E **4 passed** | `08`, `09`, `10-fault-injection-method.txt` |
| 最终状态 | `git status --short` / `git diff --stat` / 只读仓核对 | 仅 `helix-tentacle` 预期改动；只读五仓 clean；无 commit | `11-final-repo-status.txt` |

补充：新增两个 Rust 文件已 `rustfmt --check` 通过（`12-new-files-rustfmt-check.txt`）；`cargo fmt --all -- --check` 仍非 0（基线多文件未格式化，未做全仓格式化以免污染 diff，`13-fmt-all-check.txt`）；`git diff --check` exit 0。

## 5. 改动文件

- 新增：`crates/tentacle-core/src/permission.rs`、`crates/tentacle/tests/security_permission_e2e.rs`、`docs/decisions/ADR-0003-permission-gate-default-deny-and-trust-layer-boundary.md`
- 修改（20 个已跟踪文件）：`README.md`、`README.zh-CN.md`、`docs/spec/{architecture,contract,safety}.md`、`crates/tentacle-core/src/{lib,manifest,registry,tool}.rs`、`crates/tentacle-wasm/src/lib.rs`、`crates/tentacle-js/src/lib.rs`、`crates/tentacle-tools/src/{wasm_tool,js_tool,targeted_scraper,loader,runtime_loader}.rs`、`crates/tentacle-transport-http/src/lib.rs`、`crates/tentacle-transport-grpc/src/lib.rs`、`crates/tentacle-transport-mcp/src/lib.rs`、`crates/tentacle/src/main.rs`
- 完整清单与 `git status --short` 见 `evidence/security-1/11-final-repo-status.txt`。

## 6. 未完成 / 未验证 / 风险清单

1. **SD-03 未全部关闭**：`permissions.network` allowlist、资源配额（`max_memory_mb`/`max_cpu_time_ms`）硬接线与 WASM 文件系统路径硬化属于 Security-2；`targeted_scraper` 在 Security-2 前一律拒绝；JS 沙箱目前只能拒绝声明，不支持宿主文件/网络能力。
2. **SD-05 仍 OPEN**：Critical 共识/调用方认证未接入实际传输路径；本单未实现也未宣称完成。
3. **trust-layer 的显式代价**：显式 opt-in 的旧外部执行体仍拥有宿主进程/网络/文件能力，manifest `permissions` 不被强制；这是选项 C 的边界。风险由操作者 opt-in 承担，需 lead/Accountable 明确接受；如要求权限强制须改走选项 A/OS 级沙箱。
4. **信任层非法/不支持声明**：按“不检查 permissions”的设计，trust-layer 不因声明非法而拒绝；未信任 legacy 统一 `runtime_rejected`，不执行。
5. **库直接调用名称校验细节**：`PermissionGate::authorize`/注册器/loader 拒绝空名；直接调用底层 `WasmSandbox`/`JsSandbox`（含大量既有 `Manifest::default()` 纯计算单测）走 `authorize_runtime_capabilities`，保留空名但**仍执行同一能力裁定**（任何非空能力声明按上述规则拒绝）。这是为不修改/弱化既有测试保留的低层 API 语义，非主二进制/传输可达工具路径；若后续要求底层 API 也强制名称，需要同步迁移既有单测契约。
6. **CLI-1 未开工**：按要求等待 Security-1 验收并由 lead 确认合入后的 commit；当前工作树未提交，不含任何 CLI 代码。
7. **既有工程 warning**：构建仍有既有 unused import / private interface 等 warning，未在本单顺手清理以控制 diff。
8. **未提交**：改动均在本地工作树，未 commit/push/merge；lead 验收后请再确认基线 commit 再启动 CLI-1。

## 7. 停止线

- 已停在本地分支等待 lead 验收；未实现 CLI/SD-05/network allowlist/配额硬接线；未改只读五仓；未改 Anaphase 默认 runtime/旧内核；未碰 live/真实凭据/付费外网；未 commit/push/merge。