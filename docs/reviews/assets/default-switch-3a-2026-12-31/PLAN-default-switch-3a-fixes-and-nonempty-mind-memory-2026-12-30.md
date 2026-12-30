# PLAN · default-switch-3a：凭据暴露面收边、空表早期拒绝、ADR 指针、非空真实 Mind 记忆（2026-12-30）

依据：`db-agent-handoff-default-switch-3a-fixes-and-nonempty-mind-memory-2026-12-30.md` + `JW-Zen 工程哲学-v4.md`。
基线已核对：`anaphase-helix 90677c0`、`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind ff55274`、`Cellrix 567e416`、`FlowModus 94d5f22` 均 clean；唯一可写 `anaphase-helix`。

## P0 事实与约束确认（先做）

- 读验收 `helix-mind/docs/reviews/default-switch-2-up-tool-catalog-acceptance-2026-12-30.md`、ADR-0011/0012、`up.rs`、`identity_prompt.rs`、`foundation_entry.rs`、真实 Mind 二进制与 gRPC 契约。
- 判据：以上材料读完；不改只读五仓、不改安全总账、不碰 live/真实凭据；发现需改只读仓即停并报告。
- 命令：`git -C <repo> status --porcelain`、`git -C <repo> rev-parse --short HEAD`。
- 阈值：六仓 HEAD 与卡一致且只读五仓 dirty=0。处置：不符即停。

## P1 A1 凭据环境暴露面收边（Anaphase `up.rs` + 测试）

- 设计（事实单源）：凭据只供给一处；`up` 读取/生成后立即从自身进程环境移除 `ANAPHASE_TENTACLE_CALLER_KEY` / `ANAPHASE_TENTACLE_CALLER_KEY_FILE`，所有子进程显式 `env_remove` 两变量；Anaphase 统一经受控启动包装器注入（直接守护进程与 `cellrix-cli --exec` 的 cockpit/WebUI 路径共用同一包装器）。state dir 0700 内：包装器 0700、凭据文件 0600、服务端 hash 表 0600 且无明文；secret 不进命令行/仓库/日志/事件。
- 判据：
  1. `up` 自身进程 env、Tuck/Mind/FlowModus/Cellrix WebUI 进程 env 均无两个 caller-key 变量；
  2. 真实 Anaphase（direct + Cellrix `--exec` 拉起）进程 env 有 caller key，真实 `/v1/chat` 工具目录/工具执行仍成功；
  3. 除 0600 受保护凭据文件外，临时目录/日志/事件/配置/hash 表无明文 secret；包装器/命令行无 secret；`Bearer ` 0 命中；
  4. 既有 fail-closed（空/非法/双源冲突/0644 key 文件/0755 state dir）保持红/绿不变。
- 测量命令：新增真实 E2E（`cargo test --test up_tool_catalog_e2e -- --ignored --nocapture --test-threads=1` 或新测试文件 `--nocapture`）+ 进程 env 审计（Tuck/Mind/FlowModus 包装器捕获环境 + `ps eww` 审计 up/Anaphase/Cellrix）。
- 阈值：以上断言全部通过；既有 `up_fail_closed` 5/5。处置：任一继承或泄露即修实现，不放宽断言。停止线：需要改 Cellrix/Tuck/Mind 才能隔离则停报告。

## P2 A2 空 caller-key 表早期拒绝（identity_prompt + 真实 E2E）

- 设计：`identity_prompt` 的认证失败分类新增精确前缀 `Unavailable: GATE_AUTH_UNAVAILABLE`（仅此具名消息；普通 `Unavailable:`/不可达保持既有 degraded）；`foundation_entry` 在 parent 校验后、Tuck/Mind/LLM/audit/tool 前返回 503 `tentacle_caller_key_rejected`。
- 判据：真实 Tentacle 空 caller-key 表（`keys: []`）下，真实 Anaphase `/v1/chat` 返回 503、detail 含 `tentacle_caller_key_rejected` 与 `GATE_AUTH_UNAVAILABLE`，事件文件 0、LLM/audit/Tuck/工具副作用 0；普通不可达/Unavailable 不被误分为认证失败。
- 测量命令：新增 ignored 真实 E2E + 定向单测；`cargo test --test <new> -- --ignored --nocapture`。
- 阈值：断言全过。处置：误伤普通 degraded 即缩小匹配到精确前缀并复测。

## P3 A3 ADR superseding 指针

- 设计：仅改 `ADR-0011`、`ADR-0012` 顶部状态区，加简短历史/superseding 说明，指向 default-switch-2 fail-closed `up` 与 default-switch-3a 凭据收边；历史正文不改。
- 判据：两文件顶部均有说明；`git diff` 不触碰正文段落；`git diff --check` exit 0。

## P4 B 非空真实 Mind 记忆（真实 Mind 二进制 + 真实 Anaphase `/v1/chat`）

- 设计：测试启动真实 `helix-mind-cli`（隔离临时 config/数据目录/端口），用 `GrpcMindAdapter::remember_node` 经真实 `Remember` RPC 写入至少一个唯一标记记忆节点；先用真实 Mind `query` 证明返回非空且含该节点 id；再启动真实 `up`/真实 Anaphase `/v1/chat`（LLM/安全审计/FlowModus/Tentacle/Tuck 延续 default-switch-2 本地合成契约替身口径；Mind 必须真实，不用 mock），调用 `/v1/chat` 后断言响应 `memory_node_ids` 含真实节点 id、`memory` 摘要含该节点、journal 的 `memory_observed.node_ids` 含该节点、模型请求上下文含该节点内容/标记（若 prompt 注入路径支持）。
- 判据：上述四项客观读数；若某个字段结构不同，以真实返回为准并记录；不得弱化既有断言或改 Mind 产品代码。
- 测量命令：新增 ignored 真实 E2E，保存原始日志；`cargo test --test <new> -- --ignored --nocapture --test-threads=1`。
- 阈值：exit 0，真实 Mind 查询非空节点 id 与 Anaphase 主路径读数一致。处置：若需要改 `helix-mind` 才能满足，停止报告。

## P5 验证、预算与交付

- 命令：新测试（真实 E2E + 定向）、相关既有回归（`up_fail_closed`、`up_tool_catalog_e2e`、`tentacle_caller_key`、`security_gate`、`tuck_gate`、`execution_gate`、`replay_guard`、`tentacle_caller_key_e2e`、`foundation_main_path` mock+real）、`rustfmt --check` 新文件、`git diff --check`、`python3 ci/check_line_budget.py --root .`。
- 阈值：全部 exit 0；行预算 PASS（`ci/baseline.toml` 按实测更新，不改生成 ratchet）；证据卡一页含命令/exit code/关键行号/红队/未验证项/`git status --short`。
- 边界：不 commit/push/merge；不做默认 runtime 切换、Critical 客户端、governance/SIGTERM、旧内核归档、真实审计/模型后端（3b）；全量 all-targets 视耗时，不以耗时弱化断言。
- 停止线：需改只读仓、需真实付费/生产凭据、或无法真实证明非空 Mind 记忆时停并如实报告。
