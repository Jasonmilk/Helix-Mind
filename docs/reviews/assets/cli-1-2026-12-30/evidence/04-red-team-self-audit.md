# CLI-1 红队自查记录（2026-12-30）

范围：`tentacle-tools::controlled_cli`（5 单元测试）+ 真实 `tentacle` 主二进制 `controlled_cli_e2e`（4 E2E，stdio + HTTP）+ 故障注入 F1–F4。全部使用本地临时目录/回环地址/合成数据，不碰 live、真实凭据或付费外网。

| # | 攻击尝试 | 预期 | 实际结果 | 证据 |
|---|---|---|---|---|
| R1 | 禁用绕过：不传 `--cli-config`；同时设置 `TENTACLE_CLI_CONFIG=<有效配置>`、`--plugins-dir` 指向不存在目录 | 默认不可发现/不可执行，不因 env 或 loader 失败启用 | stdio 返回工具未找到、HTTP `/v1/manifest` 无 `controlled_cli`、execute 404、canary 不存在、stderr 无 `[controlled-cli]` | E2E `cli_is_disabled_by_default_in_stdio_and_http_without_env_or_loader_fallback` |
| R2 | 非法配置 fail-open：配置 `program=/bin/sh` 启动 | 启动期拒绝并退出，不服务、不 spawn | 非 0 退出、无结果行、stderr 含 `cli_program_forbidden`、无 audit、canary 不存在 | E2E `shell_program_config_fails_closed_before_serving`；F3 关掉黑名单后此路径变红（单元测试） |
| R3 | allowlist 绕过：调用未登记命令（unit `missing`；E2E stdio `missing` / HTTP `unregistered`） | spawn 前 `PermissionDenied` + 具名 `cli_command_not_allowed` | 全部拒绝；HTTP 映射 403 `PERMISSION_DENIED`；audit decision=deny | 单元 `unregistered_invalid...`、E2E stdio/http；F1 去掉 allowlist 检查后对应单元测试变红 |
| R4 | 非法 argv：缺参、非字符串、多余参数、顶层 `cwd`/`env`/`shell` 字段 | 全部在 spawn 前具名 `PermissionDenied` | `cli_argv_invalid[...]` / `cli_invalid_request[unexpected_param=...]`；无进程副作用 | 单元 `unregistered_invalid...`；E2E stdio 18 条请求含 `cwd`/`env`/缺参/非字符串/多参 |
| R5 | shell 注入：向 `/bin/echo` 参数传入 `hello; touch <canary>` | 作为单个 argv 字面量，原样输出，不执行 | stdout 与输入完全一致、canary 不存在；模板混写 `--text={text}` 在配置期拒绝 | 单元 `structured_argv_executes...`、`config_rejects_shell...`；E2E stdio/http |
| R6 | 路径逃逸：`../canary`、工作区外绝对路径、指向工作区外的 symlink、请求 `cwd` 覆盖 | spawn 前 `cli_workspace_escape` / `cli_invalid_request` | 全部拒绝；外部文件内容未泄漏；audit cwd 恒为配置 workspace_root | 单元 + E2E stdio/http；F2 关闭 canonical/resolved containment 检查后单元测试变红 |
| R7 | env 泄漏：宿主设置 `SECRET_TOKEN`/`PATH`，配置仅 allowlist `SAFE_VAR` | 仅 SAFE_VAR 可见，secret 不可见且不进审计 | `show_env` 对 secret/PATH 返回 exit_code=1；SAFE_VAR 可见；stderr 不含 secret 值 | E2E `stdio_enabled_cli_enforces...` |
| R8 | 资源滥用：`sleep 5` 配 800ms 超时；`cat`/`echo` 输出超过上限 | 受控终止并具名错误，不回落 | `cli_timeout[...]` 约 0.8s 返回；`cli_output_limit_exceeded[stream=...]`；stdout+stderr 合计预算；无 fallback | 单元 `timeout_and_output_limit_are_named_and_bounded`；E2E stdio |
| R9 | 审计泄密：`secret_echo` 的 `password` 参数、env 值、完整请求 params | 审计不写凭据/env 值；敏感参数名脱敏 | 审计 argv 为 `["-n","<redacted>"]`；stderr 不含 `hunter2-super`/`super-secret-value` | E2E stdio；F4 关闭脱敏后 E2E 变红 |
| R10 | 权限门绕过/伪装：`ControlledCliTool` 直接调用或经 HTTP/stdio | 走 `PermissionGate` 回执 `permissions_enforced=false`、`route=trust-layer`、`non_sandbox=true`；拒绝映射 403 | 全部通过既有 `execute_authorized` + tool 内权限门；HTTP/stdio 断言通过；既有 Security-1 回归仍绿（总 199 passed） | 单元 + E2E http/stdio + 全量 `cargo test --workspace` |
| R11 | 配置注入：未知字段、重复/通配 env 名、非法模板、`path_params` 未引用、shell program | 配置解析期严格拒绝，不启动服务 | 均返回 `invalid_cli_config[...]` / `cli_program_forbidden` | 单元 `config_rejects_shell...` |

## 未验证项与已知风险（不夸大）

- **非沙箱**：登记后的 `program` 仍以宿主进程权限运行（可访问网络/文件/派生进程）；CLI-1 只约束入口 allowlist、argv、cwd、env allowlist、超时与输出上限，不强制 manifest `permissions`。
- **孙进程/daemonize**：超时/超限/输出上限只回收直接子进程；若登记程序自行 daemonize 或派生持有管道的孙进程，孙进程可能继续运行（trust-layer 操作者信任范围；reader 线程有界等待后丢弃，不无限阻塞请求）。
- **路径参数声明责任**：只有列入 `path_params` 的占位符执行工作区约束；未标记的普通字符串按字面传递，操作者漏标路径参数时由被登记程序按宿主权限处理（文档/ADR-0004 已写明）。
- **审计脱敏**：按参数名敏感标记（secret/token/password/passwd/api_key/apikey/authorization/cookie/credential/private_key）替换；普通参数名中的业务秘密不会被识别，操作者不得把凭据放进静态 config 字面量，敏感动态参数应使用标记名或避免进入 argv。
- **校验后竞态**：路径在 spawn 前校验并传递规范化绝对路径；本工具不是 OS 沙箱，不防御被登记程序主动修改工作区文件系统。
- **传输覆盖**：CLI 专项真实主二进制 E2E 覆盖 stdio + HTTP；gRPC/MCP 复用 Security-1 已验证的 `PermissionDenied` 映射与统一权限门，未单独新增 CLI 专项 gRPC/MCP E2E。
- **平台**：仅在 macOS 本地环境验证；Unix 可执行位检查在 `#[cfg(unix)]` 下，未在 Windows 验证（配置文件/请求语义仍为平台无关）。
