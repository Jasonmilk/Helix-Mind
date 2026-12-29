# SD-03 第 0 单：Helix-Tentacle 权限声明与执行面只读取证 + 方案选项（2026-12-30）

- **性质**：Step 0 **只读取证 + 方案选项**。本报告不实现、不选型、不改 `SECURITY-DEBTS-callerverify-2026-12-29.md`；**SD-03 仍为 OPEN**。
- **取证对象**：`helix-tentacle rs@afc3ebd`（只读，`git status --short` 运行前后均为空）。
- **报告分支 / worktree**：`helix-mind` 分支 `db-agent/sd03-step0`（从 `rs@e8b46e0` 新建），worktree `/Users/jason/Developer/Jasonmilk/.sd03-step0`；不合并回 `rs`、不 push。
- **证据目录**：`docs/reviews/assets/sd03-tentacle-permissions-baseline-2026-12-30/`（均为 `.txt`；原始命令与输出）。
- **基线核对**：`helix-tentacle rs@afc3ebd`、`helix-mind rs@e8b46e0`、`Tuck rs@b2389ce`、`anaphase-helix rs@325246f`，四仓开工时均干净（`01-baseline-and-git-status.txt`）。

## 一屏摘要

1. **`permissions` 在主二进制里只是声明，没有任何字段被检查。** `Permission` 五个字段全部 `#[serde(default)]`；全仓检索显示 `network`、`execute`、`max_memory_mb`、`max_cpu_time_ms` **没有任何代码消费者**；唯一被读取的是 `filesystem`，且只在 `tentacle-wasm` 库内的 `WasmSandbox::execute_with_quota` 里转成 WASI `preopened_dir`（`manifest.rs:91-104`、`tentacle-wasm/src/lib.rs:246-254`）。`ToolError::PermissionDenied` 只有定义和 Display，没有任何构造点（`error.rs:9,22`）。
2. **`tentacle` 主二进制完全绕过 `PluginLoader` / WASM / JS 沙箱。** 它不依赖 `tentacle-tools` / `tentacle-wasm` / `tentacle-js` / `tentacle-transport-mcp`（`crates/tentacle/Cargo.toml:11-22`）；启动时对扫描注册的每个 manifest，只要 `executable` 路径存在，就一律实例化 `ProcessTool`（`main.rs:88-109`）。`ProcessTool` 对 `.js` 直接 `node <file> ...`，其它文件直接执行该文件（`main.rs:311-332`），**不检查 `execute`/`network`/`filesystem`/资源限制，也没有超时、env/cwd 隔离或降权**。
3. **现状可被现有 fixtures 直接反证：** `calc.js` 调用 `python3`、`weather.js`/`web_search.js` 调用 `curl` 出网，但对应 manifest 根本没有 `permissions` 块（默认 `execute=false`、`network=[]`）；`fs-mcp.*` manifest 声明 `execute:false`、`filesystem:["read"]`，实际通过 `../scripts/mcp-sdk-bridge/mcp_sdk_proxy.js` 启动 node 并再 spawn `ci144.mcp_server` 配置的 MCP 服务器（`fixtures/*.json`、`fixtures/*.js:5-19`、`mcp_sdk_proxy.js:14`）。
4. **其它执行面同样没有统一权限门：** `targeted_scraper` 对请求参数里的任意 URL 直接 `reqwest` GET，不看 `network`、无域名白名单 / 超时 / 重定向策略（`targeted_scraper.rs:51-113`、`tentacle-http/src/lib.rs:19-63`）；WASM 只有文件系统 preopen 隔离，未注入任何 socket/network 能力；JS 只做纯表达式求值且 `_manifest` 参数未使用（`tentacle-js/src/lib.rs:302-327`）；stdio / HTTP / gRPC / MCP 库均无统一 permission gate。
5. **Critical 共识这条相邻控制也不完整（新事实，非 SD-03 原范围）：** 仅有 `NoopConsensus` 一个实现且恒批准（`consensus.rs:66-72`）；`--consensus` 参数解析后未使用（`main.rs:44-46,169`）；HTTP `execute_tool` 有检查而 `execute_stream` 没有（`transport-http/src/lib.rs:132-150,178-217`）；gRPC 与 MCP 完全不检查（`transport-grpc/src/lib.rs:108-203`、`transport-mcp/src/lib.rs:212-223`）。
6. **测试现状：** `cargo test --workspace` **exit 0，153 passed / 0 failed**（与 README 的 153 一致；含 2 个 doc-test）。真正断言权限行为的只有 WASM 文件系统库级测试：有 preopen 可打开、无 preopen 打开失败、预打开不存在目录报错、前缀解析（`tentacle-wasm/src/lib.rs:491-585`）。**没有任何测试断言** `network`/`execute`/`max_memory_mb`/`max_cpu_time_ms` 的拒绝，也没有主二进制或传输层权限拒绝测试。
7. **文档与现实差距：** `docs/spec/safety.md` 的“权限声明→越权拒绝”、“`default_policy=deny_all`”、“`no-native-commands` + nobody/ulimit/chroot”、“三种共识模式”等在代码/TOML 中没有承载（文档键 grep 仅 docs 命中；`04-execution-surface-grep.txt`）；`docs/spec/contract.md:140` 的 `403 Permission Denied` 也没有对应权限拒绝路径；README 的 MCP 行与主二进制不符，README 的 153 测试数与本次实测一致。
8. **SD-03 不能按现状关闭。** 满足关闭判据有两条路：为 `network` / `execute` 补可核强制点 + 拒绝路径 + 测试（选项 A/C），或由 owner 明确裁定边界不依赖 Tentacle 的权限声明（选项 B）。本报告给出 3 个选项和一个明确标注为**提案（非决定）**的建议；需 Accountable 先裁决 §6 的分叉问题。

## 1. 证据表

| 结论 | 关键依据（`helix-tentacle rs@afc3ebd`） | 证据文件 |
|---|---|---|
| `Permission` 五字段与默认值 | `crates/tentacle-core/src/manifest.rs:91-104`；`Manifest.permissions` 字段 `:172-173` | `05-source-readthrough-manifest-registry-loader.txt` |
| 解析/扫描无权限校验 | `manifest.rs:224-227` 仅 `serde_json::from_str`；`registry.rs:253-270` 仅解析+完整性+查重 | `05-...` |
| `network`/`execute`/资源上限零消费者 | `02-grep-permissions-and-execution.txt`；`04-execution-surface-grep.txt`（仅 WASM 读 `filesystem`） | `02`, `04` |
| `PermissionDenied` 从未被构造 | `crates/tentacle-core/src/error.rs:9,22`；全仓 grep 仅这两行 | `04`, `09` |
| 主二进制全部走 `ProcessTool` | `crates/tentacle/src/main.rs:88-109,285-357`；依赖清单 `crates/tentacle/Cargo.toml:11-22` 无 tools/wasm/js/mcp | `06`, `04` |
| `ProcessTool` 无权限/隔离/超时 | `main.rs:311-332`（`Command::new("node")` / `Command::new(&executable_path)` 直接 `.output()`） | `06` |
| 插件加载器也不校验权限 | `crates/tentacle-tools/src/loader.rs:78-105,108-188` 仅扫描、完整性、按扩展名建 `WasmTool`/`JsTool` | `05` |
| 注册/完整性不构成权限或真实性 | `registry.rs:214-283`；`manifest.rs:257-271`（SHA-256 只比对 manifest 自声明 hash） | `05` |
| `targeted_scraper` 任意 URL 出网 | `crates/tentacle-tools/src/targeted_scraper.rs:51-113`；`crates/tentacle-http/src/lib.rs:19-63`（仅加标签头，无域名校验） | `05b`, `04` |
| WASM 文件系统 preopen 强制 | `crates/tentacle-wasm/src/lib.rs:69-98,239-256`；正反测试 `:491-559` | `07` |
| WASM/JS 其它能力边界 | WASM WASI builder 无 socket/network 注入（`:239-256`）；JS `_manifest` 未使用（`tentacle-js/src/lib.rs:302-327`） | `07` |
| 资源限制未从 permission 接线 | `02` grep；`resource.rs:21-53`；`WasmTool`/`JsTool` 只传 `timeout_ms`；`wasm/js` 仅调用 `check_output` | `07`, `04` |
| 传输层无统一权限门；Critical 检查有缺口 | `transport-http/src/lib.rs:107-217`；`transport-grpc/src/lib.rs:108-203`；`transport-mcp/src/lib.rs:155-224`；`consensus.rs:66-72`；`main.rs:44-46,169` | `06`, `09` |
| fixtures 与声明矛盾 | `fixtures/calc.manifest.json` 无 permissions，`calc.js:6,17` 调 python；`weather.manifest.json`/`web_search.manifest.json` 无 permissions，JS 调 `curl`；`fs-mcp.read_text_file.manifest.json:9,39-44,62-65` 声明与 `mcp_sdk_proxy.js:14` | `05b`, `08` |
| 文档超出实现 | `docs/spec/safety.md:9-18,38-41,53-74`；`contract.md:110,140`；`architecture.md:69-95`；README `:18,46,57,101-115`；`04` grep 无承载 | `08`, `04` |
| 测试基线 | `03-cargo-test-workspace.txt`：`cargo test --workspace` exit 0，153 passed | `03`, `09` |

> 注：`targeted_scraper`、`tentacle-http` 与 fixture JS 的原始摘录见 `05b-source-readthrough-scraper-http-fixtures.txt`；`04-execution-surface-grep.txt` 含原语级 grep 命中。

## 2. 权限声明语义核查

### 2.1 字段现状

| 字段 | 结构 / 默认 | 代码中实际消费者 | 文档语义（仅文档） | 实际行为 |
|---|---|---|---|---|
| `network: Vec<String>` | `manifest.rs:94-95`，默认 `[]` | **无**（全仓 grep 仅 schema 定义） | `safety.md:29` 示例 `["outbound"]`；`:70-72` 有 `default_policy=deny_all`、`allowed_network_domains`（无代码） | 不解析格式、不校验、不拒绝；`targeted_scraper` 与 `ProcessTool` 均忽略 |
| `filesystem: Vec<String>` | `manifest.rs:96-97`，默认 `[]` | 仅 `tentacle-wasm/src/lib.rs:247`（WASM 库） | `safety.md:30` / `architecture.md:73`：`read:/path`、`write:/path`、`rw:/path` | WASM：无条目=无 preopen（拒绝访问）；`write:`/`rw:` 给 `DirPerms::READ\|MUTATE` + `FilePerms::READ\|WRITE`，`read:`/裸路径只读（`:69-98`）。其它路径无消费者 |
| `execute: bool` | `manifest.rs:98-99`，默认 `false` | **无** | `safety.md:31,41`：命令默认编译期禁用（`no-native-commands`），启用需 `nobody+ulimit+chroot`（均无代码/feature） | `ProcessTool` 无条件执行 `.js`（node）或可执行文件；主二进制无 `no-native-commands` feature |
| `max_memory_mb: Option<u32>` | `manifest.rs:101`，默认 `None` | **无** | `safety.md:32` 示例 `50` | 不映射到 `ResourceQuota`；`ResourceQuota::default` 内存 50MiB 是独立默认值，非 manifest 指定 |
| `max_cpu_time_ms: Option<u32>` | `manifest.rs:103`，默认 `None` | **无** | `safety.md:33` 示例 `30000` | 不映射；`ResourceQuota::default` CPU 5000ms 未接入沙箱执行循环（见 `07`/§8） |

### 2.2 解析、默认值与拒绝逻辑

- `parse_manifest` 就是 `serde_json::from_str`（`manifest.rs:224-227`）；`Permission` 没有 `deny_unknown_fields`、没有格式/路径/域名校验、没有“不支持的权限就拒绝”的逻辑。`scan_plugins` 只做 JSON 解析 → `verify_file_integrity` → 查重（`registry.rs:253-279`）。
- 缺省语义：`#[serde(default)]` 使缺省 manifest 得到空权限/`execute=false`。但除 WASM 文件系统“无 preopen 即不可访问”外，**没有任何路径因 `network=[]` 或 `execute=false` 而拒绝执行**；因此缺省不是系统级默认拒绝，只是字段默认值。
- 文档键 `default_policy`、`allowed_network_domains`、`allow_file_write`、`require_consensus_for` 在 `Cargo.toml`/`crates/**/*.rs` 中零命中（`04`）；`docs/spec/safety.md:67-74` 的 TOML 配置没有加载器、没有策略引擎结构体。
- `requires_external_signer` / `allowed_signing_domains` 等字段同样只出现在 `Manifest` 结构，不在本次 SD-03 重点；本单未逐一审计其消费者（见 §8）。
- **信任模型注意**：`verify_file_integrity` 比对的 hash 来自同一个 manifest（`manifest.rs:257-271`），没有 manifest 签名或受信目录机制；它只防“executable 与声明 hash 不一致”，**不防恶意 manifest**。即使后续执行 `permissions`，插件仍可自行声明 `execute:true` / 任意 `network`；除非引入外部策略/信任根，权限声明只能约束“越出自己声明的工具”，不能约束“故意声明全部权限的恶意工具”。这是选项设计的关键前提。

### 2.3 `security_level` 与 `permissions` 的关系

`security_level`（`Normal`/`Critical`）是独立字段（`manifest.rs:10-15,171`），与 `permissions` 无自动推导关系。Critical 检查只出现在 stdio（`main.rs:208-224`）和 HTTP `execute_tool`（`transport-http/src/lib.rs:132-150`）；且默认 `NoopConsensus` 恒批准、`--consensus` 未使用，所以**当前 Critical 也不构成有效拒绝路径**（详见 §3）。

## 3. 执行面矩阵

可达性说明：“主二进制”指 `crates/tentacle` 产出的 `tentacle` 二进制（stdio/http/grpc）；“库路径”指其它 crate 作为依赖时可由宿主代码手动组装的路径。

| # | 执行路径 / 入口 | 可达性 | 出网 | 启动进程 | 读写文件 | 对 manifest `permissions` 的实际行为 | 依据 |
|---|---|---|---|---|---|---|---|
| 1 | `ProcessTool`（`--plugins-dir` 扫描出的所有 manifest；stdio/http/grpc 最终都走它） | **主二进制唯一插件执行方式**（`:88-109`） | **不受限**（子进程继承 OS 网络能力；fixtures 用 `curl`） | **不受限**：`.js` → `node`，其它扩展名直接 exec；`execute:false` 也照常执行 | **不受限**：以 Tentacle 进程 OS 用户权限读写任意文件；无 cwd/chroot | **五个字段全部不检查**；无超时、无 ulimit/rlimit、无 env 清理、无降权、无输出上限；`ci144` sidecar 被读入并传给 node（`:318-325`） | `main.rs:88-109,285-357`；`06` |
| 2 | MCP SDK 桥（`scripts/mcp-sdk-bridge/mcp_sdk_proxy.js`，由路径 1 的 `.js` 分支启动） | 主二进制可达（只要 manifest 的 `executable` 指向 `.js`，如 `fs-mcp.*`） | 子 MCP server 可达任意网络（继承 env） | **不受限**：按 `ci144.mcp_server.command/args` spawn 子进程，`env: {...process.env}` | 子 server 的 allowed root 由 `ci144.mcp_server.args` 决定，不受 manifest `filesystem` 约束 | 同样不读权限；`fs-mcp` manifest 的 `execute:false`/`filesystem:["read"]` 被忽略 | `fixtures/fs-mcp.read_text_file.manifest.json:9,39-44,62-65`；`mcp_sdk_proxy.js:9-18`；`05b`, `08` |
| 3 | `targeted_scraper`（`tentacle-tools` `scraper` feature；内置 `Tool`） | **库路径**（主二进制不依赖 `tentacle-tools`；未注册进主二进制） | **不受限**：从 `params.urls` 取任意 URL，`reqwest::Client::new()` 直接 `.get(url).send()`；无域名 allowlist、无超时/redirect 策略/大小限制 | 不启动进程 | 不直接读写文件 | `manifest` 只用于 `name()/manifest()`；`execute` 不检查 `network` 或 `filesystem`；测试 manifest 也是默认权限 | `targeted_scraper.rs:51-113,179-190`；`tentacle-http/src/lib.rs:19-63`；`05b`, `04` |
| 4 | WASM 沙箱（`tentacle-wasm` + `WasmTool` / `PluginLoader`） | **库路径 / 测试路径**；主二进制未链接 `tentacle-tools`/`tentacle-wasm` | 未注入 socket/network 能力（WASI builder 只有 stdin/stdout/stderr + preopen dir，`:239-256`） | 无进程能力（linker 仅 `wasi_snapshot_preview1`；`execute` 只调用导出 `call`） | **有界**：按 `manifest.permissions.filesystem` 逐条 `preopened_dir`；无条目时 `path_open` 失败（测试 `:520-542`） | `filesystem` 生效（格式见 §2.1）；`network`/`execute` 不读；`max_memory_mb`/`max_cpu_time_ms` 不读；`timeout_ms` 生效（epoch_deadline，`:202-214,261-269`） | `tentacle-wasm/src/lib.rs:69-98,181-315,491-585`；`07` |
| 5 | JS 沙箱（`tentacle-js` + `JsTool` / `PluginLoader`） | **库路径 / 测试路径**；主二进制未链接 | 无宿主网络 API；rquickjs `Context::full` 无 require/import/fs 绑定（测试断言 `require` 报错、`readFile` undefined） | 仅 worker 线程（宿主运行时实现，非工具可调用进程） | 无宿主文件 API；纯表达式求值 | `execute(js_code, _manifest, ...)` 的 `_manifest` 未使用（注释“预留权限配置”）；所有权限字段不读；`timeout_ms` 生效；内存限制来自沙箱构造配置，不来自 manifest | `tentacle-js/src/lib.rs:15-22,284-385,435-492`；`07` |
| 6 | `ToolRegistry` / `PluginLoader`（扫描与加载层） | 库路径；主二进制调用 `ToolRegistry::scan_plugins` 后为每个 manifest 注册 `ProcessTool` | 不适用（不执行） | 不适用 | 宿主读 manifest/executable；`verify_file_integrity` 读取执行体 | 注册/加载均**不做权限校验或拒绝**；`PluginLoader` 仅完整性校验 + 按扩展名建 `WasmTool`/`JsTool`；`register_manifest` 只查重 | `registry.rs:64-70,214-283,295-297`；`loader.rs:78-188`；`05` |
| 7 | 传输层分发（stdio / HTTP / gRPC / MCP 库） | 主二进制：stdio/http/grpc；MCP 库未接入主二进制（`crates/tentacle/Cargo.toml:11-22`） | 传输层本身监听 `0.0.0.0`（http/grpc，`main.rs:130,263`），无认证；CORS permissive（`transport-http/src/lib.rs:74`） | 不直接启动；回调路径 1 或 library tool | 不直接读写 | **无统一权限门**；参数直接构造 `ExecutionRequest` 后调 `tool.execute`。Critical 仅 stdio 与 HTTP `execute_tool` 检查（均 Noop 恒批准）；HTTP `execute_stream`、gRPC、MCP 库无 Critical 检查；所有路径无 permission 检查 | `main.rs:165-246`；`transport-http:107-217`；`transport-grpc:108-203`；`transport-mcp:155-224`；`consensus.rs:66-72`；`06` |
| 8 | `PluginWatcher`（`hot-reload` 可选 feature） | 库路径；主二进制未启用/未使用（`04` grep 仅定义与测试） | 不适用 | 不适用 | 监听目录并读 manifest（`:137-141`） | 新增/修改 manifest 直接 `update_manifest`/`register_manifest`，不做完整性校验或权限校验；只更新 Manifest 不实例化工具 | `plugin_watcher.rs:90-106,136-141`；`05` |
| 9 | 测试 / benchmark helper / 构建脚本 | 非产品执行面 | `transport_integration` 与 benchmark 用 `reqwest` 访问本地测试 server；grpc `build.rs` 编译期 tonic_build | 测试 `tokio::spawn` 仅测试 server | 测试临时目录写文件；`loader` 测试写 fixtures | 不属于工具调用路径；`benchmarks/src/lib.rs:42` 的 `permissions: Default::default()` 只是 mock manifest 构造；**不计入执行面强制点** | `04` grep；`03` 日志 |

**补充说明：**

- **主二进制为什么绕过了 WASM/JS**：`crates/tentacle/Cargo.toml:11-22` 没有 `tentacle-tools`、`tentacle-wasm`、`tentacle-js`、`tentacle-transport-mcp`；`tentacle-transport-http` 仅在 `[dev-dependencies]` 引用了 tools/wasm/js（`crates/tentacle-transport-http/Cargo.toml:18-22`），不会进入主二进制正常依赖图。因此 `README.md:101-114` 自述“main binary does NOT depend on tentacle-tools，fixtures 用 node 执行”与代码一致，但也意味着**发布二进制上所有 manifest 权限声明都是零强制**。
- `targeted_scraper` 与 `forager` 都是库内工具：`forager.rs` 无 `std::fs`/`Command`/`reqwest`/socket 原语（`04`），纯计算；`targeted_scraper` 是库内唯一有直接出网原语的工具。
- **executable 路径**：`verify_file_integrity` 与 `ProcessTool` 都直接 `plugin_dir.join(manifest.executable)`，没有路径约束/规范化；`fs-mcp.*.manifest.json:9` 已经在用 `../scripts/...` 指向插件目录外，`scan_plugins` 接受（只校验 hash）。这使“插件目录”不是安全边界。
- **无统一拒绝路径**：`ToolError::PermissionDenied` 从未被构造；HTTP 执行错误映射为 500（`transport-http/src/lib.rs:168-174`），gRPC `Status::internal`（`transport-grpc/src/lib.rs:150-153`），与 `contract.md:140` 声明的 `403 Permission Denied` 不一致。唯一已有的 403 是 Critical 共识拒绝（`transport-http/src/lib.rs:138`），而共识默认为 Noop。

## 4. 测试与文档现状

### 4.1 本次测试读数

- 命令：`cargo test --workspace`（`CARGO_NET_OFFLINE=true`，`PATH=/opt/homebrew/Cellar/rustup/1.29.4/bin:$PATH`），工作目录 `/Users/jason/Developer/Jasonmilk/helix-tentacle`，HEAD `afc3ebd`。
- 结果：**exit code 0**，**153 passed / 0 failed**（日志见 `03-cargo-test-workspace.txt`；各 suite：core 52、http 6、integration-tests 11、js 14、tools 21、grpc 8、transport-http unit 6、transport-http integration 7、mcp 17、wasm 9、doc-test 2；main/benchmarks 0）。运行前后 `git status --short` 为空；无 tracked 改动。
- 注意：该 workspace 运行中 wasm 9 / js 14 的 runtime 测试确实执行（日志可见 `test_wasm_wasi_file_read_with_permission`、`test_js_no_require_api` 等），因为 workspace dev-dependency feature 统一启用了 runtime；未单独运行 `cargo test -p tentacle-wasm --features runtime` 等组合（见 §8）。

### 4.2 哪些测试真正断言“越权被拒绝”

- **仅 WASM 库级文件系统**：
  - `test_wasm_wasi_file_read_with_permission`（`tentacle-wasm/src/lib.rs:491-517`）：声明 `read:<temp_dir>` 后 `path_open` 返回 errno 0。
  - `test_wasm_wasi_file_read_without_permission`（`:520-542`）：`Manifest::default()` 无 preopen，`path_open` 返回非 0。
  - `test_wasm_wasi_preopen_nonexistent_dir`（`:545-559`）：`read:/nonexistent/...` 返回 `PreopenDir` 错误（配置失败拒绝，不是资源访问拦截）。
  - `test_wasm_parse_filesystem_perm`（`:562-585`）：只测 `read:`/`write:`/`rw:`/裸路径解析权限位。
- 这些测试覆盖的是 `WasmSandbox` 库的 WASI 文件系统，不是 `tentacle` 二进制路径，也不覆盖 `network`/`execute`/资源上限。

### 4.3 只测功能、不测权限的测试

- JS：`test_js_timeout_infinite_loop`、`test_js_memory_limit`（1MB 构造沙箱，不是 `max_memory_mb`）、`test_js_no_require_api`、`test_js_no_file_api`、并发/复用等（`tentacle-js/src/lib.rs:410-563`）；全部使用 `Manifest::default()`，不因权限声明改变行为。
- WASM：超时、复用、stdout 捕获、缺入口、`call` 返回 42 等（`tentacle-wasm/src/lib.rs:433-488`）。
- 传输/工具：HTTP/gRPC/MCP 的索引/执行/未找到/参数校验/跨传输一致性；`targeted_scraper` 只测空 URL 报错与名称/manifest，没有发起过真实 HTTP 成功路径；`PluginLoader` 只测 JS 表达式加载；`transport-http` integration 测 WASM/JS 成功执行与流式执行，不测权限拒绝。

### 4.4 无覆盖的权限 / 拒绝场景

- `permissions.network`：无任何解析、白名单、拒绝测试（`targeted_scraper`、ProcessTool 均无）。
- `permissions.execute`：无任何测试；`ProcessTool` 主二进制也无测试（`crates/tentacle/src/main.rs` 零 `#[test]`）。
- `max_memory_mb` / `max_cpu_time_ms`：无消费者、无测试。
- `ToolError::PermissionDenied`：构造点 0、断言 0（`09-test-coverage-grep.txt`）。
- `default_policy`/`allow_file_write` 策略引擎：无代码、无测试。
- Critical 共识拒绝：`with_consensus` 无调用方、无自定义 `ConsensusHook` 测试；HTTP `execute_stream`、gRPC、MCP 库无检查。
- 传输层统一权限门：无。

### 4.5 文档 / 示例与实现差距

| 文档声明 | 代码事实 | 差距性质 |
|---|---|---|
| `safety.md:12` “Manifest `permissions` 越权拒绝（工具级）” | 仅 WASM 库 `filesystem` preopen；主二进制全字段不读；`PermissionDenied` 未构造 | 夸大，且未覆盖主执行面 |
| `safety.md:38-41` 命令默认 `no-native-commands`、`nobody+ulimit+chroot` | Cargo/TOML/Rust 无 `no-native-commands`；`ProcessTool` 直接以启动用户执行、无 ulimit/chroot | 无实现 |
| `safety.md:53-65` Standalone/Helix/MCP 三种共识模式；Helix 不可达 503；Standalone 终端确认 | 只有 `NoopConsensus` 恒批准；无 interactive/Helix/MCP 实现；`main.rs:44-46` 的 `--consensus` 参数未使用 | 无实现（与 SD-03 相邻） |
| `safety.md:67-74` 安全策略引擎 `default_policy=deny_all`、`allowed_network_domains`、`allow_file_write`、`require_consensus_for` | 只在 docs；`Cargo.toml`/`crates/**/*.rs` 零命中（`04`） | 无实现 |
| `contract.md:110` CAPABILITY-13 以 `security_level` + `permissions` 决定 HITL | 结构可序列化/反序列化，但无消费前置门；主二进制只读 `SecurityLevel` 且 Noop 恒批准 | 仅字段占位 |
| `contract.md:140` `403 Permission Denied` | 无权限拒绝路径；HTTP 执行错误统一 500；403 仅用于共识拒绝 | 无实现 |
| `architecture.md:69-95` WASM 文件系统按 permissions、策略缺失默认 `deny_all`、共识不可达 503 | WASM 文件系统部分为真（库路径）；安全策略/共识部分无代码 | 部分夸大 |
| README `:57` “WASM sandbox ✅” / `:46` “MCP ✅（stdio/HTTP/SSE）” | 主二进制不链接 wasm/js/tools，全部走 ProcessTool；MCP crate 只在库中实现 stdio，未接入主二进制，无 HTTP/SSE MCP | 平台/库有、主二进制无 |
| `README.md:25,37` “153 tests” | 本次 `cargo test --workspace` 实测 153 passed | **一致** |
| Fixtures 示例 manifest | `calc`/`weather`/`web_search` 无 `permissions`（默认禁止 execute/network）却调用 python/curl；`fs-mcp.*` 声明 `execute:false`、`filesystem:["read"]` 却通过 node 启动 MCP server；`fs-mcp` executable 为 `../scripts/...` | 示例与声明语义直接冲突 |

## 5. 选项

### 5.1 选项 A：全路径强制执行 + 默认拒绝（硬保证）

**改哪些层**

1. `tentacle-core` 增加单一权限校验模块/策略门（manifest 解析校验 + 执行前检查），默认拒绝无声明能力；所有传输层、`ToolRegistry`/`PluginLoader`、内置工具入口统一调用，返回 `ToolError::PermissionDenied`（传输层映射为 403/`PERMISSION_DENIED`）。
2. 主二进制不再无条件用 `ProcessTool`：将插件加载收敛到 `PluginLoader`/WASM/JS 沙箱（需要给 `tentacle` 增加依赖/feature），或对保留的 `ProcessTool` 引入 OS 级隔离（macOS sandbox / Linux namespace 或外部沙箱 runner）、独立用户/`ulimit`/超时/环境清理；`execute:false` 拒绝启动任何进程（含 node/python/curl 子进程及 MCP bridge 的二次 spawn）。
3. 网络：为 `IdentityHttpClient` 增加由 manifest `network` 派生的域名/URL 策略（合法 host、精确/子域规则、端口/协议、重定向目标复检或禁止跨 host、DNS/私网策略），`targeted_scraper` 必须携带权限上下文；WASM/JS 若声明 `network` 非空则因无能力而拒绝注册（或明确定义为不支持）。`ProcessTool` 的网络必须由 OS 隔离强制，否则禁止。
4. 文件系统：WASM preopen 保持允许列表语义，补路径规范化/语法校验（拒绝非法前缀、相对路径/越界按裁决）；非沙箱路径若声明 `filesystem` 非空而无法强制则拒绝注册/执行；JS 无宿主 fs，声明非空应拒绝或明示无效果（需裁决）。
5. 资源限制：把 `max_memory_mb`/`max_cpu_time_ms` 映射到 `ResourceQuota` 并在 WASM（`Store::limiter` 等）与 JS（每任务/沙箱内存限制）真正挂接；无法强制的项拒绝非空声明；`ProcessTool` 走 rlimit/timeout/kill。
6. 同步修正文档/契约（safety/architecture/contract/README/fixtures），并决定 Critical 共识是否同单修复（见 §6）。

**行为变化 / 兼容性**：默认拒绝会成为破坏性变化：现有 `calc.js`/`weather.js`/`web_search.js`/`fs-mcp.*` 及任何无 `permissions` 的插件将不能执行或不能出网/起进程，必须迁移 manifest 或 pin 旧行为；调用方需处理新的拒绝错误。无 wire schema 破坏（仍 JSON manifest），但需定义并发布权限字符串语法；可能需要新依赖（URL 解析、OS 沙箱封装/命令）和新策略配置。

**测试 / 拒绝路径要求**：每一路径（ProcessTool、bridge、targeted_scraper、WASM、JS、各 transport 含流式）都要有正反测试：空/缺省权限拒绝、`execute:false` 拒绝且无进程副作用（canary 进程/文件未创建）、非白名单域名/重定向拒绝、未声明 fs 路径拒绝、非法/不支持权限声明拒注册、允许情形成功；HTTP/gRPC/MCP/stdio 的错误码和 `PermissionDenied` 断言。工作量/风险：**L/XL**，主要风险在 `ProcessTool` 的跨平台 OS 隔离与大量迁移，且 manifest 自声明权限对恶意 manifest 仍非强认证。

### 5.2 选项 B：明确裁定边界：`permissions` 降为声明性元数据（advisory-only，不改运行时）

**改哪些层**

- 文档与契约：修订 `docs/spec/safety.md`、`architecture.md`、`contract.md`、`README.md`/`README.zh-CN.md`、`manifest.rs` 注释；明确 `permissions` 仅作为编排层/HITL/生态（CAPABILITY-13）的声明性提示，**Tentacle 不以此做执行门**；明确删除或标注未实现项（`default_policy`、`no-native-commands`、三种共识模式、「越权拒绝」表述、contract 403）。
- 可在 schema/文档中显式标 `enforcement: advisory` 或保持向后兼容的注释；不修改运行时；可选增加文档一致性检查防旧承诺回流。
- 由 Accountable 在 SD-03 总账/关闭记录中明确“边界不依赖 Tentacle 的权限声明”，并明确实际边界由谁承担（Anaphase/Tuck/CallerVerify/OS/受信插件目录/部署者）。

**行为变化 / 兼容性**：运行时行为零变化，全部现有 manifest/fixtures/插件继续工作；无新依赖、无新协议。代价是实际风险不变：`ProcessTool` 仍以宿主用户全权执行、`targeted_scraper` 仍可访问任意 URL；调用方不得再把 `permissions` 当安全控制。工作量 **S**（文档/契约/裁决记录），风险是“文档诚实但控制缺失”需要生态层接受，且任何外部文档/提案仍误用权限声明都会重新引入风险。

**测试 / 拒绝路径要求**：无需新增权限拒绝路径（不声称强制）；可加静态文档/契约测试或检查；需在验收中核对文档不再出现“越权拒绝/默认 deny_all/403 Permission Denied”等无承载承诺。按 SD-03 关闭判据，走第二条“owner 明确裁定边界不依赖 Tentacle 的权限声明”才能关闭。

### 5.3 选项 C：分阶段收敛执行面（默认可核拒绝 + 显式信任层）

**改哪些层（分阶段）**

- **Phase 1（核心/执行面）**：`tentacle-core` 增加统一前置权限门与 manifest 校验（默认无权限；非法/不支持的能力声明拒绝注册；`ToolError::PermissionDenied` 真正成为拒绝路径）；stdio/HTTP（含 `execute_stream`）/gRPC/MCP 库全部接入同一门；主二进制默认拒绝 `ProcessTool`（或要求显式 `--allow-unsandboxed-process` 且 manifest `execute:true` 才允许），对 `.wasm`/沙箱支持的 `.js` 走 `PluginLoader` 或明确不在主二进制支持并报错；修正或明确 Critical 共识缺口。
- **Phase 2（可核能力）**：`targeted_scraper`/`IdentityHttpClient` 接入 `permissions.network` 域名白名单（规范化 host、拒绝未声明、重定向复检/禁止跨 host、请求超时与响应大小上限）；WASM `filesystem` 语法校验 + 路径规范化 + 拒绝测试；JS/无宿主能力路径对非空 `network`/`filesystem`/`execute:true` 声明在加载时报错（而不是假装支持）；`ProcessTool` 保留为**显式信任层**（operator opt-in，不受 Tentacle 细粒度权限保护，文档明确不得当作沙箱）。
- **Phase 3（资源与收口）**：将 `max_memory_mb`/`max_cpu_time_ms` 接入 `ResourceQuota` 与沙箱真实执行钩子；无法接入前对非空声明拒绝或明确标为 advisory（由裁决）；同步文档/契约/fixtures 迁移。

**行为变化 / 兼容性**：默认可核路径拒绝无权限执行、无权限网络、未声明文件系统；旧的 `.js`/外部进程插件需显式 opt-in 或迁移到 WASM/JS 沙箱；`targeted_scraper` 需声明域名；JSON manifest 结构不需改协议，但需发布权限语法；中等迁移成本。**Phase 1 若保留 `--allow-unsandboxed-process` 信任层，SD-03 关闭需 Accountable 同时明确该层边界不依赖 Tentacle 权限声明；否则只能做到“受支持路径强制”，不能被表述为全插件强制。**

**测试 / 拒绝路径要求**：Phase 1 每 transport + 流式 + loader 的 `PermissionDenied` 测试与主二进制集成测试；Phase 2 的 network/fs 正反例、重定向/未声明/畸形声明测试、canary 无副作用断言；Phase 3 资源超限测试。工作量 **M-L**（Phase 1+2 可独立成单，Phase 3 另单）；新增依赖可能仅需域名/URL 解析（`url`/`reqwest` 已间接使用但需显式依赖与策略模块），不需要新协议；风险低于 A，但需清楚区分“受支持沙箱路径”和“显式信任层”。

### 5.4 选项对比速览

| 维度 | A 全路径强制 | B 声明降级/边界裁定 | C 分阶段收敛 |
|---|---|---|---|
| 运行时行为 | 全面默认拒绝；现有插件大量需迁移 | 零变化 | 受支持路径默认拒绝；ProcessTool 需显式 opt-in |
| 是否满足 SD-03 关闭判据 | 是（强制点+拒绝+测试） | 仅通过“owner 明确裁定边界不依赖声明” | 受支持路径满足强制点；若保留 opt-in 信任层，需 owner 同时裁定该层边界 |
| 兼容性影响 | 高 | 无 | 中高 |
| 工作量 / 风险 | L/XL；OS 隔离复杂 | S；实际风险不变 | M-L；需处理两层语义与迁移 |
| 新依赖 / 协议 | 可能有 OS 沙箱/URL 等新依赖；无新协议 | 无 | 少量 URL/策略依赖；无新协议 |
| 测试/拒绝路径 | 全路径正反例 | 文档核对，无拒绝测试 | 分阶段正反例 + 迁移/opt-in 测试 |

## 6. 需 Accountable 裁决的问题

1. **边界分叉（决定 SD-03 走哪条关闭判据）**：Tentacle 的 `permissions` 是否必须是“安全控制”（强制执行），还是仅为编排/生态元数据而真实边界由调用方/OS/Tuck/CallerVerify 承担？请明确是否接受选项 B 的第二条关闭路径。
2. **`execute` 语义**：是否仅表示允许子进程？`execute:false` 是否必须拒绝 `ProcessTool`（含 `.js`→node、`.py`/任意可执行文件、MCP bridge 二次 spawn）？主二进制是否允许保留“显式 operator opt-in 的不受沙箱保护插件”，以及该层是否被排除在 Tentacle 权限保证之外。
3. **`network` 语义**：`network` 条目合法格式（域名、主机、URL、`outbound`？子域/通配符/端口/协议）；空数组或缺失是否等于拒绝全部；`targeted_scraper` 是否只做域名 allowlist；重定向/DNS/私网 IP/HTTPS 终止怎么处理；`ProcessTool` 子进程网络无法由 Tentacle 细粒度拦截时，是禁止还是划入信任层。
4. **`filesystem` 语义**：WASM 现有 `read:/write:/rw:/裸路径(只读)` 是否就是正式契约；相对路径、`..`、符号链接、根目录、不存在的目录、读写权限边界；非 WASM 插件声明 `filesystem` 非空时是拒绝加载还是忽略；JS 声明非空时是否报错。
5. **资源限制**：`max_memory_mb`/`max_cpu_time_ms` 是否必须强制；与 `timeout_ms`、`ResourceQuota` 默认值谁优先；本轮不实现时是拒绝非空声明还是明确降为 advisory。
6. **旧 manifest / fixtures 兼容**：`calc`/`weather`/`web_search` 缺 `permissions`、`fs-mcp` 声明 `execute:false`/`filesystem:["read"]` 且 executable 在插件目录外（`../scripts/...`）如何迁移；是否接受 default-deny 的破坏性升级并提供显式 legacy/opt-in 开关；插件目录路径是否必须限制在目录内。
7. **信任模型与恶意插件**：是否明确 Tentacle 只防“工具越出自己声明的权限”，不防“恶意 manifest 自行声明全部权限”；是否要求 manifest 签名/受信目录/外部策略；若不要求，需要 Accountable 接受该残余风险。
8. **Critical 共识与传输缺口是否并入 SD-03**：`--consensus` 未使用、默认 Noop 恒批准、HTTP `execute_stream`/gRPC/MCP 无检查，是否随本次权限改造一并修复（同单）还是另立债务；若另立，是否接受当前 Critical 不构成拒绝路径。
9. **主二进制沙箱收敛**：是否要求主二进制接入 `PluginLoader`/WASM/JS（增加依赖/编译体积并可能改变 `.js` 插件语义），还是保留 `ProcessTool` 并采用 OS 级隔离/显式信任层；这决定 A vs C 的可行边界。

## 7. 提案（非决定）

**提案（仅建议，待 Accountable 裁决）：优先采用选项 C 的分阶段路线，Phase 1 先做“统一权限门 + 主二进制默认拒绝 `ProcessTool` + 所有传输层拒绝路径 + 文档诚实化”，Phase 2 做 `targeted_scraper` 网络白名单与 WASM 文件系统硬化，Phase 3 再处理资源限制。若 Accountable 裁定 Tentacle 权限只是 advisory 且生态不依赖它，则 Option B 也可接受；若要求对全部插件（包括外部进程/MCP bridge）提供无例外的网络/执行强制，则只有 Option A 的 OS 隔离路线能成立。**

**理由**：

- 先用单一权限门消除“字段零消费者、零拒绝、零测试”的根因，满足 SD-03“可核强制点 + 拒绝路径 + 测试”的最小闭环；不需要一次性重写 OS 沙箱即可让 `execute`（主二进制默认拒绝）和 `network`（内置 HTTP 工具 allowlist）有真实拒绝路径。
- 与 `JW-Zen` 的“物理事实优先、单一数据源”一致：权限语义只在 core 一处校验，所有传输/加载路径共用；不能强制的路径显式列为信任层或拒绝，而不是继续保留虚假声明。
- 保留迁移路径：现有 WASM/JS 库路径和受支持沙箱工具可增量接入；主二进制从“默认执行一切”改为“默认拒绝 + 显式 opt-in”，风险可见、可测试。

**反驳/改选条件**：

- 若 Accountable 明确要求“所有插件路径（含 node/curl/python/MCP bridge）都不得拥有超出声明的网络/执行能力”，C 的信任层不满足，应选 A（需引入 OS 级隔离或移除 ProcessTool/bridge，工作量与平台风险显著上升）。
- 若现有生态/测试必须零改动、且 Accountable 明确裁定 Tentacle 权限声明不再被任何外部边界当作安全控制，B 更小、更快且无需迁移；但必须同时修订所有“越权拒绝/默认 deny_all/403 Permission Denied”文案并在 SD 记录中留下明确裁决，不能以现状静默关闭。
- 若 Accountable 不接受“受支持沙箱路径强制 + ProcessTool 信任层”的两层语义，则不应选 C；需要先选 A 或 B 之一。
- 若 `network` 条目语义（域名/端口/重定向/私网）无法在本单裁决，C 的 Phase 2 无法落地，应先冻结语义再开工。

## 8. 未验证与限制

- **未做实现、未改任何代码/manifest/测试**；以上均基于只读源码阅读、grep 与 `cargo test --workspace`，未运行任何权限绕过攻击或真实子进程/网络副作用探针（未实际执行 fixtures / ProcessTool / targeted_scraper；出网/进程能力由源码原语与依赖路径判断）。
- 未做 live/真实凭据/独立环境验证；未监听端口、未调用 MCP server 或外部 HTTP。
- `cargo test --workspace` 是在已有 `target/` 缓存与 `CARGO_NET_OFFLINE=true` 下运行；未单独测试 `tentacle-wasm --features runtime`、`tentacle-tools --features scraper` 等独立 feature 组合（workspace 统一 feature 下已执行 runtime 测试）；未运行 benchmarks。
- WASM 的“无网络能力”结论基于 `WasiCtxBuilder` 代码仅配置 stdio/preopen、未见 socket/network 注入及 grep 无网络原语；未对 wasmtime-wasi 内部默认行为做运行时探测。WASM `ResourceQuota` 内存/CPU/fd 未挂接的结论基于 `limiter.*` 调用点（仅 `start/record_output/check_output/stop`）与 `Store::limiter` grep 无命中。
- 未逐行审阅 `metrics.rs`、`redact.rs`、`forager.rs` 全文、benchmark 与全部 docs/whitepaper；文档差距只列与权限/执行面相关且本次核实过的条目；`requires_external_signer` 等相邻安全字段未全量审计。
- 行号均对应 `helix-tentacle rs@afc3ebd`；若后续上游变更需重新定位。
- 本单不包含 SD-03 实现方案细化到可直接编码的接口/数据结构；需 Accountable 对 §6 问题裁决后另单实施。

## 9. 交付自证

- 基线：`git -C /Users/jason/Developer/Jasonmilk/helix-tentacle rev-parse --short HEAD` → `afc3ebd`；运行前后 `git status --short` 为空（`01-baseline-and-git-status.txt`、`10-git-status-after.txt`）。
- 四仓基线：`helix-tentacle afc3ebd`、`helix-mind e8b46e0`、`Tuck b2389ce`、`anaphase-helix 325246f`，均干净（`01`）。
- 报告分支/worktree：`db-agent/sd03-step0` @ `/Users/jason/Developer/Jasonmilk/.sd03-step0`（基于 `e8b46e0`）；不合并、不 push。
- 取证命令与 exit code：
  - `cargo test --workspace` → exit code 0（`03-cargo-test-workspace.txt`）。
  - 只读 grep / `nl -ba` 阅读命令输出见 `02`、`04`–`10`（含 `05b`）。
- 改动范围：仅本报告与 `docs/reviews/assets/sd03-tentacle-permissions-baseline-2026-12-30/*.txt`；未修改 SD 总账、已有报告/决策、四仓源码/manifest/文档/测试。
- 结论：**SD-03 仍 OPEN**；未开始实现、未选型、未部署；等待 lead 验收与 Accountable 对 §6 的裁决。