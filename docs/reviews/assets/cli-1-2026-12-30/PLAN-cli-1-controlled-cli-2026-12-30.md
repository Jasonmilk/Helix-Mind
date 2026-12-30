# 计划：CLI-1 受控 CLI 能力（trust layer，2026-12-30）

- 日期：2026-12-30
- 范围：仅 `/Users/jason/Developer/Jasonmilk/helix-tentacle`；其余五仓只读
- 基线：`helix-tentacle rs@a47217a`（Security-1 已验收合入；开工核对工作树 clean，符合工单）；只读五仓 clean
- 初态：无受控 CLI 工具；`--trust-layer` 只服务既有 legacy 外部执行体

## 0. 边界与不变量

- CLI 属于 `trust-layer`：显式 operator opt-in、静态、具名、可审计、无自动回落；**不受 manifest permissions 强制、不是沙箱**，不宣称完成 SD-03/SD-05。
- 默认不启用、不暴露：只有显式 `--cli-config <PATH>` 才构造并注册；manifest、请求参数、环境变量、loader 失败均不能启用/回落。
- 不实现通用 shell；不做 shell 拼接/插值/展开；只按静态 allowlist 的 program + 结构化 argv 模板执行。
- 不恢复默认 ProcessTool，不实现 network/filesystem/资源配额强制，不改其它仓/Anaphase 默认 runtime/旧内核，不删弱既有断言。
- 不 push/不 merge/不改总账；不碰 live/真实凭据/付费外网；停在本地工作树等 lead 验收。

## 1. 设计（代码落点：`crates/tentacle-tools/src/controlled_cli.rs` + `main.rs`）

- **配置**：`ControlledCliConfig::from_file(path)` 解析严格 JSON（拒绝未知字段、非法类型）：
  - `tool_name`（默认/值由操作者显式配置，示例 `controlled_cli`）、`description`；
  - `workspace_root`（必须绝对路径、存在目录、canonicalize 后固定）；
  - `timeout_ms`（默认 5000，范围 1..=60000）、`max_output_bytes`（默认 65536，范围 1..=1_048_576）、`max_arg_bytes`（默认 4096，范围 1..=65536）；
  - `env_allowlist`（环境变量名白名单，默认空；仅将宿主同名的这些变量传入子进程）；
  - `commands[]`：`name`（请求命令别名，唯一）、`program`（绝对路径、canonicalize、文件且 Unix 可执行）、`argv`（结构化模板：字面量 token 或整 token `{param}` 占位符）、`path_params`（可选，声明哪些占位符按工作区相对路径校验）。
  - 配置校验拒绝：未知字段、重复别名、无效占位符/非整 token 占位符、`path_params` 未引用占位符、绝对/不存在/非可执行 program、shell/通用代理类 program basename（如 `sh`/`bash`/`zsh`/`env`/`xargs` 等）、空 allowlist。
- **Tool 形态**：`ControlledCliTool` 实现 `Tool`：
  - `execution_surface() = ExecutionSurface::TrustLayer`；`execute` 先调用 `PermissionGate::authorize(&manifest, TrustLayer)`，复用 Security-1 单一权限门，不绕过。
  - 合成 Manifest：名称/描述/参数 schema（command/args）、`permissions.execute = true`（仅声明，trust-layer 不强制并回执 `permissions_enforced=false`）、`security_level = Normal`、`timeout_ms`。
  - 主二进制新增 `--cli-config <PATH>`；仅当存在时在 RuntimeLoader 之后注册；配置解析/注册失败即 `exit(1)`，不启动服务、不回落。
- **请求协议**：`params = {"command":"<alias>","args":{...}}`；严格拒绝未知顶层字段（含 `cwd`/`env`/`shell`/`timeout_ms` 等）与非对象 args。
  - 命令不在 allowlist → 具名拒绝 `cli_command_not_allowed[command=...]`；
  - args 缺/多/非字符串/超 `max_arg_bytes`/含 NUL → `cli_argv_invalid[...]`；
  - `path_params` 值必须为工作区内相对路径（拒绝绝对路径、`..` 组件、符号链接逃出、越界父目录）→ `cli_workspace_escape[param=...]`；
  - 拒绝均返回 `ToolError::PermissionDenied(...)`（传输面统一 403 / PermissionDenied / -32003 / stdio `permission denied:`），在 spawn 前发生。
- **执行**：
  - `Command::new(program)` + 结构化 `.args(argv)`，无 shell；`.current_dir(workspace_root)`；`.env_clear()` 后仅注入 `env_allowlist` 中宿主存在的变量；stdin 关闭；stdout/stderr piped。
  - 自实现轮询：`try_wait` + deadline（超时 kill）+ 两个有界 reader 线程（每流 `max_output_bytes` 上限；超限标志立即 kill）；超时/超限返回具名 `cli_timeout[...]` / `cli_output_limit_exceeded[...]`；启动失败 `cli_spawn_failed[...]`；不自动 fallback。
  - 完成输出 `ToolOutput.success({command, exit_code, success, stdout, stderr, duration_ms, route:"trust-layer", permissions_enforced:false, non_sandbox:true})`；非零 exit code 作为结构化结果返回（不压成传输错误）。
  - 每次调用写单行 JSON 审计日志到 stderr：`decision`、`command`、`argv`（敏感参数名值替换为 `"<redacted>"`）、`cwd`、`exit_code`、`duration_ms`、`route=trust-layer`、`permissions_enforced=false`、`non_sandbox=true`、失败原因；不记录 env 值，不记录完整请求 params。

## 2. 测试与验收

1. 单元测试（controlled_cli.rs）：
   - 配置校验拒绝 shell program / 相对/不存在 program / 重复别名 / 非法占位符 / path_params 未引用；
   - 结构化 argv 无 shell 展开（参数含 `; touch canary` 仅作为字面 argv），canary 不存在；
   - 未登记命令、非法 args、cwd/env 注入字段、路径逃逸（`..`、绝对路径、符号链接）在 spawn 前拒绝；
   - 成功调用 `exit_code/stdout/stderr/duration_ms/route/non_sandbox` 字段与审计日志字段；
   - 超时触发 kill 并具名失败；输出上限触发终止并具名失败；审计脱敏。
2. 真实主二进制 E2E（`crates/tentacle/tests/controlled_cli_e2e.rs`，临时目录/本地回环/合成数据）：
   - 默认不启用：stdio + HTTP 未发现/不可执行，canary 不存在；设置 `TENTACLE_CLI_CONFIG` 环境变量和无效 plugins-dir 仍不启用/不回落；
   - 显式 `--cli-config` 启用：stdio allowlist 内成功（echo/env/路径读取）；HTTP `/v1/manifest` 可发现且 execute 成功；
   - 拒绝/受控：未登记命令、非法 argv、shell 注入参数无副作用、shell program 配置启动即失败（fail-closed）、cwd 请求字段/env 请求字段拒绝、路径逃逸（`..`/绝对/符号链接）拒绝、env 仅白名单（宿主 secret 不可见）、超时受控、输出上限受控；
   - 审计日志：每次成功调用 stderr 含 argv/cwd/exit_code/duration_ms/route=trust-layer/permissions_enforced=false/non_sandbox=true 且不含 host secret。
3. 故障注入：临时去掉关键拒绝检查（如未登记命令检查或路径逃逸检查），跑对应新增 E2E 确认变红；恢复备份并确认哈希一致后复跑全绿；留原始日志。
4. 全量回归：`cargo test --workspace` exit 0，通过数 >= 190 + 新增数；`git diff --check` exit 0；新增文件 `rustfmt --check`。
5. 红队自查：逐条尝试禁用绕过（env/manifest/请求参数/loader 失败）、allowlist 绕过、shell 注入、路径逃逸/符号链接、cwd/env 泄漏、超时/输出上限/子进程残留、审计泄密；记录结果与未验证项。

## 3. 文档与 ADR

- 新增 `docs/decisions/ADR-0004-controlled-cli-trust-layer-boundary.md`（Draft，待 lead 验收；不改 ADR-0002/0003 原文）。
- 更新 `README.md`、`README.zh-CN.md`、`docs/spec/safety.md`、`docs/spec/architecture.md`、`docs/spec/contract.md`（受控 CLI 开关/配置/模板语义/限制/审计/非沙箱 trust-layer 边界；明确不关闭 SD-03/SD-05）。
- 更新测试计数为实测值。

## 4. 交付与停止线

- 产物：≤1 页交付证据卡 `REPORT-cli-1-controlled-cli-2026-12-30.md`、原始证据 `evidence/cli-1/`。
- 证据卡包含：`diff --stat`、2–3 个关键安全点行号、完整测试退出码/通过数、红队绕过尝试及结果、未验证项/已知风险、最终 `git status --short`。
- 停止线：需要改已签安全语义（trust-layer/权限边界）、改白名单外仓库或碰 live/真实凭据时停下上报；否则完成并停在本地工作树等待 lead 验收。

## 执行清单

- [x] P1 新建受控 CLI 模块（配置解析/模板/路径约束/执行限制/审计）与 `--cli-config` 主二进制接线
- [x] P2 单元测试与真实主二进制 E2E（stdio + HTTP）
- [x] P3 故障注入红绿证明 + 红队自查
- [x] P4 全量回归与格式/状态核对
- [x] P5 ADR-0004、README/spec 文档同步
- [x] P6 证据与交付报告，停在本地工作树等待 lead 验收
