# R2-C2 本地收口验收：Tuck 单链单写者 + Foundation 唯一 Tuck 门（2027-01-01）

- **状态**：`ACCEPTED_AND_MERGED`（两仓分别本地提交；ADR-0009/0060 已由 lead 验收转为 **Active**；**未 push**）。仅签收 **R2-C2 本地阶段**：不签完整 3b（尚未跑真实免费 API 冒烟）、不签默认切换、不签旧内核归档。
- **执行 owner**：db-agent；**独立验收 / 分仓合入 / ADR Active / 文档校正**：lead。
- **目标卡**：[db-agent-handoff-r2-c2-local-unified-gate-2027-01-01.md](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-r2-c2-local-unified-gate-2027-01-01.md)；父设计：[R2-C2 设计/ADR](/Users/jason/Developer/Jasonmilk/临时资料存放/R2-C2-design-ADR-unified-tuck-gate-2027-01-01.md)。
- **合入**：`Tuck rs@74404fa`（基线 `30a3a24`；4 files，+515 / −16）与 `anaphase-helix rs@1c54af5`（基线 `6c997f0`；11 files，+880 / −57）。其余四仓未改且 clean：`FlowModus 94d5f22`、`helix-tentacle 7c94999`、`Cellrix c970462`、`helix-mind 462ee4f`（本记录提交前）。
- **交付报告**：[REPORT（归档）](assets/r2-c2-local-unified-gate-2027-01-01/REPORT-r2-c2-local-unified-gate-2027-01-01.md)；采信证据：[db-evidence](assets/r2-c2-local-unified-gate-2027-01-01/db-evidence/)；lead 独立证据：[lead-independent-rerun](assets/r2-c2-local-unified-gate-2027-01-01/lead-independent-rerun/)。

## 验收内容（lead 独立复核）

1. **Tuck D1（单链单写者）**：`serve_gateway` 只调用一次 `open_chain`；chat 与 `/v1/security/gate` 共用同一个 `Arc<Mutex<AuditChain>>`，不再第二次打开链；共享实例保留 anchor；`with_chain` 兼容入口保留，`AuditRecord`/payload 冻结形状、gate HTTP/鉴权/路由未改。实现见 [main.rs](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/src/main.rs)、[state.rs](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck-gateway/src/state.rs)、[ADR-0009 Active](/Users/jason/Developer/Jasonmilk/Tuck/docs/decisions/ADR-0009-audit-chain-single-writer.md)。新增 [audit_single_writer.rs](/Users/jason/Developer/Jasonmilk/Tuck/crates/tuck/tests/audit_single_writer.rs)（2 个真实 Tuck 进程测试）。lead 复跑 **2 passed**，并额外重复两次，**3/3 全绿**。
   - 并发 24 chat + 24 gate → **72 行**，payload 72、gate 24，`seq 0..71` 连续唯一；库与 CLI 验链通过。
   - anchor 场景 8 chat + 8 gate → **47 行**（payload 24、anchor 23），`seq 0..46`；库/CLI 验链与 `--verify-anchors` 通过。
   - R1 回归 11；Tuck `governance_test` 8、`audit_query` 7、gateway lib 57、`security_gate_test` 19、`gate_auth_test` 14，全部通过。
2. **Anaphase D2（Foundation 唯一门）**：`ControlChain` 移除 `safety`；`foundation_entry` 不再构造 `HttpSafetyAudit`；Foundation 先做本地 HITL，再调 Tuck gate；新增 `admit_hitl_only` 保留四值闭集与失败关闭；新增 `permits_as_sole_gate`（仅 `Pass`）与严格拒绝原因；`Observed`/observe-only/HardOverride/HitlRequired/Reject/AuthFailure/GateUnavailable/无 gate **全部阻断**；`gate=None` 对低风险也阻断；Tuck `Reject` 的 `rule=` 全文保留；journal `audit_outcome=moved_to_tuck_gate`，未伪造本地审计 allow；legacy `permits()`/`admit_detailed` 未改。见 [ADR-0060 Active](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/decisions/ADR-0060-foundation-tuck-gate-single-authority.md)。
   - C2 矩阵：`cargo test --test foundation_main_path` → **17 passed / 3 ignored**；ignored 真实本地栈 → **3 passed**。
   - 真实本地栈读数：`local_audit_requests=0->0, tentacle_execs=0->1, tuck_chain_rows=0->1, gate_rows_for_period=1, verify_ok=true`。
   - B17 共享链 + anchor：`governance_state="governed"`、`chain_rows=3`、`anchors_verified=1`、验链/验锚通过。
   - legacy 过滤测试 `safety_gate` 4、`security::tests` 4 通过。
   - **lead 额外补跑** Up Foundation opt-in WebUI/Chrome 真实栈 E2E → **1 passed（7.38s）**。
3. **静态门/编译**：`cargo test --no-run`（全 test target 编译，未执行）通过；Anaphase 行预算 exit 0；`check_adr_refs.py` 511 处全可解析；两仓 `git diff --check` exit 0；新 Tuck 测试 `rustfmt --check` exit 0。未跑 1377s guards、全量 all-targets、无关 Cellrix。
4. **敏感扫描**：lead 独立扫描归档与验收记录 40 文件（报告 + delivery evidence + 独立日志/链 + 本记录），已知本地密钥精确值、私钥、sk-like、GitHub token、JWT、Bearer/Authorization 值、凭据赋值、私有文档引用均 **0 命中**；仅 `sensitive-scan.txt` 的规则文字、验收记录对该规则的说明等 3 处散文命中扫描形状，非凭据。
5. **ADR 与当前文档收口**：ADR-0009 与 ADR-0060 由 Draft 转 **Active**；Anaphase 决策索引 0060 更新为 Active；lead 修正 ADR-0060 背景中的旧顺序表述（原先是 HITL→本地安全审计→Tuck，而非相反）；在 [FOUNDATION 主路径设计说明](/Users/jason/Developer/Jasonmilk/anaphase-helix/docs/design/FOUNDATION-main-path-2026-12-30.md) 顶部加 ADR-0060 更新说明（旧 `ANAPHASE_SAFETY_AUDIT_URL` 段落仅适用 2026-12-30 旧状态）；清理 `foundation_entry.rs` 一处过时 safety-audit 注释。

## 残余 / 卫生 / 未签项（如实）

1. **完整 3b 未签**：尚未执行真实免费 API 冒烟（≤10 次）；本卡只做本地 R2-C2。默认 runtime 仍 legacy，旧内核未归档。
2. **legacy 风险仍在**：legacy `GateVerdict::permits()` 仍把 `Observed`/`HardOverride` 视为可执行；C2 严格 permit 只用于 Foundation。默认切换前必须决定是否收紧或弃用 legacy，不能把该 fail-open 带入默认路径。
3. **部署配置前提**：Foundation C2 要求 Tuck 提供非空、默认拒绝、`access_observe_only=false` 的 access 表；`up` 不生成该配置。缺表/observe-only/非法配置会阻断（fail-closed），但需部署方显式提供；本卡未验证生产长期实例的配置流程。
4. **单写者仅进程内**：多 Tuck 进程共享同一 `audit_path` 仍不支持；部署需单一 Tuck 实例独占该文件。
5. **并发测试规模**：Tuck D1 用 24 chat + 24 gate（anchor 8 + 8），低于设计建议的 ≥64；使用真实并发 barrier、真实进程，lead 3/3 通过。若要求 64 规模，需另补跑。
6. **真实本地栈边界**：真实二进制是 Tuck/Tentacle/Anaphase（以及 Up E2E 的 Cellrix/Chrome）；Mind/LLM/FlowModus 是本地回环 mock，未调用真实模型/FlowModus 服务。
7. **卫生/报告偏差**：交付报告 §6.3 声称测试临时目录已清理；lead 核对进程/端口无本轮残留（仅见 2026-12-16 起的既有 `live-agent` 进程与既有 `tentacle`），但 macOS `$TMPDIR` 下仍有 `tuck-d1-*`（2）及历史累积 `anaphase-mainpath-*`（384，含本次）合成测试目录。**不签“临时目录已清理”**；无真实凭据/用户数据，属测试卫生残余，建议后续由测试夹具本身清理。
8. **未跑全量**：1377s `check_guards.py`、全量 all-targets 执行、Cellrix 全量均未跑（按卡）；本轮仅执行受影响专项、真实本地 E2E、Up opt-in E2E、全量编译与静态门。

## 关联状态

- 两仓本地提交未 push；ADR 已 Active。R5 FlowModus 升级继续后置。
- 下一步（另卡）：R2-C2 合入并推送后，执行真实免费 API 冒烟（≤10 次、失败计数、具名记录）才闭合完整 3b；之后再做 R4 默认切换收口，并将 legacy `Observed`/部署 access 配置列入 R4 前置裁决。
