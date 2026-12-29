# 计划：Foundation 第 3 单 · Helix-Tentacle 统一执行 runtime/loader（2026-12-30）

- **依据**：`db-agent-handoff-foundation-3-tentacle-runtime-2026-12-30.md`、SD-03 Step 0 只读取证/Lead 复核、`docs/VISION.md`/`DNA.md`/`RNA.md`
- **基线核对**：`helix-tentacle rs@afc3ebd`（clean）；`anaphase-helix rs@41a9877`、`Tuck rs@b2389ce`、`Cellrix rs@3148752` 只读且 clean；`helix-mind` 实际 HEAD `421c5ae`，为 handoff 所列 `bd76595` 的干净后代（多 2 个 docs commits，`git diff --stat bd76595..HEAD` 仅 acceptance md +12/-1），只读无代码影响——按已核对的基线漂移登记，不改它。
- **交付目录**：`/Users/jason/Doubao/chats/2026-12-30/new-chat`
- **分支/worktree**：`db-agent/tentacle-unified-runtime` @ `/Users/jason/Developer/Jasonmilk/.tentacle-unified-runtime`

## 1. 目标与判据

| # | 目标 | 判据 / 测量命令 | 通过阈值 | 不通过处置 |
|---|---|---|---|---|
| 1 | 主二进制真实接入统一 runtime/loader | `crates/tentacle` 依赖 `tentacle-tools`(runtime)/`tentacle-wasm`/`tentacle-js`；main 用统一 loader 生成 registry；stdio/http/grpc 共用同一 registry 执行 | 主二进制不再有 `ProcessTool` 无条件实例化；三传输执行路径相同 | 重做装配；不得只在库/测试可达 |
| 2 | 真实工具走通统一路径 | 真实 `tentacle` 二进制以 stdio + gRPC（并测 HTTP）对 `--plugins-dir fixtures` 执行 `calc`（如 `9**13` / `8**15`）与 `numbers`/`rate` | stdout/gRPC/HTTP 返回正确结果；stderr/日志含 `route=unified-runtime`、`runtime=js-sandbox` | 修复统一 JS runtime/loader；不得 mock/空壳/ProcessTool |
| 3 | 禁止静默回落 + 显式信任层 | 旧 Node/外部执行体默认具名拒绝；仅 `--trust-layer <tool>` 显式列名才走 `TrustedProcessTool`；负向测试证明统一失败/不支持不调用 ProcessTool | 无任何失败→ProcessTool 分支；拒绝错误含 `runtime_rejected` 与原因；信任层日志/报告可区分；unified 失败测试无旁路成功 | 移除回退；修正分类/注册逻辑 |
| 4 | 旧 fixtures 与既有契约不退化 | 逐项登记 `calc/numbers/rate`（迁移为沙箱 JS 统一路径）、`weather/web_search/fs-mcp.*`（legacy Node，默认具名拒绝，可显式信任层）；现有发现/索引/stdio/http/grpc 测试全绿 | `cargo test --workspace` 全绿且 >= 基线 153 passed；工具名/manifest 发现保持；无静默删工具 | 修复迁移/loader；不删断言 |
| 5 | 文档诚实与 ADR | 新增 ADR/设计说明（统一 runtime/loader + 显式信任层 + CLI `--trust-layer`）；更新 README/README.zh-CN/safety/架构现状 | 明确 SD-03/SD-05 仍 OPEN、权限声明未强制、信任层不是沙箱 | 修正文案；不得写成已实现权限强制 |
| 6 | 范围/停止线 | `git diff --name-only`、`git status --short`；依赖图 `cargo tree -p tentacle`；行预算实测（Tentacle 无既有行预算规则） | 仅 `helix-tentacle/**`；无 live/真实凭据/付费外网；不改默认监听/CORS/认证/共识；不 push/不合并；交付后停下 | 越界立即停止报告 |

## 2. 方案（Now）

1. **统一调度/加载层**（`tentacle-tools` 新增 `runtime_loader.rs`，保留原 `PluginLoader` 库兼容）：
   - `RuntimeLoader` 扫描 manifest 后逐个静态分类并注册：
     - `.wasm` → `WasmTool` + `WasmSandbox`（统一 runtime `wasm`）；沙箱未初始化/读取/校验失败 → `RejectedTool`（具名 `runtime_unavailable`/`runtime_load_failed`），绝不回落进程。
     - `.js` 沙箱方言（无 Node `require`/`process.argv`/`child_process` 等主机 API）→ `RuntimeJsTool` + `JsSandbox`（统一 runtime `js-sandbox`）；沙箱未初始化/执行失败 → 具名错误，不回落。
     - legacy Node/CommonJS `.js` 与其它外部可执行体 → 若名字在显式 `--trust-layer` 列表则 `TrustedProcessTool`（`route=trust-layer`，启动日志列出成员与理由）；否则 `RejectedTool`（`route=named-reject`，错误含 `runtime_rejected` 与原因），仍注册 manifest 以便发现/索引，不静默删除。
   - 信任层只在静态分类为 legacy 时显式启用，接在加载决策前（非 try-loader-then-fallback）。
   - `RuntimeLoader` 返回 `RuntimeLoadReport`（tool、route、detail），main 输出审计日志；各工具执行打 `[runtime]` / `[trust-layer]` / `[runtime-reject]` 日志。
2. **JS 沙箱参数注入与 fixtures 迁移**：
   - `tentacle-js` 增加 `execute_with_params`（通过 QuickJS global 注入 `__tentacle_params__`；原 `execute`/测试保持）。
   - `RuntimeJsTool` 调用带参沙箱，将 JS 返回的 JSON 字符串解析为 `ToolOutput.data`（保持 Anaphase 现有 flat contract：`calc`→`{"ok":true,"result":...}`，`numbers`→`{"series":[...]}`，`rate`→`{"numerator":...,"denominator":...}`）。
   - 迁移 `fixtures/calc.js`（纯沙箱 JS 递归下降算术，无 python3/Node 依赖，含 `^`/`**`，整型表达式用 BigInt 保精确）、`numbers.js`、`rate.js` 为沙箱方言并更新 manifest SHA-256。`weather`/`web_search`/`fs-mcp.*` 保持原样（legacy Node），默认具名拒绝；manifest 仍被索引。
3. **CLI/主二进制**：新增 `--trust-layer <TOOL>`（可重复，默认空）；main 装配 `RuntimeLoader`（Wasm/JS sandbox）一次生成 registry，stdio/http/grpc 共用；删除 main 内旧 `ProcessTool` 定义。HTTP/gRPC 监听面、CORS、Critical 行为不改。
4. **测试**：
   - `tentacle-tools` 单元测试：分类（sandbox JS vs legacy Node vs wasm/unsupported）、沙箱不可用/加载失败→`RejectedTool` 具名拒绝且不实例化信任路径、显式信任层命中。
   - 真实主二进制集成测试（`crates/tentacle/tests/runtime_e2e.rs`，`CARGO_BIN_EXE_tentacle`）：stdio/http/grpc `calc` 正确结果 + 日志含统一路径；fixtures `weather` 默认具名拒绝、无信任路径；临时 legacy shell 工具无 `--trust-layer` 拒绝且 canary 文件不生成、有 `--trust-layer` 才执行且日志区分信任层；统一 JS 沙箱失败回退探针（脚本在 Node 下成功、在 QuickJS 下抛错）返回具名沙箱错误且无 ProcessTool 旁路成功。
   - 既有测试保持；`cargo test --workspace` 原始日志存 `evidence/tentacle_cargo_test_workspace.txt`（基线 153 passed + 新增测试）。
5. **文档/ADR**：
   - 新增 `docs/decisions/ADR-0002-unified-plugin-runtime-and-trust-layer.md`（写明 CLI/加载契约、信任层成员规则、未实现 SD-03/SD-05）。
   - 更新 `README.md`/`README.zh-CN.md`、`docs/spec/safety.md`、`docs/spec/architecture.md` 实际执行路径与信任层；移除/纠正“主二进制不依赖 tentacle-tools、fixtures 全走 node”等旧描述，明确 SD-03/SD-05 OPEN。

## 3. 硬边界与停止线

- 不实现权限声明强制/默认拒绝策略/Critical 共识/Tuck 调用方认证（SD-03/SD-05 策略本体）；若实现中必须裁决这些则停下给选项。
- 禁止任何隐式回退到 ProcessTool/Node；信任层仅显式名单、日志可审计。
- 不碰 live/真实凭据/付费外网；weather/web_search 不做联网成功测试；不改默认 web/remote 暴露面。
- 只改 `helix-tentacle`；一个 worktree/分支；不 push、不合并回 rs；交付后停下等 lead。
- 若基线不符（除已登记 read-only `helix-mind` docs 后代漂移）、离线依赖不可得、或既有测试需改外部仓才能保绿，停下报告。