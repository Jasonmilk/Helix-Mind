# 默认切换封口 3a 验收：凭据暴露收边、空表早期拒绝、ADR 指针与非空真实 Mind 记忆（2026-12-31）

- **状态**：`ACCEPTED_AND_MERGED`（2026-12-31；Anaphase 侧 3a：三项收边 + 非空真实 Mind 记忆；**3b 真实审计/模型不在本单**；默认 runtime 仍为 legacy，旧内核未归档；未部署、未 push）
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **合入**：`anaphase-helix rs@845e984`（6 files，+908 / −96；基线 `90677c0`）。只读五仓未改且 clean：`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind ff55274`（本记录提交前）、`Cellrix 567e416`、`FlowModus 94d5f22`。
- **范围核对**：只改 `anaphase-helix`：`src/bin/up.rs`、`src/identity_prompt.rs`、`ci/baseline.toml`、两份 ADR、`tests/up_tool_catalog_e2e.rs`；无未跟踪文件；未改 Tuck/Tentacle/Helix-Mind/Cellrix/FlowModus、未碰安全总账、未碰 live/真实凭据。

## 独立验收

1. **全部真实 E2E（lead 独立复跑）**：`cargo test --test up_tool_catalog_e2e -- --ignored --nocapture --test-threads=1` → **exit 0，8 passed（11.41s）**。[日志](assets/default-switch-3a-2026-12-31/lead-independent-rerun/lead-ds3a-up-e2e.log)
   - A1：真实 `up` 启动真实 Tentacle/Tuck/Mind/FlowModus/Cellrix/Anaphase；direct env 与 operator `_FILE` 两种来源的包装器审计均观测到 **Tuck/Mind/FlowModus/Cellrix 子进程 `key_unset` + `file_unset`**；真实 Anaphase 工具调用返回 `The answer is 14.`；Cellrix WebUI `/state` 正常，且同进程组内 `anaphase --mode stdio` 子进程存活。
   - A2：真实空 caller-key 表 Tentacle 下 `/v1/chat` 返回 **503**，detail 含 `tentacle_caller_key_rejected` 与 `GATE_AUTH_UNAVAILABLE`；事件 0、LLM/audit/Tuck audit 无新增、Tentacle 无 `execute tool=`、secret/`Bearer ` 扫描干净。
   - B：真实 `helix-mind-cli` 的 `Remember` 写入后，真实 gRPC Query 返回非空节点；真实 Anaphase `/v1/chat` 的 `memory_node_ids`、`memory.nodes>=1`、journal `memory_observed.node_ids` 与合成 LLM 收到的 prompt body 均包含该真实节点 id。lead 独立复跑得到 direct `node_id=408ae46d-4215-4c8e-a4e8-cd46b24252bb`、file `eade5c5d-b925-4733-9c38-d4bacb907b0d`，均出现在 response memory_node_ids 与 journal observed node_ids（另详见日志）。[db-agent 交付报告](assets/default-switch-3a-2026-12-31/REPORT-default-switch-3a-fixes-and-nonempty-mind-memory-2026-12-30.md) 的早先 node id `f4804353-…`/`a3eed89f-…` 为不同随机数据目录运行结果。
2. **fail-closed 专项**：`cargo test --test up_fail_closed` → **exit 0，5 passed**。[日志](assets/default-switch-3a-2026-12-31/lead-independent-rerun/lead-ds3a-fail-closed.log)
3. **identity 分类器单测**：`cargo test --lib identity_prompt::tests` → **exit 0，4 passed**（空表正例、普通 `Unavailable` 负例、小写负例）。[日志](assets/default-switch-3a-2026-12-31/lead-independent-rerun/lead-ds3a-identity-unit.log)
4. **相关回归与既有真实 E2E**：`tentacle_caller_key` 6、`security_gate` 15、`tuck_gate` 3、`execution_gate` 3、`replay_guard` 7、`tentacle_caller_key_e2e --ignored` 1、`foundation_main_path` mock 5 passed / 1 ignored、真实 `/v1/chat` E2E 1 passed；全部 exit 0。[日志目录](assets/default-switch-3a-2026-12-31/lead-independent-rerun/)
5. **静态门**：`git diff --check` exit 0；`python3 ci/check_line_budget.py --root .` exit 0（PASS ratchet held；既有 8 条 past-due waiver/343 长行 advisory 仍在）；修改测试文件 `rustfmt --check` exit 0。`up.rs`/`identity_prompt.rs` 全文件 rustfmt 在基线即不通过，本单未重排无关历史行。[行预算日志](assets/default-switch-3a-2026-12-31/lead-independent-rerun/lead-ds3a-line-budget.log)
6. **未运行全量 all-targets**：按 Accountable/GM 指示及 `DEBTS.md` 已登记的“Anaphase 全量测试启动耗时”工程债（本机约 50 分钟），本卡不做测试重构；本轮以相关回归 + 新增真实 E2E 作为独立验证，不声称全量 all-targets 在最终工作树重跑过。

## 代码抽验

1. **A1 凭据暴露收边**：`up` 在启动任何子进程前清除自身两个 caller-key 环境变量（`src/bin/up.rs:371` 起），`Tentacle`/`Tuck`/`Mind`/`FlowModus`/Cellrix 的每个 `Command` 都显式 `without_caller_key_env`（`:355` 起、`:558`、`:596`、`:657`、`:692`、`:772`、`:852`）；Anaphase 直接启动、Cellrix WebUI `--exec`、菜单 cockpit `--exec` 全部改经 0700 启动器。启动器（无 secret，仅读取 0600 凭据文件，`$(cat ...)` 后只 export 给 Anaphase 并 `unset _FILE`）与凭据文件只在 Tentacle 目录探测和 Tuck 认证预检都通过后写（`:629` 起）；预检失败路径不留新明文凭据（E2E 断言 `anaphase-caller-credential` 不存在）。E2E 包装器实测四类无关子进程均无 key/_FILE 环境变量；生成 key 场景仅允许受保护凭据文件含明文，扫描其余整棵树、日志、hash 表、启动器均无 secret。
2. **A2 空表分类**：`src/identity_prompt.rs:45` 的 `is_tentacle_auth_rejection()` 精确匹配 `Unauthenticated:`、`PermissionDenied:`、`Unavailable: GATE_AUTH_UNAVAILABLE` 前缀，`:99` 用于 auth-failure 置位；原有 `/v1/chat` parent 校验后、Tuck/Mind/LLM/audit/tool 前的 503 路径未变。普通 `Unavailable: transport error` 与小写前缀单测为假；真实空表 E2E 证明 503 零副作用。
3. **A3 ADR**：`ADR-0011`/`ADR-0012` 顶部各加历史/已被取代说明，指向 default-switch-2/3a 现行 fail-closed 语义，正文未改写；状态行保留历史正文说明。
4. **B 非空真实 Mind 记忆**：两轮（direct env、`_FILE`）均启动真实 `helix-mind-cli`（独立临时数据目录/随机端口），用真实 `GrpcMindAdapter::remember_node` 写入唯一标记节点并经真实 Query 确认返回；真实 Anaphase `/v1/chat` 结果三处（响应 `memory_node_ids`、journal `memory_observed.node_ids`、模型 prompt）同时包含真实 node id 与 marker。未 mock Mind，未改 Helix-Mind 代码；本单的 LLM/安全 audit 仍为本地合成契约替身（3b 范围）。
5. **范围/无越界**：只读五仓 clean；`Cargo.toml`/`Cargo.lock` 未改；无新增依赖；未改 `foundation_entry.rs`（复用既有早期 503 路径）。

## 非阻断边界 / 后续注记

- **受保护凭据文件保留**：`state_dir/anaphase-caller-credential`（0600，父目录 0700）在 `up` 正常退出后保留，供 WebUI/cockpit 后续 `--exec` 启动器读取；下一次 `up` 会覆盖。它只防 group/other 访问，**同账户进程仍可读**（属既有本机威胁模型边界）；启动器写入完成后的失败或正常退出不清理该文件。`up` 生成 key 落盘口径已由 default-switch-2 的“仅内存 + hash 表”改为目标卡 3a 允许的“受保护凭据文件 + hash 表”，报告已披露。
- **环境审计覆盖**：真实 E2E 的包装器审计覆盖 Tuck/Mind/FlowModus/Cellrix 四类；Tentacle 子进程的两变量由代码显式 `env_remove`（`up.rs` Tentacle Command），未单独做 wrapper 环境审计。Anaphase 经启动器后确有 caller key（工具调用/真实 Mind 路径验证），但未对 Anaphase 自身环境做“key 必在”的独立捕获。
- **3b 仍待真实后端**：本卡没有接真实审计/真实模型；LLM 与安全 audit 仍为本地合成替身。真实后端需 Accountable 提供可达端点/凭据引用，未具备前不宣称 3b。当前本机 `reasoning_endpoint` 的 127.0.0.1:8080 无监听、无安全审计 URL/服务（此前已记录）。
- **未重测范围**：全量 `cargo test --all-targets` 未重跑（测试耗时工程债已登记，见 [DEBTS.md](../helixECO/DEBTS.md)）；默认 legacy runtime `/v1/chat` 未单独重测（真实 E2E 显式走 foundation）；菜单 cockpit 的真实 TTY 交互未手动驱动（WebUI `serve --exec` 已真实验证同启动器）；`up.rs`/`identity_prompt.rs` 全文件 rustfmt 基线不通过，仅测试文件格式门通过。
- **环境边界**：启动器依赖 `/bin/sh`、`cat`，Unix 文件权限检查为 `cfg(unix)`；其他平台未验证。临时凭据文件与启动器在同账户内仍可被读取（不宣称保护免受同账户恶意进程）。

**结论**：3a 三项收边与“真实 Mind 非空记忆进入真实 Anaphase 主路径”均验收通过并合入；A1 已让 Tuck/Mind/FlowModus/无关 Cellrix 进程不再继承 caller-key 环境变量，A2 真实空表早期 503 零副作用，B 已验证不可由 mock/空节点冒充。未发现新的认证绕过或 secret 泄露路径；3b 真实审计/模型、默认切换与旧内核归档仍未完成。

## 证据归档

- [db-agent 交付报告](assets/default-switch-3a-2026-12-31/REPORT-default-switch-3a-fixes-and-nonempty-mind-memory-2026-12-30.md)、[计划](assets/default-switch-3a-2026-12-31/PLAN-default-switch-3a-fixes-and-nonempty-mind-memory-2026-12-30.md)
- [db-agent 原始证据](assets/default-switch-3a-2026-12-31/evidence/)（命令/exit code、红队、真实 E2E、回归、基线与 rustfmt 记录）
- [lead 独立复跑日志](assets/default-switch-3a-2026-12-31/lead-independent-rerun/)
