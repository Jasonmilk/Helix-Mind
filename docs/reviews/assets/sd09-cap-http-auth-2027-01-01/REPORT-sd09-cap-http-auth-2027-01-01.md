# REPORT：SD-09 CAP HTTP 默认安全边界（2027-01-01）

- 任务卡：`/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-sd09-cap-http-auth-2027-01-01.md`
- 计划：`/Users/jason/Doubao/chats/2026-12-30/new-chat/PLAN-sd09-cap-http-auth-2027-01-01.md`
- 基线：`anaphase-helix@b98ddf6`（唯一可写仓；未 commit / push / merge）
- 只读仓复核（均 clean，0 条 porcelain）：`Cellrix@c970462`、`helix-tentacle@7c94999`、`Tuck@b2389ce`、`helix-mind@297d804`、`FlowModus@94d5f22`
- 原始日志目录：`/Users/jason/Doubao/chats/2026-12-30/new-chat/assets/sd09-cap-http-auth-2027-01-01/db-evidence/`

## 1. 结论

按 handoff 完成最小修复：

- CAP HTTP 默认仅监听 `127.0.0.1:<cap_http_port>`；绑定地址只接受 IP 字面量，可由 `cap_http_bind` 或 `ANAPHASE_CAP_HTTP_BIND` 显式覆盖为其他地址（非回环必须显式选择）。
- 未绑定态不再放行：除 `/v1/health` 与满足本机约束的 `/v1/bind/*` 外，CAP HTTP 全部 401；`verify_bearer` 未绑定返回具名错误；缺失/不可读/损坏 bind 文件均只得到未绑定态（401），不回退 open，不因 Tuck 可达/下游异常自动信任或绑定。
- 新增默认关闭、仅 loopback 的本地开发未鉴权模式（`cap_http_allow_unauthenticated` / `ANAPHASE_CAP_HTTP_ALLOW_UNAUTHENTICATED`）：启动 WARN 明确“未鉴权 + 绑定地址 + 非安全配对”；`/v1/health` 新增独立 `cap_http_access` 可机读状态，不触碰/不冒充 Tuck `governance`；非回环 + 未鉴权任何来源组合一律启动前 fail-closed（`cap_http_unauthenticated_non_loopback_refused`），不提供暗开路径。
- `up` 仅对主 Anaphase 进程显式注入该 loopback 本地未鉴权开发模式（env 只挂在主 Anaphase `Command`，up 启动早期从自身进程清除；非 loopback 配置直接 fail-closed `up_cap_http_local_dev_requires_loopback`）；启动输出明确“loopback 本地未鉴权开发模式（非安全配对）”，不宣称已配对；默认 legacy 与 opt-in Foundation/WebUI 路径通过真实 E2E。
- `/v1/bind/` 最小约束：已绑定时 `/v1/bind/*`（含 `start|confirm|status`）必须当前有效 bearer；未绑定且监听非 loopback 时一律 403 `bind_requires_loopback`；有效 pending 存在时重复/并发 `start` 返回 409 `pairing_already_pending` 且保持原 pending，不覆盖；过期 pending 才可替换；显式解绑仍只人工删除/更换身份文件并重启（ADR 说明，无自动解绑）。
- 新增 **ADR-0059 Draft**：`docs/decisions/ADR-0059-cap-http-bind-and-unbound-auth.md`（索引已同步 Draft）；**未改 ADR-0058 Active 正文**（§5 部分取代/指针留待 lead 验收转 Active 时补）。

## 2. 改动清单（含新文件）

| 文件 | 关键内容 / 行号 |
|---|---|
| `src/http_auth.rs`（新，136 NOCL） | 单一解析面：`DEFAULT_CAP_HTTP_BIND = "127.0.0.1"`（L16）；env 名/具名错误；`CapHttpAuthMode`/`ResolvedCapHttp`；`warning()`（L58）与 `health_access_json()`（L69）；`resolve`/`resolve_with_overrides`（L137/L148）；`resolve_up_local_dev`/`resolve_up_with_overrides`（L157/L174），非回环 fail-closed |
| `src/config.rs` | 新增 `cap_http_bind: Option<String>`（L110，`#[serde(default)]`）与 `cap_http_allow_unauthenticated: bool`（L113，缺省 false）；`Default` 与测试基础 config 同步 |
| `src/bind.rs` | `BindLoadOutcome`（L160）与 `load`（L168）区分 Loaded/Missing/Invalid，不打印秘密；`start` 保留有效 pending 并返回 `pairing_already_pending`（L198）；`verify_bearer` 未绑定返回 Err（L260）；已绑定 HMAC/时间窗/一次性 nonce 语义不变 |
| `src/main.rs` | 启动/建 agent 前先解析校验 bind+auth（L61）；实际监听使用 `cap_http.bind`（L914–918）；WARN 输出（L94–97）；bind load 状态日志（L117–126）；`/v1/health` 插入实时 `cap_http_access`（L560–571）；认证中间件（L878–914）：health 永远开放、绑定时 bind 路由需 bearer、未绑定非回环 bind 路由 403 `bind_requires_loopback`、本地开发模式放行其余路由、否则 bearer/未绑定 401（`bound` 诚实回填）；`/v1/bind/start` 冲突 409、confirm 客户端错误 400；移除固定 `0.0.0.0` endpoint 打印 |
| `src/bin/up.rs` | `apply_cap_http_local_dev_env`（L743）只对主 Anaphase Command 注入 env；启动早期 `resolve_up_local_dev` + 清理 up 进程 env（L843–848）；启动输出 WARN 文案（L969–972）；主 Anaphase spawn 调用（L1205）；单测验证 env 只在主命令且非回环拒绝（L1738 起） |
| `src/lib.rs` | 声明 `pub mod http_auth;` |
| `src/governance_tests.rs` | config 分类测试把 `cap_http_bind` 标为网络边界设置而非 Tuck 治理前置条件 |
| `tests/cap_http_auth.rs`（新） | 9 个测试：纯解析矩阵 + 8 个真实 `anaphase` 进程/本地 HTTP 场景（见 §3） |
| `tests/foundation_main_path.rs`、`tests/up_tool_catalog_e2e.rs`、`tests/up_fail_closed.rs` | 受影响旧测试夹具显式选择 loopback 本地开发模式或清除继承 env；未删除/放宽安全断言 |
| `docs/decisions/ADR-0059-cap-http-bind-and-unbound-auth.md`、`docs/decisions/README.md` | ADR-0059 Draft 与索引 |
| `ci/pits.toml`、`ci/baseline.toml` | 登记 pit `SD-09`；新 seed `src/http_auth.rs` ncloc=136；fix windows：`src/bind.rs` +25、`src/config.rs` cap 31→39、`src/lib.rs` cap 8→9、`src/main.rs`/`src/bin/up.rs` 归因并纳入既有额度；`src/bin/up.rs` split allowance 711→744；`src/` split allowance 2846→3045；未手改 `ci/ratchet.gen.toml` |

`git diff --stat`（tracked 修改，不含 3 个新文件）：`12 files changed, 220 insertions(+), 56 deletions(-)`；新文件：`src/http_auth.rs`、`tests/cap_http_auth.rs`、`docs/decisions/ADR-0059-cap-http-bind-and-unbound-auth.md`。

## 3. 验证证据

环境：`export PATH="$HOME/.cargo/bin:$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"`；所有日志位于上述 `db-evidence/`。

| 命令 | exit | 通过数 | 日志 |
|---|---:|---|---|
| `cargo test --lib` | 0 | 401 passed / 0 failed / 0 ignored | `lib_final.log` |
| `cargo test --bin up` | 0 | 17 passed / 0 failed / 0 ignored | `up_unit_final.log` |
| `cargo test --test cap_http_auth` | 0 | 9 passed / 0 failed / 0 ignored | `cap_http_auth_final.log` |
| `cargo test --test up_fail_closed` | 0 | 9 passed / 0 failed / 0 ignored | `up_fail_closed_final.log` |
| `cargo test --test health_probe_cache` | 0 | 3 passed / 0 failed / 0 ignored | `health_probe_cache_final.log` |
| `cargo test --test model_preference_http` | 0 | 3 passed / 0 failed / 0 ignored | `model_preference_http_final.log` |
| `cargo test --test foundation_main_path` | 0 | 5 passed / 0 failed / 1 ignored（既有 real network） | `foundation_main_path_final.log` |
| `cargo test --test ci_line_budget` | 0 | 19 passed / 0 failed / 0 ignored | `ci_line_budget_test.log` |
| `cargo test --test up_tool_catalog_e2e`（非 ignored） | 0 | 2 passed / 0 failed / 14 ignored | `up_tool_catalog_nonignored.log` |
| 真实 `up` 默认 legacy ignored E2E：`up_real_stack_operator_caller_key_tool_catalog_and_numbers_success --ignored --exact` | 0 | 1 passed | `up_real_legacy_ignored_final.log` |
| 真实 `up` opt-in Foundation/WebUI ignored E2E：`up_foundation_opt_in_webui_real_stack_and_chrome_approval_e2e --ignored --exact` | 0 | 1 passed | `up_foundation_webui_ignored.log` |

新增 `tests/cap_http_auth.rs` 矩阵覆盖（真实进程 + 本地 HTTP）：

1. `resolution_matrix_defaults_and_fail_closed_combinations`：默认 loopback、显式非回环、`::1`、env 覆盖配置、非法 IP/布尔、非回环+opt-out 拒绝、up 非回环拒绝。
2. `default_is_loopback_and_unbound_protected_routes_401_without_secrets`：启动日志实际 `127.0.0.1:<port>`、无 `0.0.0.0`；健康/绑定状态开放；GET/POST 敏感路由（runtime/info、agent snapshot/events、sessions、lodestone、periods、model-preference、chat、approvals/resume、sessions/rename）全部 401，body `bound:false` 且不含 `apv_`/handle；`cap_http_access` 字段完整；`governance.state=ungoverned`。
3. `explicit_non_loopback_unbound_is_401_and_bind_endpoints_refuse_remote_window`：`0.0.0.0` 显式启动成功且日志实际地址；敏感路由 401；health `loopback:false`；`/v1/bind/status|start|confirm` 403 `bind_requires_loopback`。
4. `missing_and_corrupt_bind_files_are_unbound_401_never_open`：缺失与损坏身份文件均 401 不 open；损坏日志含 `bind_state_invalid`；`/v1/bind/status` bound=false。
5. `bound_state_requires_valid_bearer_and_rebind_requires_current_auth`：无/错 bearer 401（`bound:true`，无 secret 泄漏）；有效签名 200；重放 nonce 401；已绑定 `/v1/bind/status|start|confirm` 无认证均 401；带当前有效 bearer 可 start/confirm 重绑，错误码 400，旧凭据失效、新凭据可用；health 始终开放。
6. `explicit_local_dev_opt_out_loopback_logs_warn_health_status_and_stays_ungoverned`：配置字段、env、已绑定+配置三种子情形；WARN 含未鉴权+bind 地址；health `mode=unauthenticated_local_dev`、warning 存在、`bound` 正确、`governance.state=ungoverned`；loopback 受保护路由无需 bearer 可访问；已绑定+opt-out 时 bind/start 仍 401。
7. `non_loopback_with_opt_out_and_invalid_env_fail_closed_before_listen`：配置组合、env 组合（`0.0.0.0`+`1`）、非法布尔 env 三种均非零退出、具名错误、未监听端口。
8. `reachable_tuck_does_not_auto_trust_or_bind_unbound_requests`：本地可达 Tuck stub；未绑定敏感路由仍 401 且不触达 stub；`/v1/bind/status` 仍 bound=false（不自动绑定）。
9. `repeated_and_concurrent_bind_start_never_overwrites_active_pending`：并发两个 start 恰好 1×200 + 1×409 `pairing_already_pending`；重复 start 409；原 pairing code 仍可 confirm；绑定后 bind/status 需 bearer、protected 路由 401 `bound:true`、health bound=true。

## 4. 门禁与边界

- 行预算：`python3 ci/check_line_budget.py --root .` → **exit 0**（`check_line_budget.log`）；`ci/pits.toml` 新增 `SD-09`，`ci/baseline.toml` 新 seed/fix/split 登记如 §2；不手改 `ci/ratchet.gen.toml`。
- ADR 引用：`python3 ci/check_adr_refs.py` → **exit 0**（511 处引用全部可解析，`check_adr_refs.log`）。
- `git diff --check` → **exit 0**（无输出，`git_diff_check.log`）。
- `rustfmt --edition 2021 --check src/http_auth.rs tests/cap_http_auth.rs` → **exit 0**（`rustfmt_new_files_check.log`）；仅格式化两个新文件，未对既有文件做全文件重排。
- 只读五仓 clean：`readonly_repos.txt`。
- 已知边界（如实记录，不宣称超出范围的能力）：
  - 本卡没有配对客户端和真实 `up`/Cellrix 认证；`up` 主 Anaphase 是显式 **loopback 本地未鉴权开发模式**，仅本机开发，不得对外宣称“安全配对完成”。真实配对/签名客户端、TLS/远程部署另立后续卡；SD-09 是否关闭由 lead/Accountable 裁决，本报告只交付实现与证据。
  - 非回环 + 未鉴权未提供任何开启路径（直接 fail-closed 拒绝）；如需远程开发模式须另立 ADR/卡。
  - 未绑定且监听 loopback 时，本机同用户/同机进程仍可在本地配对窗口调用 `/v1/bind/start` 并 confirm（配对码一次性、600s 过期）；本卡不实现更强本地用户/进程认证，已在 ADR-0059 §2.5 记为残余风险。
  - `/v1/health` 仍免鉴权（按 handoff 保留最小端点；新增认证状态对象且与 `governance` 独立）；健康探针可能触发 Tuck gate 探针/审计行的既有小债不变。
  - 未重跑 1377s `ci/check_guards.py` 全量，也未跑 Cellrix 全 workspace 全量（按 handoff GM 指令不要求）。
  - 只改了 `anaphase-helix`；未改安全总账/路线，未切默认 runtime、未接 3b、未改 428/审批/偏好业务语义（仅未绑定认证拦截）、未改 ADR-0058 Active 正文。
