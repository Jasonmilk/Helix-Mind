# Foundation 第 3 单验收：Tentacle 统一执行 runtime/loader（2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（**执行 runtime 统一切片；SD-03/SD-05 仍未实现/OPEN**）
- **执行 owner**：db-agent；**独立验收 / 合并 / 归档**：lead
- **交付**：`a19a675`（基线 `helix-tentacle rs@afc3ebd`）；**fast-forward 合入 `helix-tentacle rs@a19a675`**；lead 验收后另提交 `1546828`，把 [ADR-0002](/Users/jason/Developer/Jasonmilk/helix-tentacle/docs/decisions/ADR-0002-unified-plugin-runtime-and-trust-layer.md) 从 Draft 接受为 Active。分支 `db-agent/tentacle-unified-runtime` 保留；临时 worktree 已移除。
- **依据**：[Foundation 3 交接单](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-foundation-3-tentacle-runtime-2026-12-30.md)、[SD-03 Step 0 只读取证与选项](/Users/jason/Developer/Jasonmilk/helix-mind/docs/reviews/sd03-tentacle-permissions-baseline-and-options-2026-12-30.md)、Accountable 2026-12-30 路线与 GM 防漏钉。
- **未 push**；Anaphase、Tuck、helix-mind、Cellrix 未被本单修改。默认 Anaphase runtime 仍 legacy，旧 `run_cycle`/`pipeline` 未归档。

## 结论

`tentacle` 主二进制已删除旧的无条件 `ProcessTool` 旁路，启动时统一经 `RuntimeLoader` 加载插件；stdio/http/grpc 共享同一 registry 与执行路径。`.wasm` 走 `WasmTool`+`WasmSandbox`；沙箱方言 `.js` 走 `RuntimeJsTool`+`JsSandbox`（参数注入）；legacy Node/外部执行体默认**具名拒绝**，只有操作者显式 `--trust-layer <TOOL>` 才走 `TrustedProcessTool` 信任层。统一 runtime 不可用/加载/执行失败均具名失败，**不回落** ProcessTool。`calc`/`numbers`/`rate` 已迁移为沙箱 JS，其中 `calc` 在真实主二进制的 stdio/http/grpc 三种传输上通过统一路径得到正确结果。

本单验收的是**执行路径统一与显式信任层**，不是权限系统：SD-03（权限声明强制/默认拒绝）与 SD-05（Critical 共识/调用方认证）仍 OPEN；信任层不是沙箱，不做权限声明强制。

## 交付内容

- 新增 [`crates/tentacle-tools/src/runtime_loader.rs`](/Users/jason/Developer/Jasonmilk/helix-tentacle/crates/tentacle-tools/src/runtime_loader.rs)：统一路由、`RejectedTool`、`TrustedProcessTool`、`RuntimeJsTool`、显式信任层成员与加载报告；含 5 个单元测试。
- [`crates/tentacle/src/main.rs`](/Users/jason/Developer/Jasonmilk/helix-tentacle/crates/tentacle/src/main.rs)：主二进制接入 `RuntimeLoader`；删除旧 `ProcessTool`；新增可重复 `--trust-layer`；stdio/http/grpc 共享已加载 registry；移除 HTTP 模式的二次扫描。
- `tentacle-js`：新增 `execute_with_params`，把请求参数以 JSON 注入 QuickJS 全局 `__tentacle_params__`，原 `execute`/quota 入口保持无参数语义；补单元测试。
- fixtures：`calc`/`numbers`/`rate` 迁移为沙箱 JS（更新 manifest SHA-256）；`weather`/`web_search`/`fs-mcp.*` 保持 legacy Node，默认具名拒绝但保留发现/索引。
- 文档：README（含中文）、架构、安全卷、ADR-0002（Draft→lead 验收后 Active）；明确 SD-03/SD-05 OPEN、权限声明未强制、信任层不是沙箱。
- 真实主二进制 e2e：5 个测试覆盖 stdio/http/grpc 的 `calc` 统一路径与 manifest 索引、legacy 默认拒绝、显式信任层 opt-in、统一 JS 失败不回退 ProcessTool。

## 独立验证读数

| 判据 | 结果 | 证据 |
|---|---|---|
| `cargo test --workspace`（`a19a675`；离线，基线 Cargo.lock） | **exit 0；164 passed / 0 failed / 0 ignored**（基线 153 + 新增 11） | [lead 独立日志](assets/foundation-3-tentacle-runtime-2026-12-30/lead-independent-cargo-test-workspace.txt) |
| 真实主二进制 e2e | 5 passed（含 stdio/http/grpc calc、legacy 拒绝、信任层 canary、无回退探针） | [db-agent workspace 日志](assets/foundation-3-tentacle-runtime-2026-12-30/tentacle_cargo_test_workspace.txt) |
| 合并后构建 | `cargo build -p tentacle` exit 0（离线） | lead 构建日志（本地临时）与探针记录 |
| 范围/状态 | 19 个文件；worktree 干净；只改 helix-tentacle | [db-agent scope/status](assets/foundation-3-tentacle-runtime-2026-12-30/tentacle_scope_deps_status.txt) |

## 硬边界与防回退核对

- **无静默回落**：lead 核对 `crates/tentacle/src` 已无 `ProcessTool`/旧进程实例化；统一路径失败映射为 `runtime_js_sandbox`/`runtime_unavailable`/`runtime_load_failed` 等具名错误；e2e 探针证明统一 JS 失败后不产生 Node/ProcessTool 成功或 `raw_output`，且无 `[trust-layer] execute`。
- **显式信任层**：`--trust-layer` 默认为空；只有静态分类 legacy 的 `.wasm`/沙箱 `.js` 之外的执行体才可能进入；`.wasm`/沙箱 JS 即使被列名仍走统一 runtime；无 `--trust-layer` 时旧 shell/Node 不启动（canary 不生成）。信任层与统一路径都在加载阶段静态决定，不是失败后 fallback。
- **工具发现**：manifest 仍保留索引；被拒工具执行返回 `runtime_rejected[...]`；没有静默删工具/改工具名。
- **范围与安全**：未实现 SD-03/SD-05 策略本体；未扩默认监听/CORS/认证；未改其他仓；未访问 live/真实凭据/付费外网；测试全部本地 fixtures/临时目录/回环。
- **文档如实**：README/安全卷/ADR 均明确权限声明与共识仍 OPEN；信任层明确“不是沙箱”。

## 已知缺口 / 切换默认前需处理或明确接受

1. **默认拒绝旧 Node 工具，Anaphase 启动器尚未传信任层**：`weather`/`web_search`/`fs-mcp.*` 默认具名拒绝，manifest 仍可发现/索引。Anaphase 的 `up` 启动器目前只传 `--transport grpc --grpc-port ... --plugins-dir ...`，未传 `--trust-layer`（[`src/bin/up.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/bin/up.rs#L222)）；因此默认本地真实栈中这些工具会被拒绝，除非运维显式加信任层参数。另一方面，Anaphase 的 identity 拼装用 `list_tools()` 返回的 manifest 全量列出工具（[`src/identity_prompt.rs`](/Users/jason/Developer/Jasonmilk/anaphase-helix/src/identity_prompt.rs#L83)），被默认拒绝的工具仍可能出现在模型工具目录里。**真实 E2E/默认切换前必须对齐该部署与工具目录口径**（显式信任层配置，或调整工具目录/迁移旧工具）；本单只动 Tentacle，未改 Anaphase。`weather`/`web_search` 等旧工具在 `--trust-layer` 下的真实联网执行也未验证。
2. **`calc` 迁移的边缘语义差异**：`calc` 的常规整数/浮点运算、`^`/`**` 右结合、大整数幂、除法与括号已在 e2e 通过；但与旧 Python 版本存在边缘差异：`-7%3` 新 `-1` / 旧 `2`，`7%-3` 新 `1` / 旧 `-2`，`-7.5%2` 新 `-1.5` / 旧 `0.5`，负数分数幂 `(-2)^0.5` 新为 `non-finite result` / 旧为复数。见 [lead calc 边缘探针](assets/foundation-3-tentacle-runtime-2026-12-30/lead-calc-edge-probe.txt)。这不影响 runtime/loader 统一与不回落验收，但**不是逐值兼容旧 calc**；若要求 calc 作为严格 drop-in，需另开小修（Python 取模/复数语义或明确接受新语义）。
3. **真实 Anaphase↔Tentacle / live-agent E2E 未做**：本单验证真实 `tentacle` 主二进制与本地 fixtures；未做 Anaphase 真实进程调用 Tentacle、未启动 live-agent 进程全链。真实 E2E 阶段需验证。
4. **无真实 `.wasm` fixture 的进程级 e2e**：WASM 统一路径/沙盒不可用/损坏/完整性失败由 `RuntimeLoader` 单测与既有 `WasmTool` 测试覆盖；未构造新 wasm fixture 做真实主二进制执行。已如实登记。
5. **ADR 与权限边界**：ADR-0002 已由 lead 验收为 Active；SD-03/SD-05 仍 OPEN；信任层不是沙箱，manifest 的 `permissions` 仍未被强制；本单不宣称权限系统完成。

## 下一步

按已确认路线进入**真实 E2E**。在此之前需先处理/明确上面的第 1 项（Anaphase `up` 的信任层参数与模型工具目录）和第 2 项是否接受；真实 E2E 仍应遵守 SD-03 关闭前的爆炸半径约束：只用受控/白名单无害工具与合成凭据，不开放未受控 ProcessTool、不碰 live/真实凭据、无付费外部 API。旧 `run_cycle`/`pipeline` 仍默认保留，待真实 E2E、默认切换与迁移说明后再归档。

## 证据

归档目录：[assets/foundation-3-tentacle-runtime-2026-12-30](assets/foundation-3-tentacle-runtime-2026-12-30/)
- [实施计划](assets/foundation-3-tentacle-runtime-2026-12-30/PLAN-foundation-3-tentacle-runtime-2026-12-30.md)、[交付报告](assets/foundation-3-tentacle-runtime-2026-12-30/REPORT-foundation-3-tentacle-runtime-2026-12-30.md)
- [db-agent workspace 测试](assets/foundation-3-tentacle-runtime-2026-12-30/tentacle_cargo_test_workspace.txt)、[范围/依赖状态](assets/foundation-3-tentacle-runtime-2026-12-30/tentacle_scope_deps_status.txt)、[lead 独立测试](assets/foundation-3-tentacle-runtime-2026-12-30/lead-independent-cargo-test-workspace.txt)、[lead calc 边缘探针](assets/foundation-3-tentacle-runtime-2026-12-30/lead-calc-edge-probe.txt)
- [lead ADR-0057 consumer refs](assets/foundation-3-tentacle-runtime-2026-12-30/lead-adr-0057-consumer-refs.txt)（消费面更新后的引用检查）

- **验收记录提交**：`helix-mind rs@<to-backfill>`（本报告 + 归档证据）。
