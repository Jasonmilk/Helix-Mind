# CLI-1 验收：受控 CLI（trust-layer，2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（只交付受控 CLI；**不是沙箱，不关闭 SD-03/SD-05**；默认 runtime 仍为 legacy，旧内核未归档）
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **交付与合入**：`helix-tentacle rs@c37bbc8`（基线 `a47217a`；10 files，+2216 / −12；未 push）
- **ADR**：`ADR-0004` 由 lead 验收并转 **Active**；ADR-0002/0003 的信任层与权限门约定未改
- **范围核对**：只改 `helix-tentacle`；新增 `controlled_cli.rs`、CLI E2E 与 ADR-0004，修改主二进制接线、导出、README×2 与 spec×3；五只读仓干净。

## 独立验收（轻量硬红线抽验）

1. **独立全量测试**：lead 复跑 `cargo test --workspace`（`CARGO_NET_OFFLINE=true`）→ **exit 0，24 个套件，199 passed / 0 failed**；日志：[lead-independent-rerun/all-tests.log](assets/cli-1-2026-12-30/lead-independent-rerun/all-tests.log)。较安全基线 190 增加 9（5 单元 + 4 真实主二进制 E2E），报告读数一致。
2. **默认关闭与显式 opt-in**：唯一开关是 `--cli-config`（`crates/tentacle/src/main.rs:65`）；仅在显式提供时构造并注册 `ControlledCliTool`（`:155`）。代码没有读取环境变量、manifest、请求参数或 loader 失败来启用/回落的路径；未传 flag 时工具不构造、不注册、不可发现。E2E 用 `TENTACLE_CLI_CONFIG` + 不存在 `--plugins-dir` 覆盖 stdio/HTTP，均无发现/无 canary（`crates/tentacle/tests/controlled_cli_e2e.rs:196`）。
3. **配置失败不启动服务**：配置解析/校验或注册失败在绑定传输前 `exit(1)`（`main.rs:155` 起）。E2E 的 `/bin/sh` 配置 fail-closed（`controlled_cli_e2e.rs:626`）；lead 另手动验证 `--plugins-dir fixtures` 下 `tool_name=calc` 同名冲突：**exit=1、无 stdout、stderr 为 `duplicate registration: calc`**，未启动服务。
4. **静态 allowlist / 结构化 argv**：请求只允许 `command`+`args`，`cwd`/`env`/`shell` 等未知字段在 spawn 前拒绝（`controlled_cli.rs:637`）；未登记命令具名拒绝（`:671`）；缺参、多余/非字符串/超长/NUL 参数拒绝（`:694`）；argv 只由字面 token 和整 token 占位符组成，直接传给 `Command::args`，无 shell（`:758`、`:876`）。program 必须为绝对路径、存在、普通文件、可执行，并按 canonical basename 拒绝已知 shell/代理程序（`:305`）。测试证明 shell 元字符只作为字面参数，不产生副作用。
5. **cwd / env / 资源上限**：子进程 cwd 固定为配置 `workspace_root`，请求不能传 cwd；`path_params` 拒绝绝对路径、`..`、越界与悬空符号链接，并传递规范化后的工作区内路径（`controlled_cli.rs:797`）；`.env_clear()` 后仅传 `env_allowlist` 中宿主存在的变量（`:879`）；超时 `kill` 与 stdout+stderr 合计上限具名失败（`:964` 起、`:1039`）。E2E 覆盖 `../`、绝对路径、越界 symlink、cwd/env 注入、`SAFE_VAR`/`SECRET_TOKEN`/`PATH`、超时与输出上限。
6. **审计脱敏**：每次调用（allow/deny/error）向 stderr 写单行 JSON（`controlled_cli.rs:588`）；敏感参数名值替换为 `<redacted>`（`:783`），不写 env 值或完整请求 params；审计文本由 JSON 序列化，不因参数换行破坏单行。E2E 断言 password 值不在 stderr/audit，日志中有 route/permissions_enforced/non_sandbox 标记。
7. **故障注入证据**：核对 `evidence/02`，F1–F4（命令 allowlist、路径 containment、shell program 黑名单、审计脱敏）均 exit 101 变红，恢复后哈希一致并复绿。**lead 未重复执行注入**；已核对当前源码哈希与证据原件一致，另以独立全量测试和上述代码抽查补证。

## 非阻断边界（必须如实理解）

- **不是沙箱/不受 permissions 强制**：登记后的 program 仍拥有宿主进程、文件、网络与派生子进程能力；它也可以是一个自定义脚本或解释器。basename 黑名单只拒绝明确列出的 shell/代理，不是“不可能执行任意命令”的保证。唯一安全边界是**操作者显式登记并信任该 program**（选项 C）。
- `path_params` 只约束显式标记的占位符；普通字符串参数若被操作者漏标为路径，由登记程序按宿主权限处理。
- 超时/超限只回收直接子进程；若 program daemonize/派孙进程，孙进程可能存活或持有管道（工具对管道读取有 2 秒有界等待）。
- 审计脱敏按**参数名关键词**（secret/token/password/…）执行，不是通用 DLP；操作者不得把凭据放进静态 config 字面量，敏感动态参数须使用符合标记的占位符名或不要放入 argv。
- CLI 专项 E2E 覆盖 stdio+HTTP；gRPC/MCP 复用 Security-1 的通用权限门/拒绝映射，未单列 CLI E2E。仅 macOS 验证，Windows 未验证。
- 风格项：新增文件与 `git diff --check` 通过；`cargo fmt --all --check` 仍是仓库既有漂移（新文件本身干净）。

## 结论与下一步

CLI-1 验收通过并合入 `helix-tentacle rs@c37bbc8`，ADR-0004 为 Active。`ControlledCliTool` **默认关闭**，只有操作者显式传 `--cli-config` 才存在；这是受控的 trust-layer 能力，不是新默认 ProcessTool，也不是 OS 沙箱。

SD-03 仍未全部关闭，SD-05 仍 OPEN。下一步按路线进入 **Security-2（network allowlist、资源配额硬接线、WASM 文件系统路径硬化）** 与 **SD-05（Critical 共识/调用方认证）**；默认切换前的集成缺口（`up`/工具目录、真实审计/模型、非空记忆、governance/SIGTERM）保持开放。默认仍为 legacy，旧内核未归档。

- 交付与证据归档：[CLI-1 报告、红队自查、故障注入与原始日志](assets/cli-1-2026-12-30/)（含 db-agent 报告/计划、`00`–`05`、故障注入脚本、lead 独立全量测试日志；未含源码备份与真实凭据；`hunter2-super`/`super-secret-value` 为合成测试值）。
