# 计划：默认切换封口 2 · `up` 一键拉起与真实工具目录（2026-12-30）

## 0. 基线核对（已实测）

- 六仓均 clean，HEAD 与交接单一致：
  - 唯一可写：`anaphase-helix rs@48e3e0bf83bc`
  - 只读：`helix-tentacle rs@7c94999f8b38`、`Tuck rs@b2389ce4ce64`、`helix-mind rs@a47402bf5150`、`Cellrix rs@567e416448fe`、`FlowModus rs@94d5f22fb3d4`
- 约束：只写 `anaphase-helix`；不改只读仓；不 commit/push/merge；不改安全总账；不碰 live/真实凭据。

## 1. 目标与关键设计（JW-Zen：事实单源 / 职责单一 / 失败具名）

让 `up`（含非交互/脚本模式）拉起与真实调用链匹配的本地栈，并让真实 Tentacle 的 `ListManifests` 工具目录进入 Anaphase `/v1/chat` 的模型 identity 且可执行非 Critical 工具（`numbers`）。不把匿名连接、静态假目录或“Tentacle 缺失即 Noop”报成就绪。

- **凭据来源（事实单源）**
  - 操作者已设置 `ANAPHASE_TENTACLE_CALLER_KEY` 或 `ANAPHASE_TENTACLE_CALLER_KEY_FILE`：复用既有 `TentacleCallerCredential::from_env()` 校验（双源冲突、空值、非法格式、文件权限过宽均具名失败）；`up` 只从同一凭据派生 `key_id` + SHA-256 写入服务端 hash 表，不打印/不落盘明文。
  - 两者都未设置：`up` 用系统随机源生成每轮临时凭据，仅在内存/进程 env 传给 Anaphase 子进程；服务端只写 hash 表。**不把明文 secret 写入任何文件、仓库、日志、事件或命令参数。**
  - 状态目录：`HELIX_UP_STATE_DIR` 显式覆盖；默认用户 home 下 `.helix/up`；目录 0700、hash 表文件 `tentacle-caller-keys.json` 0600；权限不合格 fail-closed。
  - 与 `ANAPHASE_SECURITY_GATE_TOKEN` 完全独立，不复用、不混用、不硬编码。
- **Tentacle 启动与真实工具目录预检**
  - `up` 启动 Tentacle 必须带 `--caller-keys <hash 表路径>`（路径不是 secret）。
  - 端口监听后，用同一凭据经生产 `GrpcTentacleAdapter::list_tools()` 调真实 `ListManifests`：失败或 0 个工具即具名 fail-closed，杀子进程并退出非 0；只有成功才打印工具目录就绪（含真实工具名，如 `numbers`）。
  - Tentacle 缺失不再以 Noop 冒充就绪：具名失败退出。
- **Tuck gate 认证预检**
  - 配置了 `tuck_endpoint` 时，启动/发现 Tuck 后经真实 `/v1/security/gate` 做一次预检（`HttpSecurityGate` + `GateCheck`，使用 `ANAPHASE_SECURITY_GATE_TOKEN`）；`AuthFailure`（401/403）→ `tuck_gate_auth_failed`，`GateUnavailable` → `tuck_gate_unavailable`，均 fail-closed、清理子进程、退出非 0、不打印就绪。预检返回策略拒绝也证明认证已通过，不误报认证失败。
- **Anaphase `/v1/chat` 早期鉴权拒绝（无副作用）**
  - `identity_prompt` 保留具名降级，并单列 `tentacle_auth_failure`（仅 `Unauthenticated` / `PermissionDenied`）。
  - Foundation `/v1/chat` 在父任务解析/Tuck/Mind/LLM/审计之前做 identity 探测；凭据被 Tentacle 拒绝时返回 503 `tentacle_unavailable: tentacle_caller_key_rejected: ...`，不产生事件、LLM、安全审计、Tuck gate 或工具副作用。连接不可达仍按既有具名降级暴露，不冒充已认证。
- **就绪表达**
  - `up` 只在 Tentacle 鉴权+工具目录预检、Tuck（若配置）认证预检、Anaphase HTTP snapshot 可达全部通过后，才打印 `stack up` / 工具链就绪；任何一步失败均不打印就绪。

## 2. 推进优先级、判据、测量命令、阈值与处置

| 优先级 | 工作项 | 判据 / 测量命令 | 通过阈值 | 不通过处置 | 停止线 |
|---|---|---|---|---|---|
| P0 | 基线/范围核对 | `git -C <repo> rev-parse --short=12 HEAD` + `git status --short` ×6 | HEAD 全匹配且全 clean | 停下报告 | 任何仓不匹配/有未提交改动即停 |
| P1 | `up` 凭据供给 + Tentacle/Tuck 预检 + 就绪门 | `cargo test --test up_fail_closed -- --nocapture`；`python3 ci/check_line_budget.py --root .`；`git diff --check` | 新增非真实服务 fail-closed 用例全绿；行预算/空白检查 exit 0 | 修正实现/预算登记；不删弱断言 | 需要改只读仓或安全边界即停 |
| P2 | `/v1/chat` 错误 key 早期 503 | `cargo test --test tentacle_caller_key -- --nocapture`；新增真实 E2E 错误 key 场景 | 503 具名、0 事件/0 LLM/0 审计/0 Tuck 新记录/0 工具执行 | 修正早期探测顺序 | 若必须改默认 runtime 才能过即停报告 |
| P3 | 真实 `up` 全链路 E2E（成功 / 临时凭据 / 错误 key / Tuck 401 / secret 扫描） | `cargo test --test up_tool_catalog_e2e -- --ignored --nocapture` | 全部场景通过；成功链模型请求含真实 `tool numbers(...)` 且执行 `numbers` 回复 `The answer is 14.`；无权/错凭据无副作用；日志/事件/hash 表无明文 secret；hash 表 0600、状态目录 0700 | 修正实现后重跑；不把 mock 当真实 | 真实二进制不可用或需改只读仓即停 |
| P4 | 回归与证据交付 | `cargo test --all-targets`（若环境阻塞则逐套件并如实记录）；`cargo test --test foundation_main_path foundation_http_chat_real_tentacle_caller_key_and_real_tuck_gate -- --ignored`；`existing security_gate/tuck_gate/execution_gate/replay_guard/tentacle_caller_key*`；新文件 `rustfmt --check`；`git status --short` | 相关套件 exit 0；未验证项如实列明 | 记录真实红/阻塞，不改绿 | 不 commit/push/merge |

## 3. 改动文件范围

- `anaphase-helix/src/bin/up.rs`：凭据供给/hash 表、`--caller-keys`、工具目录预检、Tuck 认证预检、就绪门与退出码。
- `anaphase-helix/src/identity_prompt.rs`：记录 Tentacle 鉴权拒绝事实（仍保留具名降级）。
- `anaphase-helix/src/foundation_entry.rs`：`/v1/chat` 早期鉴权拒绝，前置到父任务/Tuck/Mind/LLM 之前。
- `anaphase-helix/tests/up_fail_closed.rs`：非真实服务的凭据/状态目录 fail-closed 回归。
- `anaphase-helix/tests/up_tool_catalog_e2e.rs`：真实 `up` + 真实 Tentacle + 真实 Tuck gate + 真实 Anaphase `/v1/chat` E2E。
- `anaphase-helix/ci/baseline.toml`：如行预算必要，仅登记本次实测增量与理由（不手改 `ratchet.gen.toml`）。
- 项目目录：本计划、`evidence/default-switch-2/*` 原始日志、一页证据卡 `REPORT-default-switch-2-up-tool-catalog-2026-12-30.md`。

## 4. 不做 / 后置

不做 Critical 审批/续接客户端集成、真实审计/模型、非空 Mind 记忆、governance/SIGTERM、默认 runtime 切换、旧内核归档、`up` 之外新产品面、自动打开浏览器；不删除/弱化既有断言；不修改只读仓；不碰 live/真实凭据。

## 5. 交付

本地工作树交付（不 commit/push/merge）；一页证据卡含命令/exit code、关键行号、测试读数、红队（错误 key/空 key/Tuck 401/secret 扫描/权限过宽状态目录/hash 表无明文）、未验证项、`git status --short`；原始日志落 `evidence/default-switch-2/`。
