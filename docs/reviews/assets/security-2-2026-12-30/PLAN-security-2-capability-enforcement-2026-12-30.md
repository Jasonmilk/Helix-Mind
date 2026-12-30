# Security-2 实施计划：受支持路径的网络 / 文件系统 / 资源能力强制（2026-12-30）

## 边界与基线
- 仅写 `helix-tentacle`；基线 `rs@c37bbc8`（CLI-1 已验收合入），其余五仓只读。当前分支 clean。用户已确认完全访问模式，无额外澄清待办；停止线仅：改已签安全语义/引入 OS 沙箱、改白名单外仓、碰 live/真实凭据/付费外网。
- 目标不是 OS 沙箱，不改 trust-layer（`--trust-layer` / `--cli-config`）边界，不新增默认 ProcessTool/通用 shell，不关闭 SD-05；SD-03 只推进受支持能力子集，未强制能力继续具名 `PermissionDenied`。
- JW-Zen 落法：权限语法/裁定只在 `tentacle-core` 单一来源；网络客户端只有受控路径，无“默认 Client”回落；WASM preopen 与资源上限在运行时真实强制；测试用物理事实（本地回环连接计数、真实 WASI 系统调用、真实 QuickJS/Wasmtime 执行）证明，不靠注释/提示。

## P1：基线证据与权限语义单一来源
1. 采集 `evidence/security-2/00-baseline.txt`（`rs@c37bbc8` clean、五只读仓 clean）与 `01-baseline-cargo-test.txt`（基线 199 passed）。
2. 新增 `tentacle-core/src/network.rs`：`NetworkPolicy` 严格解析/校验 `permissions.network`（精确主机、`*.suffix` 子域通配、IPv4/IPv6 字面量；拒绝 `*`、scheme/path/port/userinfo/空白/控制字符/非法 DNS 标签）；纯函数判定 URL scheme `http/https`、无 userinfo、host 匹配；DNS 解析结果规则：
   - IP 字面量目标必须与 allowlist 中精确 IP 条目一致；
   - hostname 目标必须先匹配 host 条目；其解析地址仅允许公网全局单播；`localhost`/`*.localhost` 显式条目允许 loopback；私有/link-local/metadata 等非公网地址不允许被普通 hostname 解析触达（阻止 DNS rebinding）；私有地址仅能由操作者显式 IP 字面量条目直接访问。
   - 覆盖 IPv4 私网/回环/链路本地/CGNAT/元数据/文档/组播/保留与 IPv6 loopback/ULA/link-local/IPv4-mapped/metadata/文档等分类。
3. 更新 `tentacle-core/src/permission.rs`（唯一裁定点）：
   - `NativeHttp`：`network` 为空 → `network_allowlist_required` 具名拒绝；条目非法 → `invalid_permission_declaration[network]`；`filesystem`/`execute:true`/资源字段仍 `unsupported_permission[...]` 拒绝；合法非空 allowlist 放行并返回 `permissions_enforced=true` 回执。
   - `Wasm`：`filesystem` 条目严格校验（绝对路径、拒绝 `..`/NUL/控制字符/非法前缀）；`max_memory_mb`/`max_cpu_time_ms` 必须 `>=1` 且字节换算不溢出，合法则放开（运行时真强制）；`network`/`execute` 仍拒绝。
   - `JsSandbox`：仅放开合法正数资源声明；`network`/`filesystem`/`execute` 仍拒绝。
   - `Library`：全部非空能力仍拒绝（包括资源）。
   - 保留 Security-1 单门/默认拒绝/无回落/trust-layer 不变；更新原先“能力一律拒绝”的旧断言为新语义强断言（不删弱、不删副作用前拒绝断言）。

## P2：NativeHttp 网络强制（targeted_scraper）
1. `tentacle-http` 新增受控客户端构造：
   - `Client::builder().no_proxy()` 禁止继承宿主/环境代理；
   - 自定义 reqwest redirect policy：最多 5 跳，每跳校验 scheme/host/port/无 userinfo，只允许同源（scheme+host+port 不变）重定向；跨主机/跨端口/降级/非 http(s) 在发出下一跳前具名拒绝；
   - 自定义 `dns::Resolve`：每次解析前复核 host allowlist，解析结果按 `NetworkPolicy` 过滤/拒绝非公网与未允许地址，返回过滤后的 SocketAddr（连接使用该结果，不做二次系统 DNS 查询）；
   - 初始 URL 校验在任何 `send()` 之前完成；IP 字面量直接校验，不依赖 DNS；
   - 错误链保留 `network_policy_*` 具名标记，由 scraper 映射为 `ToolError::PermissionDenied`（未命中标记才映射 `ExecutionFailed`）。
2. `TargetedScraper`：`execute` 先过 `PermissionGate`；用 manifest 解析 `NetworkPolicy` + 原 identity_labels 构造受控客户端；在任何请求前校验全部输入 URL；不保留默认 unrestricted `IdentityHttpClient` 作为业务路径/回落。
3. 测试（全部本地回环、合成数据，不碰外网/真实凭据）：
   - core 单元：grammar、公私网/IP 分类、host 匹配、DNS rebinding 规则、IPv4-mapped/IPv6、metadata。
   - tentacle-http/targeted_scraper 真实本地 TCP 服务：允许的 IP 字面量成功；未声明/未允许 host 在 accept 前拒绝（listener WouldBlock + elapsed 证据）；`localhost` allowlist 允许回环；普通 hostname 经非公网地址被 DNS 层拒绝且无连接；跨源 redirect 在第二跳前拒绝且第二 listener 无连接；IP 字面量不在 allowlist 拒绝；带 userinfo/非 http(s) 拒绝；宿主 `HTTP_PROXY`/`HTTPS_PROXY` 环境变量不生效（独立测试二进制设 env，trap listener 无连接，目标命中）；错误名具名。

## P3：WASM 文件系统硬化与资源强制
1. `tentacle-wasm` preopen：
   - manifest 条目由 PermissionGate 保证绝对路径/无 `..`/无 NUL；运行时 `canonicalize` preopen，拒绝不存在/非目录/悬空符号链接，以规范化目录作为 preopen（不依赖 cwd），guest 路径使用稳定规范化路径；
   - 用 WAT 真实 `path_open` 反例验证：preopen 内相对路径成功；`../outside` 失败；绝对路径逃逸失败；preopen 内 symlink 指向外部文件/外部目录失败；悬空 symlink 失败；WASI 不泄漏外部内容；非 WASM（JS/Library）`filesystem` 仍拒绝。
   - 若 wasmtime-wasi 对某类 symlink/路径逃逸未能拒绝，则在宿主层增加校验/拒绝并复测（不放开无强制能力）。
2. WASM 资源：
   - `max_memory_mb`：`StoreLimitsBuilder::memory_size(bytes).trap_on_grow_failure(true)` + `Store::limiter`；初始内存/增长超限具名 `WasmError::ResourceLimit("resource_limit_exceeded[resource=memory limit_mb=...]")`；超限后拒绝且 sandbox 可复用；
   - `max_cpu_time_ms`：在运行时内用 wasmtime epoch 截止时间封顶（与 `timeout_ms` 取更紧者；`cpu_limit <= timeout` 时由 CPU 声明主导），超限返回具名 `resource_limit_exceeded[resource=cpu_time limit_ms=...]`，不冒充 `Timeout`/进程超时；保留原 `timeout_ms` 的 `Timeout` 语义；清理 store/实例，后续调用正常。
   - 测试 WAT：初始大内存超限、`memory.grow` 超限、无限循环 CPU 超限（耗时上界）、原 timeout 仍 Timeout、失败后再次执行成功。

## P4：JS 资源强制与 unary/stream 一致
1. `tentacle-js` worker 任务携带 manifest 资源约束：
   - `max_memory_mb`：任务开始前 `runtime.set_memory_limit(min(sandbox 默认限制, manifest 字节))`，无声明恢复到 sandbox 默认；QuickJS OOM 映射为具名 `resource_limit_exceeded[resource=memory limit_mb=...]`；失败后同 worker 可执行下一任务；
   - `max_cpu_time_ms`：与 timeout 取更紧期限，定时器以独立原因标记（timeout vs cpu）；到 CPU 期限触发协变中断并映射 `resource_limit_exceeded[resource=cpu_time limit_ms=...]`，不冒充普通超时；无声明时保留 Timeout；失败后 worker 可复用、无残留任务。
   - 说明并如实文档化：JS/WASM 运行时内以协变中断/epoch 封顶执行时长（无宿主阻塞 IO）；不是 OS 级 CPU 计时，不放宽到进程 timeout/输出上限。
2. `WasmTool`/`JsTool`/`RuntimeJsTool`：错误映射保留 `PermissionDenied`，资源超限为具名 `ExecutionFailed`；传输层 unary 与 stream 都走 `execute_authorized` → 同一 `Tool::execute`，新增真实 HTTP/stdio 测试证明两条入口同样具名失败且后续请求恢复。
3. 更新旧测试：JS/WASM 合法资源声明现在进入 unified runtime（不再 `named-reject`），非法（0/溢出）仍拒绝；Library/非受支持字段仍拒绝。

## P5：真实主二进制 E2E、故障注入与红队自查
1. 新增 `crates/tentacle/tests/security2_capability_e2e.rs`（真实主二进制，stdio + HTTP）：
   - JS 内存超限具名失败、同工具恢复正常分支、HTTP unary 500 + execute_stream 500 同路径；JS CPU 超限具名失败且耗时受控、恢复；
   - WASM CPU/内存超限具名失败、恢复；HTTP stream 一致；
   - 合法资源声明路由 unified-runtime，非法 0 声明仍 named-reject PermissionDenied；trust-layer 仍忽略 permissions（既有回归）。
2. 故障注入（逐项备份原文件+sha256，注入→对应测试红→恢复哈希一致→复跑绿，日志归档 `evidence/security-2/`）：
   - F1 关闭初始 host allowlist 校验 → 未允许 host 测试红；
   - F2 关闭 redirect 同源/目标校验 → redirect 逃逸测试红；
   - F3 关闭 DNS 解析结果过滤 → localhost/rebind 非公网拒绝测试红；
   - F4 去掉 `.no_proxy()` → 代理绕过测试红；
   - F5 关闭 WASM 内存 limiter 或 preopen 收窄 → 资源/越界测试红；
   - F6 关闭 CPU 资源命名映射（退回 Timeout）→ CPU 具名测试红；
   - F7 关闭 JS 每任务内存限制/CPU 原因 → JS 测试红。
3. 红队自查并留证：attempt 列表覆盖未声明出网、host not allowed、redirect 跨源、DNS rebinding/localhost、IP literal、userinfo、代理 env、preopen `..`/绝对路径/symlink/悬空、非 WASM fs、内存/CPU 超限、非法 0 声明、stream 绕过、trust-layer 边界；记录结果与未验证项。
4. 全量验证：`cargo test --workspace` 记录退出码/总数（基线 199 + 新增）；`cargo test -p tentacle-tools --features scraper`；`git diff --check`；新增/修改文件 rustfmt 检查（不顺手全仓格式化）。

## P6：文档与交付
- 新增 `docs/decisions/ADR-0005-capability-enforcement-network-filesystem-resources.md`（Draft 待 lead 验收）：精确能力矩阵、network 语法与本地/私有规则、逐跳/DNS/redirect/代理强制、WASM preopen 规范化与 symlink 结论、资源封顶方式/语义/限制、未闭环仍拒绝项（trust-layer 不变、非 OS 沙箱、SD-03 未全关、SD-05 OPEN）。
- 同步 README / README.zh-CN / `docs/spec/{safety,architecture,contract}.md` 与测试计数；ADR-0002/0003/0004 不改已签语义。
- 交付：≤1 页证据卡（`diff --stat`、关键强制点行号、完整测试退出码/通过数、红队绕过与故障注入结果、未验证项/边界、最终 `git status --short`）+ 原始证据 + 计划勾选。

## 执行清单
- [x] P0 基线证据
- [x] P1 权限语义/NetworkPolicy 单一来源
- [x] P2 NativeHttp 网络强制 + 测试
- [x] P3 WASM 文件系统/资源强制 + 测试
- [x] P4 JS 资源强制 + unary/stream 一致
- [x] P5 E2E、故障注入、红队、全量验证
- [x] P6 ADR/文档同步与 ≤1 页交付证据卡
