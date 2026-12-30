# CLI-1 交付证据卡：受控 CLI（trust-layer，2026-12-30）

**状态**：完成于本地工作树，停在 `helix-tentacle rs@a47217a`（HEAD 未动，**未 commit/push/merge**），等待 lead 验收。仅修改本仓；其余五仓只读未动。ADR-0004 为 **Draft**；明确不代表 SD-03/SD-05 关闭。

## 交付范围（≤1 页证据卡）

- 新增 `crates/tentacle-tools/src/controlled_cli.rs`（1426 行，配置/模板/路径约束/超时/输出上限/审计 + 5 单元测试）；`crates/tentacle/tests/controlled_cli_e2e.rs`（659 行，4 个真实主二进制 E2E）。
- 修改 `crates/tentacle-tools/src/lib.rs`（导出）、`crates/tentacle/src/main.rs`（`--cli-config` 显式开关/注册/fail-closed）；新增 `docs/decisions/ADR-0004-controlled-cli-trust-layer-boundary.md`（45 行）。
- 同步 `README.md`、`README.zh-CN.md`、`docs/spec/{safety,architecture,contract}.md`（测试计数更新 190→199，明确 trust-layer/非沙箱边界）。

## diff --stat

- tracked：`7 files changed, 85 insertions(+), 12 deletions(-)`（README×2、lib.rs、main.rs 35 行、spec×3）。
- untracked 新文件：`controlled_cli.rs` 1426、`controlled_cli_e2e.rs` 659、`ADR-0004` 45 行。

## 关键安全点（行号）

1. **显式 opt-in / fail-closed**：`crates/tentacle/src/main.rs:65`（`--cli-config`）、`:155-175`（仅显式 flag 构造注册；配置/注册失败 `exit(1)`，不启动服务、不回落；无 env/manifest/请求/loader 开关）。`controlled_cli.rs:1105-1108`：`execute` 先过 `PermissionGate::authorize`，`surface=TrustLayer`，回执 `permissions_enforced=false`。
2. **静态 allowlist + 结构化 argv**：`controlled_cli.rs:675`（未登记命令 `cli_command_not_allowed` 在 spawn 前拒绝）；配置期拒绝 shell/代理 program、未知字段、混合模板、通配 env（`config_rejects_shell...`）。
3. **工作区/env/资源/审计**：`controlled_cli.rs:797`（`path_params` 逃逸/符号链接拒绝，传规范化绝对路径）、`:879`（`env_clear` + 仅 `env_allowlist`）、`:1033/:1057`（超时 kill / stdout+stderr 合计输出上限）、`:588/:783`（每调用 stderr 单行 JSON 审计，敏感参数名 `<redacted>`，不记 env 值）。

## 测试与故障注入（原始日志：`evidence/cli-1/`）

- `cargo test --workspace`：**exit 0**；**24 test suites ok，199 passed / 0 failed**（基线 190；新增 5 单元 + 4 E2E）。
- 定向：`cargo test -p tentacle-tools controlled_cli` → 5 passed；`cargo test -p tentacle --test controlled_cli_e2e` → 4 passed（stdio + HTTP 真实主二进制）。
- 故障注入 F1–F4（`02-fault-injection-red-green.txt`）：分别临时去掉 command allowlist、workspace containment、shell program 黑名单、审计敏感参数脱敏；对应测试均 **exit 101 变红**，恢复备份后哈希一致（`9db580b2…`）并复跑定向绿（exit 0）。注入脚本：`evidence/cli-1/run_fault_injection.py`。
- 校验：`git diff --check` **exit 0**；新增文件 `rustfmt --check` **exit 0**；`cargo fmt --all -- --check` exit 1 为仓库既有格式漂移（3233 行，非本单引入；main.rs 仅余既有 82 行漂移，本单 CLI 块已干净）。

## 红队绕过尝试及结果（详见 `04-red-team-self-audit.md`）

- 禁用绕过（`TENTACLE_CLI_CONFIG` + 无效 `--plugins-dir`）：stdio 工具未找到、HTTP index 无条目/execute 404、canary 不存在、无 audit → **拦截**。
- shell program `/bin/sh` 配置：启动期非 0 退出、无服务/无 audit、canary 不存在 → **fail-closed**。
- allowlist 绕过/非法 argv（缺参、非字符串、多余参数、`cwd`/`env` 字段）：spawn 前 `PermissionDenied` 具名错误；HTTP 403 `PERMISSION_DENIED`；audit deny → **拦截**。
- shell 注入（`hello; touch <canary>` 作为参数）：echo 原样输出、canary 不存在 → **受控**（无 shell 拼接）。
- 路径逃逸（`../`、绝对路径、越界 symlink、请求 `cwd`）：`cli_workspace_escape`/`cli_invalid_request`，外部文件未泄漏，audit cwd 恒为 workspace → **拦截**。
- env 泄漏：仅 `SAFE_VAR` 可见，宿主 `SECRET_TOKEN`/`PATH` 不可见且不进 stderr/audit → **拦截**。
- 超时/输出上限：800ms 超时快速 `cli_timeout`；超 128 字节 `cli_output_limit_exceeded`，无 fallback → **受控**。
- 审计泄密：`password` 参数日志为 `["-n","<redacted>"]`，stderr 无 `hunter2-super`/`super-secret-value`；F4 去脱敏后 E2E 变红 → **拦截**。
- 权限门/信任层：`route=trust-layer`、`permissions_enforced=false`、`non_sandbox=true`；复用既有传输权限门，无手写绕过；Security-1 全量回归仍绿。

## 未验证项 / 已知风险

- **不是沙箱**：登记 `program` 仍拥有宿主进程能力；不强制 manifest permissions，不做网络/文件系统/资源配额强制。超时/超限只回收直接子进程，登记程序 daemonize 的孙进程可能存活（trust-layer 操作者信任范围）。
- `path_params` 约束只作用于显式标记的占位符；普通字符串参数若被操作者漏标为路径，由被登记程序按宿主权限处理（ADR-0004 已写明）。
- 审计按参数名敏感标记脱敏；普通参数名中的业务秘密不会自动识别，凭据不得放静态 config 字面量。
- CLI 专项 E2E 覆盖 stdio + HTTP；gRPC/MCP 复用 Security-1 已有 PermissionDenied 映射与统一门，未单列 CLI 专项 E2E。仅 macOS 本地验证，Windows 未验证。

## 最终 `git status --short`

```
 M README.md
 M README.zh-CN.md
 M crates/tentacle-tools/src/lib.rs
 M crates/tentacle/src/main.rs
 M docs/spec/architecture.md
 M docs/spec/contract.md
 M docs/spec/safety.md
?? crates/tentacle-tools/src/controlled_cli.rs
?? crates/tentacle/tests/controlled_cli_e2e.rs
?? docs/decisions/ADR-0004-controlled-cli-trust-layer-boundary.md
```

停止线状态：未触发（未改已签安全语义、未碰白名单外仓库、未碰 live/真实凭据/付费外网）。
