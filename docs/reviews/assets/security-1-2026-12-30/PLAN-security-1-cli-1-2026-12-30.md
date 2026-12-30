# 计划：Security-1 统一权限门与默认拒绝（SD-03 Phase 1）

- 日期：2026-12-30
- 范围：仅 `/Users/jason/Developer/Jasonmilk/helix-tentacle`（基线 `rs@1546828`，开工时干净）
- 强制前置边界：`db-agent-handoff-cli-1-controlled-cli-2026-12-30.md` 明确要求 **先完成并验收 Security-1，基线为验收合入后的 commit，并由 lead 确认 commit 后才开工**。因此本计划只执行 Security-1；CLI-1 在执行清单中单列为 **Gate 之后的下一单，本轮不启动、不预写代码**，待 lead 验收确认后再继续。

## 0. 基线核对（已执行）

- 命令：`git -C helix-tentacle rev-parse --short HEAD`、`git status --short`；只读仓 `git status --short`。
- 证据：`evidence/security-1/00-baseline-status.txt`、`01-baseline-cargo-test.txt`。
- 实测读数：`helix-tentacle=1546828` 且干净；`cargo test --workspace` exit 0，**164 passed / 0 failed**（与工单基线一致）；其余五仓只读且干净。
- 停止线：若任一基线不符，停止不覆盖；当前已符合。

## 1. 单一权限门（tentacle-core）

- 新增 `tentacle-core::permission` 作为唯一权限决策模块：
  - `ExecutionSurface`：`UnifiedRuntime(Wasm | JsSandbox | Library)`、`TrustLayer`、`NativeHttp`、`NamedReject`。
  - `validate_manifest_identity`：拒绝无名/空名工具的注册与执行。
  - `PermissionGate::authorize(&Manifest, ExecutionSurface) -> Result<PermissionReceipt, ToolError>`：
    - `TrustLayer`：放行但回执明确 `enforced=false`、`not-a-sandbox`，不检查也不强制 manifest `permissions`。
    - `Wasm`：保留 `filesystem` preopen 强制（校验条目语法）；`network` 非空、`execute:true`、`max_memory_mb`/`max_cpu_time_ms` 非空一律具名拒绝（当前无强制点）；空权限纯计算放行。
    - `JsSandbox` / `Library`：仅空权限纯计算放行；任何 `network` / `filesystem` / `execute:true` / 资源上限声明均具名拒绝，不伪装成已强制。
    - `NativeHttp`（`targeted_scraper`，Security-2 前无 network allowlist 强制点）：无条件 `PermissionDenied`，先于参数解析与出网。
    - `NamedReject`：放行给占位工具自身返回既有具名拒绝（不改变 `runtime_rejected` 语义），或直接拒绝。
    - 非法声明（空/控制字符权限条目、空路径前缀等）在加载/执行前具名拒绝。
  - `PermissionDeniedTool`：加载期权限拒绝的占位 Tool，manifest 留在索引，执行返回 `ToolError::PermissionDenied`，不启动任何副作用。
  - `execute_authorized`：transports 统一调用，先走 `authorize` 再调用 `Tool::execute`；`Tool` 增加 `execution_surface()` 默认 `Library`（真实工具覆写）。
- 判据：
  - 全仓只有 `tentacle-core::permission` 定义权限允许/拒绝规则；传输层、loader、内置工具只调用门或传递声明，不新增权限布尔判断。
  - `rg "PermissionDenied"` 有真实构造点与测试断言。

## 2. Loader / 执行体接线

- `RuntimeLoader`：
  - `.wasm` / 沙箱 `.js` 加载时先调用权限门；拒绝时注册 `PermissionDeniedTool`（路由保持 `named-reject`，索引保留），不读取/实例化/调用外部进程。
  - legacy 未登记继续走 `RejectedTool`（`runtime_rejected`，现有 no-fallback 测试不变）。
  - legacy 显式 `--trust-layer` 调用门获得 `TrustLayer` 非强制回执，注册 `TrustedProcessTool`；detail/日志标注“非沙箱、permissions 不强制”。
  - `.wasm`/沙箱 `.js` 即便列名也不切 trust-layer（既有测试继续通过）。
- `TrustedProcessTool` 执行前再次过门并打印 `route=trust-layer permission_enforced=false` 边界日志；不宣称权限强制。
- `WasmTool` / `JsTool` / `RuntimeJsTool` / `tentacle-wasm` / `tentacle-js` 入口均调用同一门；`PluginLoader` 加载失败时也注册权限拒绝占位，保留索引不可执行。
- `TargetedScraper` 执行前调用门（NativeHttp），Security-1 阶段一律拒绝且不触网。
- `ToolRegistry` 注册/扫描拒绝空名 manifest。
- 判据：每条真实执行入口都能追溯到同一个 `PermissionGate::authorize`；没有新增隐式 ProcessTool/fallback。

## 3. 传输层拒绝语义（先于副作用、可识别）

- stdio：`ToolError::PermissionDenied` → `ok=false` 且 `error` 以 `permission denied:` 开头；其他错误保持原格式。
- HTTP `/execute` 与 `/execute_stream`：`PermissionDenied` → HTTP 403，JSON `{"error":"permission denied","code":"PERMISSION_DENIED","detail":...}`；其他错误维持既有 500。
- gRPC `ExecuteTool` 与 `ExecuteToolStream`：`PermissionDenied` → `tonic::Code::PermissionDenied`（消息以 `permission denied:` 开头或含 `PERMISSION_DENIED`）；其他错误维持 `Internal`。
- MCP `tools/call`：`PermissionDenied` → JSON-RPC error `-32003`，`data.code="PERMISSION_DENIED"`；其他错误维持既有 `isError:true`。
- 判据：每条传输的允许 + 拒绝均有测试，拒绝可在各自错误面识别，语义一致。

## 4. 测试清单与阈值

1. `tentacle-core` 单元测试：缺省纯计算允许；空名拒绝；非法 network/filesystem 声明拒绝；Wasm 的 filesystem 声明通过且 network/execute/resources 拒绝；JS/Library 任何能力声明拒绝；TrustLayer 放行且 `enforced=false`；NativeHttp 拒绝；`PermissionDeniedTool` 无副作用拒绝。
2. `tentacle-tools`：RuntimeLoader 的 wasm/js 权限拒绝占位、trust-layer 不强制 permissions 且可执行（canary）、legacy 默认拒绝且 canary 不产生、`.wasm`/沙箱 JS 列名不切 trust-layer；`TargetedScraper` 本地回环 canary 零连接；旧 `PluginLoader` 权限拒绝。
3. 传输层单元测试：HTTP execute + execute_stream 各一允许一拒绝（403/`PERMISSION_DENIED`）；gRPC unary + stream 各一允许一拒绝（`Code::PermissionDenied`）；MCP tools/call 允许 + 拒绝（`-32003`）；stdio 在真实主二进制测试中覆盖。
4. 真实主二进制 E2E（新增 `crates/tentacle/tests/security_permission_e2e.rs`，只用临时目录/本地回环/合成数据）：
   - stdio + HTTP + HTTP stream + gRPC：沙箱纯计算插件允许；
   - 沙箱 JS 声明 `network`（或 `execute:true`）加载即 `named-reject`，执行返回 `PermissionDenied`，HTTP 403/stream 403、gRPC PermissionDenied、stdio `permission denied`；
   - legacy canary 脚本：默认拒绝且 canary 不存在；`--trust-layer` 后可执行且日志 `route=trust-layer`、`permission_enforced=false`、canary 存在；
   - 信任层忽略 `permissions`（例如声明 `execute:false`/`filesystem` 仍执行），同时明确非沙箱；
   - `calc/numbers/rate` 等既有 fixtures 沙箱工具仍可用（由既有 runtime_e2e 回归覆盖）。
5. 故障注入（红绿证明）：对一条关键拒绝路径临时去掉门调用，确认新增测试失败，再恢复并复跑通过。
6. 全量回归：`cargo test --workspace` exit 0，通过数 **>= 164 + 新增数**，0 failed；原始日志落盘 `evidence/security-1/`。
7. 范围核对：`git status --short` 仅 `helix-tentacle` 内预期改动；其他五仓 `git status --short` 为空；不 commit/push/merge。

## 5. 文档与 ADR

- 新增 `docs/decisions/ADR-0003-permission-gate-default-deny-and-trust-layer-boundary.md`（**Draft**，待 lead 验收；不改写 ADR-0002）。
- 更新 `README.md`、`README.zh-CN.md`、`docs/spec/safety.md`、`docs/spec/architecture.md`、`docs/spec/contract.md`、`manifest.rs` 注释：如实描述三层语义、本单 `execute/network/filesystem/resources` 处置、传输错误映射、trust-layer 非沙箱/非权限强制、SD-03 未全部关闭、SD-05 仍 OPEN。
- 判据：文档不再宣称未实现能力已强制；明确“不能强制的声明不当 advisory”。

## 6. 交付与停止线

- 产物：一页方案/现状报告 `REPORT-security-1-permission-gate-2026-12-30.md`、原始证据目录 `evidence/security-1/`。
- 停止线：
  - 不实现 CLI-1/SD-05/network allowlist/资源配额硬接线；
  - 不改 Anaphase/Tuck/Mind/Cellrix/FlowModus；
  - 不改默认 runtime、不归档旧内核、不 push/不合并；
  - 若发现必须改变 trust-layer 边界或需要改只读仓，立即停下报告。
- 完成后交付报告并停下等待 lead 验收；**CLI-1 仅在 lead 验收 Security-1 并确认基线 commit 后另起执行**。

## 执行清单

- [x] 基线核对与基线测试（164 passed）
- [x] P1 权限门模块与 core 接线（`tentacle-core::permission` + 注册/扫描空名校验；新增 10 个 core 测试）
- [x] P2 loader / 内置工具 / 沙箱库路径接线（RuntimeLoader、PluginLoader、WasmTool/JsTool/RuntimeJsTool/TrustedProcessTool/TargetedScraper + WASM/JS 沙箱入口）
- [x] P3 传输层错误映射与统一调用（stdio、HTTP execute/stream、gRPC unary/stream、MCP tools/call）
- [x] P4 新增测试、真实主二进制 E2E、红绿验证、全量测试（`cargo test --workspace`: exit 0, **190 passed / 0 failed**；E2E 4 passed；tools `runtime,scraper` 40 passed；transports 44 passed；故障注入红 1 failed core + 3 failed E2E，恢复后全绿）
- [x] P5 文档与 ADR-0003（Draft；README.md/zh-CN、safety/architecture/contract、manifest 注释已诚实化）
- [x] P6 证据与交付报告、最终状态核对（`REPORT-security-1-permission-gate-2026-12-30.md` + `evidence/security-1/00..12`；工作树仅 helix-tentacle 预期改动；只读五仓 clean）
- [ ] Gate：lead 验收 Security-1 并确认 CLI-1 基线 commit（未满足，不启动 CLI-1；本轮停在本地工作树等待验收）