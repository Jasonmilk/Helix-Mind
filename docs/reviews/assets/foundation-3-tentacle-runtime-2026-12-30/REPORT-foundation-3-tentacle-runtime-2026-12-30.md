# Foundation 第 3 单报告：helix-tentacle 主二进制统一 runtime/loader 与显式信任层（2026-12-30）

结论：**完成。** 仅在 `helix-tentacle` worktree 修改并本地提交：分支 `db-agent/tentacle-unified-runtime`，commit `a19a675`（基线 `afc3ebd`，worktree `/Users/jason/Developer/Jasonmilk/.tentacle-unified-runtime`），worktree 干净，未 push、未合并。主二进制现在只有一条受支持的执行 runtime/loader 路径（stdio/http/grpc 共用同一 registry），真实主二进制跑通 `calc`；失败不回落旧 `ProcessTool`；旧外部执行体默认具名拒绝，仅 `--trust-layer <TOOL>` 显式信任层可达。完整 `cargo test --workspace` exit 0，**164 passed / 0 failed / 0 ignored**；已更新 ADR/README/架构卷/安全卷。

计划文件：`/Users/jason/Doubao/chats/2026-12-30/new-chat/PLAN-foundation-3-tentacle-runtime-2026-12-30.md`

## 1. 实现内容

### 1.1 `tentacle-js` 参数注入

- `crates/tentacle-js/Cargo.toml` 增加 `serde_json = "1"`。
- `crates/tentacle-js/src/lib.rs`：
  - `JsTask` 增加 `params_json`；worker 在 QuickJS context 中用 `ctx.json_parse` 解析并 `ctx.globals().set("__tentacle_params__", params)` 注入后再 `eval`。
  - 新增 `pub fn execute_with_params(&self, js_code, manifest, timeout_ms, params: &serde_json::Value)`；原 `execute` / `execute_with_quota` 保持传 `"{}"`，无 runtime feature 分支同步忽略参数。
  - 新增单元测试 `test_js_execute_with_params`。
- 单包测试：`cargo test -p tentacle-js --features runtime` → 15 unit passed + 1 doctest passed，exit 0（该次单包日志在开发阶段验证，最终全 workspace 日志同样包含通过结果）。

### 1.2 统一 `RuntimeLoader` 与路由

新增 `crates/tentacle-tools/src/runtime_loader.rs`（`#[cfg(feature = "runtime")]` 导出，并在 `wasm_tool.rs` 加 `[runtime]` 执行日志）：

| 插件类型 | 默认路径 | 行为 |
|---|---|---|
| `.wasm` | `route=unified-runtime runtime=wasm`，`WasmTool` + `WasmSandbox` | 沙箱缺失/读失败/完整性失败 → `RejectedTool` 具名拒绝（`runtime_unavailable` / `runtime_load_failed` / `integrity_check_failed`），不回落外部进程 |
| 沙箱方言 `.js` | `route=unified-runtime runtime=js-sandbox`，`RuntimeJsTool` + `JsSandbox` | 不含 Node/CommonJS 主机 API 标记；`execute_with_params` 注入参数，把脚本返回的 JSON 字符串解析为 `ToolOutput.data`；执行失败映射为 `runtime_js_sandbox[tool=...]` 具名错误，不回落 |
| legacy Node/CommonJS `.js` 或其它扩展名外部执行体 | 默认 `route=named-reject`，`RejectedTool` | 执行返回 `runtime_rejected[tool=...]`（原因含 `legacy_node_script` / `unsupported_executable_extension` / `integrity_check_failed`），manifest 仍保留发现/索引 |
| 上述 legacy 工具且被 `--trust-layer <TOOL>` 显式列名 | `route=trust-layer`，`TrustedProcessTool`（原 ProcessTool 唯一安放点） | 静态 opt-in，不是 loader 失败后的 fallback；执行日志 `[trust-layer] execute ... route=trust-layer reason=...`；不做权限/沙箱强制 |
| `.wasm` / 沙箱 `.js` 即便列名 | 仍走统一 runtime | 不会被切到信任层，会记入未命中 trust 请求 |

- legacy 分类标记：`require(`、`process.argv`、`process.env`、`process.exit`、`child_process`、`execFileSync`、`execSync`、`spawnSync`、`module.exports`、`__dirname`、`#!/usr/bin/env node`。
- 启动/执行日志标签：`runtime-loader tool=... route=unified-runtime runtime=wasm|js-sandbox` / `route=trust-layer` / `route=named-reject`，`trust-layer 成员 tool=... reason=...`，`[runtime]`、`[trust-layer]`、`[runtime-reject]`。
- 5 个单元测试覆盖：沙箱 JS 带参执行、legacy 默认拒绝与显式信任层、JS 沙箱不可用具名拒绝、WASM 沙箱不可用具名拒绝、分类器区分 Node 主机 API 与沙箱 JS。

### 1.3 主二进制接线

- `crates/tentacle/Cargo.toml` 新增依赖：`tentacle-tools`（`features=["runtime"]`）、`tentacle-js`（`features=["runtime"]`）、`tentacle-wasm`（`features=["runtime"]`）。
- `crates/tentacle/src/main.rs`：
  - `Args` 新增 `#[arg(long = "trust-layer", value_name = "TOOL")] trust_layer: Vec<String>`（可重复，默认空）。
  - 指定 `--plugins-dir` 时创建 `JsSandbox::default()`、尝试 `WasmSandbox::new()`（失败仅告警并置空，让 `.wasm` 走具名拒绝），将 `--trust-layer` 转为 `TrustedProcessEntry`（理由文案注明 operator opt-in 且 SD-03/SD-05 OPEN），调用 `RuntimeLoader::load_all(&mut registry)`。
  - 删除旧 `ProcessTool` 定义与无条件实例化；`run_http` 移除重复 `scan_plugins()`，stdio/http/grpc 共享同一已加载 registry。
- `cargo build -p tentacle` exit 0（仅既有警告：tentacle-core unused import/dead field、tonic build deprecated、grpc dead fn）。

### 1.4 fixtures 迁移

- 迁移为沙箱 JS 方言（IIFE 读取 `globalThis.__tentacle_params__`，返回 `JSON.stringify(...)`，不使用 Node 主机 API）：
  - `fixtures/calc.js`：纯 JS 递归下降算术；整型表达式用 BigInt 精确计算（支持 `^` 与 `**` 右结合、负数幂回退浮点、`123**17` 精确），浮点输出保持原行为；manifest hash `1fdddd7638f5db29e9ea0381e47d2fbfe6eb6139114c52b079375b99a9223bac`。
  - `fixtures/numbers.js`：默认 1..10（sum 55），支持 `params.series`；hash `8ce6bda3f0674b6cc4e5e8c724c8ca323ae717ab8a37efb037a0a2d6f2c5dc0e`。
  - `fixtures/rate.js`：默认 10/10，支持 `params.numerator`/`denominator`；hash `8230222eeabf6f63276146120934ec7f45e2703cd6642e8075fbe3e49354b7f2`。
  - 对应 `calc.manifest.json`、`numbers.manifest.json`、`rate.manifest.json` 更新 integrity hash/description。
- 保持 legacy Node 原样：`weather.js`、`web_search.js`、`scripts/mcp-sdk-bridge/mcp_sdk_proxy.js`（3 个 `fs-mcp.*` manifest 指向它）；默认具名拒绝，manifest 仍可发现/索引（实测扫描 8 个、注册 8 个、跳过 0 个）。
- 手工冒烟（真实 stdio）：`calc` `9**13`→`2541865828329`、`123**17`→`337587917446653715596592958817679803`、`-2**2`→`-4`、`10/2`→`5.0`、`__import__`→`{ok:false,error:"expression not allowed"}`；`numbers` 默认 1..10；`rate` 3/5；`weather`/`fs-mcp` 返回 `runtime_rejected[tool=...]: legacy_node_script...`；启动日志显示 `calc`/`numbers`/`rate` 为 `route=unified-runtime runtime=js-sandbox`，`weather`/`web_search`/`fs-mcp.*` 为 `route=named-reject`。

### 1.5 真实主二进制 e2e 测试

新增 `crates/tentacle/tests/runtime_e2e.rs`（5 个测试，均用真实编译出的 `tentacle` 主二进制、本地回环/临时目录/fixtures，不联网）：

1. `stdio_calc_uses_unified_js_runtime_and_legacy_fixtures_are_named_reject`：stdio 跑 `calc`/`numbers`/`rate` 得正确结果；`weather`/`fs-mcp` 具名拒绝；assert stderr `runtime-loader tool=calc route=unified-runtime runtime=js-sandbox`、`[runtime] execute tool=calc ...`、`runtime-loader tool=weather route=named-reject`、`[runtime-reject] execute tool=weather`，无 `[trust-layer]`。
2. `http_calc_uses_unified_js_runtime_and_index_keeps_all_manifests`：真实 HTTP 模式 GET `/v1/manifest` 保留 `calc` 与 `weather` 索引；POST `calc` `8**15`→`35184372088832`；POST `weather` 返回非 200 且错误含 `runtime_rejected`/`legacy_node_script`；stderr 显示 unified 执行日志、无 trust layer。
3. `grpc_calc_uses_unified_js_runtime_and_manifest_index_is_preserved`：真实 gRPC 模式 `ListManifests` 保留 `calc`/`weather`；`ExecuteTool calc` 得 `35184372088832`；`ExecuteTool weather` 返回 gRPC 错误含 `runtime_rejected`/`legacy_node_script`；stderr 检查同上。
4. `explicit_trust_layer_is_opt_in_only_and_never_a_failure_fallback`：临时目录建 `legacy_trust.sh`（写 canary 文件并输出 `{"trusted":true}`）；无 `--trust-layer` 时具名拒绝、canary 不生成、日志 `route=named-reject` 无 trust 执行；带 `--trust-layer legacy_trust` 才成功、canary 存在、日志含 `runtime-loader tool=legacy_trust route=trust-layer`、`trust-layer 成员 ... reason=`、`[trust-layer] execute ... route=trust-layer`，且不含 `[runtime] execute tool=legacy_trust`。
5. `unified_js_execution_failure_is_named_and_does_not_fall_back_to_process_tool`：临时沙箱 JS 探针（若 `typeof globalThis.process !== 'undefined'` 则 throw，Node 下本会成功）在真实 stdio 返回 `ok:false`、错误含 `runtime_js_sandbox`、不含 `raw_output`；stderr 有 unified 执行日志且无 `[trust-layer] execute tool=probe`。

### 1.6 文档 / ADR

- 新增 `docs/decisions/ADR-0002-unified-plugin-runtime-and-trust-layer.md`（状态 **Draft**，待 lead 验收；记录问题、路由、禁止回落、显式信任层、fixtures 处置、范围/风险/回滚、验证）。
- 更新 `README.md`、`README.zh-CN.md`：新增“Plugin Execution Runtime & Explicit Trust Layer / 插件执行 runtime 与显式信任层（2026-12-30）”章节；纠正旧“主二进制不依赖 tentacle-tools、fixtures 经 node 执行”的 Quick Start 说明与构建注释；当前测试数改为 164。
- 更新 `docs/spec/safety.md`：顶部“当前实现状态（2026-12-30）”块；权限声明小节标“设计目标；SD-03 仍 OPEN，尚未强制”；协程沙箱注记统一 runtime/信任层。
- 更新 `docs/spec/architecture.md`：新增 §3.2.1 主二进制统一执行 runtime/loader；降级策略表改为统一 runtime 具名拒绝、不回落外部进程，并标明权限声明/默认策略 SD-03 OPEN、Critical 共识/调用方认证 SD-05 OPEN。

## 2. 验证读数与原始证据

| 项 | 命令 | 结果 | 原始日志 |
|---|---|---|---|
| 全 workspace 测试 | `PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH CARGO_NET_OFFLINE=true cargo test --workspace` | **exit 0；164 passed / 0 failed / 0 ignored**（基线 153 + 新增 11：runtime_e2e 5 + runtime_loader 5 + tentacle-js 1） | `/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/tentacle_cargo_test_workspace.txt` |
| 真实主二进制 e2e | workspace 内 `tentacle` 集成套件 `runtime_e2e`（5 个） | **5 passed / 0 failed**（已含在全 workspace 结果；此前单跑 `cargo test -p tentacle --test runtime_e2e` 同 5 passed） | 同上 |
| 依赖图/范围/状态 | `cargo tree -p tentacle --depth 1`、反向依赖、`git status`/`diff --stat`/`log`、各只读仓状态 | 主二进制直接依赖 `tentacle-tools` / `tentacle-js` / `tentacle-wasm`；提交后 worktree 干净 @`a19a675`；只读仓均干净 | `/Users/jason/Doubao/chats/2026-12-30/new-chat/evidence/tentacle_scope_deps_status.txt` |
| 提交 | `git commit` | `a19a675 feat(runtime): unify tentacle plugin runtime loader and explicit trust layer (ADR-0002 §1-§7) [large] ...`；19 files changed，1575 insertions，228 deletions | 见上及本报告第 3 节 |

环境说明（真实记录）：worktree 初次运行 `cargo test --workspace` 时，因新 worktree 自动生成的未跟踪 `Cargo.lock` 解析到较新的 `hyper-util 0.1.22`（依赖 `base64 0.23.1`，本机离线缓存没有），在 `CARGO_NET_OFFLINE=true` 下报 `failed to download base64 v0.23.1`（exit 101）。随后把主仓干净基线 `/Users/jason/Developer/Jasonmilk/helix-tentacle/Cargo.lock` 复制到 worktree（该文件被仓库忽略，未提交），使依赖版本回到基线 `hyper-util 0.1.20`/`base64 0.22.1`，离线重跑得到上表 exit 0 / 164 passed（`target` 与依赖均用本地缓存，未联网下载）。`Cargo.lock` 未进入 commit。

## 3. 提交范围与停止线核对

提交 `a19a675`（19 files changed，1575 insertions，228 deletions）：
- 修改：`README.md`、`README.zh-CN.md`、`crates/tentacle-js/Cargo.toml`、`crates/tentacle-js/src/lib.rs`、`crates/tentacle-tools/src/lib.rs`、`crates/tentacle-tools/src/wasm_tool.rs`、`crates/tentacle/Cargo.toml`、`crates/tentacle/src/main.rs`、`docs/spec/architecture.md`、`docs/spec/safety.md`、`fixtures/{calc,numbers,rate}.{js,manifest.json}`。
- 新增：`crates/tentacle-tools/src/runtime_loader.rs`、`crates/tentacle/tests/runtime_e2e.rs`、`docs/decisions/ADR-0002-unified-plugin-runtime-and-trust-layer.md`。
- 提交钩子：首轮因 guarded diff 51 行 > 50 被拒，按提示在提交信息写明 `[large]` 与原因后提交成功；钩子另输出 `anaphase 行预算：FAIL 清单 ⊆ 已登记（空），无新增`。
- 硬边界：
  - 只改 `helix-tentacle`；未改 `Anaphase-Helix`、`Cellrix`、`Tuck`、`helix-mind`。
  - 未实现 SD-03 权限声明强制/默认拒绝策略，未实现 SD-05 Critical 共识/Tuck 调用方认证；未把权限声明写成已强制；ADR/README/safety/architecture 均明确标注 SD-03/SD-05 OPEN，信任层不是沙箱。
  - 未扩默认监听地址/CORS/认证，未改 stdio/http/grpc 契约（`--trust-layer` 为附加 CLI 参数；落盘的 `fs-mcp.*` manifest 原样）。
  - 未 push、未合并回 `rs`；无 live/真实凭据/付费外网调用；测试全部本地 fixtures/回环/临时目录。
  - 未做 `cargo fmt`：该仓基线 `cargo fmt --check` 原本不干净，沿用原格式未做无关格式化。

## 4. 只读基线漂移与未验证项

- **只读基线漂移（如实登记）**：handoff 写 `helix-mind` 干净 HEAD 为 `bd76595`；实际干净 HEAD 为 `421c5ae`，是 `bd76595` 的 clean 后代（中间 `321b30b`、`421c5ae` 两个 docs-only 提交），`git diff --stat bd76595..HEAD` 仅 `foundation-main-path-switchover-acceptance-2026-12-30.md` +12/-1；本单未改 `helix-mind`，该漂移不影响代码/契约/测试。
- 其他只读基线实测干净：`anaphase-helix@41a9877`、`Tuck@b2389ce`、`Cellrix@3148752`、主区 `helix-tentacle@afc3ebd`。
- 未验证项：
  - 未做真实 Anaphase 端到端调用 `tentacle` 的联调（Anaphase 不在本单授权范围）；真实主二进制级覆盖已由 stdio/http/grpc 的 `runtime_e2e` 5 个测试完成。
  - 无真实 `.wasm` fixture 的进程级 e2e；WASM 统一路径/不可用具名拒绝由 `RuntimeLoader` 单测与既有 `WasmTool` 测试覆盖，未构造新 wasm fixture（handoff 未要求）。
  - `fs-mcp.*` 的 `node` + MCP 桥未在 `--trust-layer` 下做真实 MCP 工具调用 e2e；信任层路径用临时 shell 可执行体 canary 验证了 opt-in、日志、canary 副作用与非回落语义。
- 停在本地分支，ADR-0002 保持 `Draft`，等 lead 复核验收/决定是否转 `Active`、合并与 push。