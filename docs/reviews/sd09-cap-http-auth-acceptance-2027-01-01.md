# SD-09 验收：CAP HTTP 默认 loopback、未绑定 fail-closed 与显式本地开发模式（2027-01-01）

- **状态**：`ACCEPTED_AND_MERGED`（`anaphase-helix` 合入 `aa00d85`；ADR-0059 已转 Active、ADR-0058 §5 已标部分取代；默认网络暴露关闭，SD-09 签收 FIXED（残余如下）；未接 3b、未切默认、未部署、未 push）。
- **执行 owner**：db-agent；**独立验收 / 合入 / ADR 状态收口 / 残余登记**：lead。
- **目标卡**：[db-agent-handoff-sd09-cap-http-auth-2027-01-01.md](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-sd09-cap-http-auth-2027-01-01.md)
- **合入**：`anaphase-helix rs@aa00d85`（基线 `b98ddf6`；16 files，+1319 / −58；包含 lead 的 ADR-0059 Active、ADR-0058 §5 部分取代更正块、索引与 line-budget pit 收口）。只读五仓未改且 clean：`Cellrix c970462`、`helix-tentacle 7c94999`、`Tuck b2389ce`、`helix-mind 297d804`、`FlowModus 94d5f22`。

## 交付内容（已复核）

- **默认安全监听**：启用 CAP HTTP 时默认 `127.0.0.1:<cap_http_port>`；`ANAPHASE_CAP_HTTP_BIND` > `cap_http_bind` 配置 > 默认值，仅接受 IP 字面量；非法值/非回环+未鉴权组合启动前 fail-closed；日志打印实际地址，不再打印 `0.0.0.0` 默认。
- **未绑定 fail-closed**：未绑定态除 `/v1/health` 与 loopback 上的 `/v1/bind/*` 外全部 401，包含 `/v1/chat`、`/v1/approvals/resume`、`/v1/model-preference`、snapshot/sessions/events/runtime 等；缺失/不可读/损坏身份文件只按未绑定处理，不回退 open；不因 Tuck 可达/下游异常自动信任或自动绑定。已绑定态现有 HMAC bearer 语义不变。
- **显式本地开发未鉴权模式**：`cap_http_allow_unauthenticated` / `ANAPHASE_CAP_HTTP_ALLOW_UNAUTHENTICATED` 显式开启，仅 loopback；启动 `WARN` 明示未鉴权 + 实际绑定地址 + 非安全配对；`/v1/health` 新增独立 `cap_http_access`（bind/loopback/mode/bound/warning），不改变 Tuck `governance`。非回环 + 未鉴权在启动前拒绝（任何来源组合），无暗开路径。
- **`up` 兼容口径**：当前无配对客户端；`up` 只对**主 Anaphase 进程**显式注入 loopback 本地开发未鉴权 env，并从自身环境移除同名变量，相关子进程不继承；启动输出明确“非安全配对”；非 loopback 配置 fail-closed。默认 legacy 与 opt-in Foundation/WebUI 真实 E2E 均通过。
- **`/v1/bind/` 最小约束**：已绑定时 `/v1/bind/*`（status/start/confirm）必须当前有效 bearer；未绑定且监听非 loopback 时 `/v1/bind/*` 一律 403 `bind_requires_loopback`；`start` 已存在有效 pending 返回 409 `pairing_already_pending` 且不覆盖原 code；过期 pending 才可替换；并发 start 仅一个成功。显式解绑仍为人工删除/更换身份文件并重启（ADR 记录，无自动解绑）。
- **ADR**：新增 ADR-0059 并由 lead 转 **Active**；ADR-0058 §5 保留原句并就地加 `⚠️ 部分取代（2027-01-01，ADR-0059）` 更正块，§6 加后续指针；索引 0058 标部分取代、0059 标 Active。
- **行预算**：`SD-09` pit、`src/http_auth.rs` seed 136、bind fix 25、config cap 39、lib cap 9、main/up 归因、up split 711→744、src split 2846→3045；未手改 `ci/ratchet.gen.toml`。

## 独立复跑（lead，2027-01-01）

- `cargo test --lib` → **401 passed / 0 failed**
- `cargo test --bin up` → **17 passed / 0 failed**
- `cargo test --test cap_http_auth` → **9 passed / 0 failed**（真实 `anaphase` 进程 + 本地 HTTP 矩阵）
- `cargo test --test up_fail_closed` → **9 passed**
- `cargo test --test health_probe_cache` → **3 passed**
- `cargo test --test model_preference_http` → **3 passed**
- `cargo test --test foundation_main_path` → **5 passed / 1 ignored**
- `cargo test --test ci_line_budget` → **19 passed**
- `cargo test --test up_tool_catalog_e2e -- --test-threads=1` → **2 passed / 14 ignored**
- 真实 ignored E2E（exact）：`up_real_stack_operator_caller_key_tool_catalog_and_numbers_success` → **1 passed**；`up_foundation_opt_in_webui_real_stack_and_chrome_approval_e2e` → **1 passed**
- `ci/check_line_budget.py --root .` → exit 0；`ci/check_adr_refs.py` → exit 0（511 处）；`ci/check_ci144_profile.py` → exit 0；`git diff --check` → exit 0；新文件 `rustfmt --check` → exit 0。
- 按目标卡/ GM 指令**未重跑** 1377s `ci/check_guards.py` 全量或 Cellrix 全 workspace 全量；本项目只跑受影响测试。
- 复跑后孤儿进程扫描未发现本次新增（仅保留更早遗留的 `cellrix-cli` 进程）。

## 残余风险与边界（不得误读为“安全配对完成”）

1. **没有配对客户端、没有真实 up/Cellrix 认证**：`up` 默认以显式 **loopback 本地未鉴权开发模式**启动主 Anaphase；这是本机开发方便选择，启动日志与 health 明确 WARN。真正的 up/Cellrix 绑定凭据/签名客户端/TLS/远程部署另立后续卡。
2. **本地配对窗口**：未绑定且监听 loopback 时，本机同用户/同机进程仍可调用 `/v1/bind/start` 获取 response 中 pairing code 并 confirm（一次性、600s 过期）；当前无更强本机用户/进程认证。非回环绑定下未绑定态 `/v1/bind/*` 返回 403（不允许远程抢绑）；绑定后重绑需要当前有效 bearer。
3. **`/v1/health` 始终免鉴权**：仍会触发 Tuck gate 探针/审计（既有小债）；新增的 `cap_http_access` 仅展示认证状态，不改变 Tuck `governance` 事实源。
4. **默认绑定不等于威胁模型完成**：本机 loopback 未鉴权开发模式仍可被同机进程访问；不得据此宣称 remote/生产安全。SD-09 的“默认 0.0.0.0 + 未绑定 open”网络暴露面已关闭，残余按本验收记录与 ADR-0059 登记。
5. **未实现未来治理分级**：按 GM 建议，已将“无经 B17 真探针验证的 Tuck 时，默认禁止交易/资金/高危不可逆/外发敏感任务，仅允许普通低风险本地/测试”登记为独立后续安全项 **SD-10**（不阻塞当前本机里程碑；未来接入交易/高敏场景时实现，B17 真探针必须验证真路由+有效凭据+审计真实增长，不能只看端口）。

## 关联状态

- 安全总账：`SD-09` 由 OPEN 更新为 **FIXED（默认网络暴露关闭；本地 loopback 开发模式与 health 免鉴权残余已披露）**；新增 **SD-10 OPEN（未来治理分级，不实现）**。见 [SECURITY-DEBTS](/Users/jason/Developer/Jasonmilk/helix-mind/docs/helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md)。
- **后续编号补记（2027-01-01，验收后）**：真实 `up`/Cellrix CAP HTTP 配对鉴权客户端未实现，独立登记为 **SD-11 OPEN**，不包含在 SD-09 FIXED 内；见 [SECURITY-DEBTS](/Users/jason/Developer/Jasonmilk/helix-mind/docs/helixECO/SECURITY-DEBTS-callerverify-2026-12-29.md)。
- 验收时本轮新提交 `anaphase-helix aa00d85` 与 `helix-mind 18008ac` 未 push；其后已按 Accountable 授权推送（六仓本地与 `origin/rs` 一致，详见路线记录）。默认 runtime 仍 legacy，3b 仍待真实端点/凭据/预算。
