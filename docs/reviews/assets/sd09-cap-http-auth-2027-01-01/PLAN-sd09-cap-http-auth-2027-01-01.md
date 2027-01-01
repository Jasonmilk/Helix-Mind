# 计划：SD-09 CAP HTTP 默认安全边界（2027-01-01）

## 0. 目标与边界

按 `/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-sd09-cap-http-auth-2027-01-01.md` 关闭 Anaphase CAP HTTP 默认 `0.0.0.0` + 未绑定放行的网络暴露面：

- 基线 `anaphase-helix@b98ddf6`（已实测 clean）；唯一可写仓 `anaphase-helix`。只读仓 `Cellrix`、`helix-tentacle`、`Tuck`、`helix-mind`、`FlowModus` 不改；不 commit/push/merge。
- 不实现完整配对客户端、不宣称“up 安全配对完成”、不切默认 runtime、不接 3b、不改 428/审批/偏好业务语义（仅未绑定认证拦截）、不改 ADR-0058 Active 正文、不重跑 1377s `ci/check_guards.py` 全量或 Cellrix 全 workspace 全量。
- JW-Zen：先取证/先红后绿；真实进程/本地 HTTP 优先；fail-closed；不删断言/不放宽门禁；不打印密钥/pairing secret/Authorization；行预算先登记 pit/seed/额度，不手改 `ratchet.gen.toml`。

## P1：合同先行 — ADR-0059 Draft（不改 ADR-0058）

- 新增 `docs/decisions/ADR-0059-cap-http-bind-and-unbound-auth.md`（状态 `Draft`），索引 `docs/decisions/README.md` 同步 Draft 行。
- 记录：默认监听 `127.0.0.1:<cap_http_port>`；显式绑定字段/env 与合法 IP 限制；未绑定态除 `/v1/bind/*`（仅 loopback）与 `/v1/health` 外 401；`verify_bearer` 未绑定 fail-closed；显式本地开发未鉴权模式（默认关闭、仅 loopback、非回环组合 fail-closed 拒绝、启动 WARN、health 独立 `cap_http_access` 状态且不冒充 Tuck `governance`）；`up` 仅对主 Anaphase 进程显式启用该模式、启动输出不得称已配对；`/v1/bind/start|confirm` 已绑定时必须当前有效 bearer 认证、未绑定非回环拒绝、重复 start 保留有效 pending；显式解绑仅人工操作（删除/更换 bind 身份文件并重启）；残余边界（无配对客户端、up 为本地开发未鉴权模式）。
- 验收后由 lead 转 Active 并补 ADR-0058 §5 部分取代指针；本卡不动 ADR-0058 正文。

## P2：单一解析面 — CAP HTTP 访问配置（新模块 + config 字段）

- 新增 `src/http_auth.rs`（`pub mod http_auth;`）集中所有绑定/认证模式解析，避免 main/up 各写一份：
  - `AnaphaseConfig` 追加 `cap_http_bind: Option<String>`（IP 字面量，缺省 `127.0.0.1`）与 `cap_http_allow_unauthenticated: bool`（缺省 false），均 `#[serde(default)]`；同步 `Default` 与 config 测试构造。命名常量：默认绑定、env 名 `ANAPHASE_CAP_HTTP_BIND` / `ANAPHASE_CAP_HTTP_ALLOW_UNAUTHENTICATED`。
  - 解析优先级 env > config > 默认；只接受 IP 字面量（不做 DNS 解析），非法值具名失败 `cap_http_bind_invalid`；布尔 env 只接受明确真/假值，其余具名失败（fail-closed，不静默忽略）。
  - 非回环 IP + 未鉴权 opt-out 任何来源组合一律拒绝（`cap_http_unauthenticated_non_loopback_refused`），不提供暗开路径；loopback 判定用 `IpAddr::is_loopback()`。
  - 返回 `ResolvedCapHttp { bind: SocketAddr, ip, loopback, mode: BearerWhenBound/UnauthenticatedLocalDev }`、启动 WARN 文本、health 独立状态 JSON 生成函数，供 main/up/health 共用。
- 判据：模块单测覆盖默认 loopback、显式非回环、env 覆盖、非法 IP/布尔、非回环+opt-out 拒绝、`::1` 合法、默认关闭。

## P3：服务端硬边界 — 默认安全监听 + 未绑定 401 + bind 最小约束

- `src/bind.rs`：
  - `verify_bearer` 未绑定返回具名错误（不再 `Ok(())`）；已绑定校验语义（device/±60s/一次性 nonce/HMAC）不变；错误不含秘密。
  - `load` 区分 loaded/missing/invalid，缺失/不可读/损坏均只得到未绑定态（由 401 兜底），不自动 open、不因 Tuck/下游状态自动信任或解绑；启动日志可说明未绑定/无效但不打印文件内容/秘密。
  - `start` 若存在未过期 pending 则返回 `pairing_already_pending` 并保持原 pending 不变；过期 pending 才可替换；并发由现有 Mutex 串行化。`confirm` 成功后清除 pending 并持久化；显式解绑仍只靠人工删除/更换身份文件并重启。
- `src/main.rs`：
  - 使用 `http_auth::resolve` 决定实际监听地址，默认 `127.0.0.1:<port>`；解析/危险组合失败在启动早期具名报错退出非零。
  - 认证中间件：
    - `/v1/health` 永远免鉴权（输出新增独立 `cap_http_access` 对象：bind、loopback、mode、bound、warning；`governance` 仍只由既有 B17 逻辑决定）。
    - `/v1/bind/*`：未绑定且实际绑定为 loopback → 放行；未绑定且非 loopback → 403 `bind_requires_loopback`（fail-closed，不允许网络抢绑）；已绑定（无论模式）→ 必须当前有效 bearer，否则 401。
    - 其他所有路径：显式本地开发未鉴权模式放行；否则必须 bearer；未绑定 undefined/缺失/损坏 → 401（body 含 `bound:false`，无秘密）；已绑定无效/缺失 → 401（`bound:true`）。
  - 启动日志：正常打印实际监听地址与 bound/unbound；显式本地开发模式打印 `WARN`，清晰含“未鉴权 + 绑定地址 + 本地开发模式/不代表已配对”。无路径读取 Tuck 来信任请求。
  - `/v1/bind/start`、`/v1/bind/confirm` 对错误返回合适非 2xx（pending 冲突 409、校验失败 400），成功 200；不输出秘密日志。
- 判据：绑定态验签、缺失/损坏文件 401、Tuck 可达不自动信任、非回环未绑定 401、重绑需认证、重复 start 不覆盖。

## P4：`up` 仅主进程显式启用本地未鉴权开发模式

- `src/bin/up.rs`：
  - 读取/解析（复用 `http_auth`）主 Anaphase 的 CAP HTTP 绑定；`up` 策略是为主 Anaphase 显式启用 loopback 本地未鉴权开发模式：若解析绑定非 loopback，`up` 在启动前具名 fail-closed（`up_cap_http_local_dev_requires_loopback`），不暗开非回环无鉴权。
  - 启动早期从 `up` 进程移除两个 CAP HTTP env，避免污染 Tentacle/Tuck/Mind/FlowModus/Cellrix/驾驶舱等无关子进程；仅在主 Anaphase 的 `Command` 上 `.env(ALLOW_UNAUTH, "1")` 与显式 `.env(BIND, resolved_ip)`（经 Anaphase-only launcher exec 继承）。
  - 启动输出明确区分“loopback 本地未鉴权开发模式（非安全配对）”与真正绑定认证；不得宣称已配对/已安全绑定。
  - 默认 legacy 与显式 Foundation/WebUI 路径不回归；TUI/stdio Anaphase 不继承该 env。
- 判据：`up` helper 单测验证 env 只挂在主命令、非回环拒绝；既有真实 `up` E2E（默认 legacy、opt-in Foundation/WebUI）通过。

## P5：验证矩阵（GM：只跑受影响测试）

- 新增 `tests/cap_http_auth.rs`（真实 `anaphase` 进程 + 本地 HTTP）覆盖：
  1. 默认仅 loopback + 未绑定：`/v1/health` 200、`/v1/bind/status` 200 bound=false、其余敏感端点（`/v1/runtime/info`、`/v1/chat`、`/v1/approvals/resume`、`/v1/model-preference`、snapshot/sessions 等代表路径）401，401 body 无秘密。
  2. 显式非回环（`0.0.0.0`）未绑定：启动成功、日志实际地址、敏感端点 401、health `cap_http_access.loopback=false`、`/v1/bind/start|status` 403 `bind_requires_loopback`。
  3. 缺失 bind 文件与损坏/不可读 bind 文件：均未绑定 401、不 open、启动有告警（如有）。
  4. 绑定态：无/错/重放 bearer 401，有效签名 200；`/v1/bind/start|confirm` 无认证 401，携带当前有效 bearer 才可重绑；`/v1/health` 仍免鉴权。
  5. 显式 loopback opt-out（配置字段与 env 各覆盖）：`WARN` 启动日志含未鉴权+bind 地址；`/v1/health` `cap_http_access.mode=unauthenticated_local_dev` + warning，`governance.state` 仍为 ungoverned（不冒充 governed）；受保护路由无需 bearer 可访问。
  6. 无 opt-out 未绑定 401（同 1/3 显式断言）；非回环+未鉴权组合（配置/env 两种）进程非零退出、具名错误、未监听。
  7. Tuck 可达不自动信任：配置指向本地可达 stub，未绑定敏感路由仍 401、bind 状态仍未绑定。
  8. `/v1/bind/start` 重复/并发：有效 pending 存在时重复 start 返回 409 `pairing_already_pending`，原配对码仍可 confirm（未被覆盖）；未绑定 loopback start+confirm 正常。
  9. 显式 opt-out 下未绑定 loopback 的 bind 流程可用；已绑定后 bind 端点重新要求 bearer。
- 更新既有受影响测试夹具：需要本地未鉴权 HTTP 的测试进程显式带 env（不删断言、不放宽断言），其余保持默认 401 期望。
- 命令（`export PATH="$HOME/.cargo/bin:$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"`）：
  - `cargo test --lib`（含 bind/http_auth 单测）
  - `cargo test --bin up`
  - `cargo test --test cap_http_auth`
  - `cargo test --test up_fail_closed`
  - `cargo test --test health_probe_cache`
  - 受影响 HTTP 集成：`foundation_main_path`、`model_preference_http`、`up_tool_catalog_e2e`（非 ignored，及必要 ignored 中真实默认 legacy / opt-in Foundation/WebUI 项）
  - `cargo check --all-targets`
- 判据：上述命令全部 exit 0，新增矩阵测试全过；不得以放宽旧断言换绿。

## P6：登记、门禁与证据卡

- `ci/pits.toml` 新增 pit `SD-09`（recorded 2027-01-01，说明 line-budget 登记，不宣称关闭安全债务）；`ci/baseline.toml`：新文件 `src/http_auth.rs` 签 `[[seed]]`，修改的 `src/bind.rs`/`src/main.rs`/`src/config.rs`/`src/lib.rs`/`src/bin/up.rs`（及必要其他文件）用 `[[fix_window]]` 引用 `SD-09`，`src/` split allowance 按实测增量登记；不手改 `ratchet.gen.toml`。
- 门禁：`python3 ci/check_line_budget.py --root .` exit 0；`python3 ci/check_adr_refs.py` exit 0；`git diff --check` exit 0；新增/大改文件 rustfmt 仅局部必要时执行，避免无关重排放大 diff；只读五仓 `git status --porcelain` 为空。
- 交付 `REPORT-sd09-cap-http-auth-2027-01-01.md`：基线、改动文件/关键行号、每条命令/exit code/通过数/原始日志路径、ADR-0059 Draft 摘要、矩阵测试证据、已知边界（无配对客户端/up 本地未鉴权开发模式/非回环未鉴权不支持/health 免鉴权残余/未跑全量 guard）。

## 停止线

- 若必须扩展到 Cellrix 配对客户端、真实配对协议改造、修改其他仓或运行全量 1377s guard/Cellrix 全 workspace：停下报告，不擅自扩大范围。
- 任何测试红若源于旧断言与新安全合同冲突：只在测试夹具中显式选择本地开发模式或适配安全期望，不删除/放宽安全断言；无法区分时保存日志并具名报告。
- 发现非回环未鉴权无法安全约束的实现障碍（如需要更大协议设计）即停下，回到获批方案边界报告。
- 行预算不得用无关格式化/大范围重排规避；不得打印密钥、pairing secret、Authorization 头值。
