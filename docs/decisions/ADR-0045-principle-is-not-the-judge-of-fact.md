# ADR-0045: 原则不是事实的最终裁判 —— 更正 VISION 用途句（N/D/A）

- **状态**: Active (2026-12-19, ② 升级；园丁批准)
- **日期**: 2026-12-19 (Asia/Shanghai)
- **决策范围**: `helix-mind/docs/VISION.md:20`（N）；`docs/decisions/ADR-0045-*.md`（D）；
  `docs/helixECO/observations/2026-12-19/mcp-ab-removal.md` 的 A/B 测量（A）
- **关联**: VISION 原则 10（生态级变更 N/D/A 同步）；YB 评审包；2026-12-19 的 A/B 摘除对照

## 问题

`VISION.md:20` 原文：「所有架构决策应以本文件中提炼的原子原则为最终裁判。」

**判读归事实，不归原则。** 这句话把原则放到了实验/外部证据之上：任何实测反例都可以被更完整
的规则解释吸收，原则反过来给自己签字。YB 评审指出了这一层；但它的「CI-144 零因果」等仍只是
待测假说，本 ADR 不把它们当成结论，也不据它改 CI-144 / MCP-Learner 的叙事。

## 园丁批准（具名 + 留痕）

园丁（owner）2026-12-19 00:54 (Asia/Shanghai) 原话：
「批准整改 1–3，不申请外部 key；VISION.md:20 按 ② 升级走 N/D/A + 园丁留痕，其余叙事等结果。」
即：本次只改这一条；不申请/使用真实 AMAP key；其余叙事等 A/B 结果。

## 决策

### N（方向/原则）

把 `docs/VISION.md:20` 的用途句改为：
「本文件给出方向与原则；所有架构决策须声明所依据的原则。原则用于约束决策、提出可证伪的假设，
**不能替代可重放事实/外部证据作最终裁判**（2026-12-19 更正，ADR-0045）。」

并在 VISION 末尾留一条 append-only 更正指针：原文在 git 历史，判读权留给可重放事实/外部证据。
**不改** `VISION.md` 其它段落，不改 `DNA/SPEC/RNA`，不改其它仓的 VISION 复制句（已知同句尚在
anaphase-helix/Tuck/helix-tentacle/lodestone-md 等，等各自 ② 授权，不在本轮顺手扩大）。

### D（决策记录）

本 ADR 是 D 层记录；不新增规范/协议/链/节，不新增 ADR 之外的文档结构。

### A（代码 + 回归）

本轮不改变产品行为代码。A 层 = 可复现的测量产物
`docs/helixECO/observations/2026-12-19/mcp-ab-removal.md` + `mcp_ab/`：
- 同一真实 MCP Server（`@amap/amap-maps-mcp-server@0.0.8`）的 A/B 摘除对照：
  A = MCP-Learner manifest → Tentacle → proxy → server；B = 官方 MCP SDK client 直达；
- 可控故障注入 `AB_FAULT=is_error|rpc_error|change_desc` 与参数日志；
- 四格：字段保真 / 失败传播 / 参数填充 / 变更响应；每格写「能红的判据」。

**已知红**：变更响应对 A 不通过（需手动重学，新 list 才更新；B 的 fresh list 见新描述）。
**同批反样本**：Tuck `gate=none` 无准入表时 `decision=pass`（源码
`crates/tuck-gateway/src/lib.rs::security_gate`；测试 `security_gate_test.rs:57` 断言 pass，
`:67` 断言 reason 含 gate=none）——按 fail-closed 判据应为 FAIL，尚未修门。

**记号**: 本 ADR 只更正「判决权」；不产生「CI-144 无用 / MCP-Learner 该删」的裁定。
那些等 A/B 结果另行裁决；本轮没有真实 key 的成功调用，
**第三方返回语义与凭证 egress 端到端安全 = UNMEASURED**。

## 未决与回退

- 还未做：Tuck gate 真拒绝、键到位后的成功调用、Anaphase→Tuck 端到端。
- 若 A 的变更响应失败被后续独立复现并确认不是测试假象，才进入「MCP-Learner / CI-144 该留多少」的裁决；
  不在本 ADR 中预判。
- 回退：N 句原文可从 git 取回；本 ADR 与 A 测量可按 §7 标 cull 后只留指针。


## 追加（2026-12-19 01:30）— 反样本已修

本 ADR 中「gate=none 尚未修门」的异常见 Tuck `rs@9c904a3`（ADR-0008）与
Anaphase `rs@e75670e`：没有准入表时 `decision=reject` + `observe_only=false`；
消费端映射为不可放行的 `GateVerdict::Reject`；既有 reject-block test 证明不执行工具并记 blocked。
`cargo test -p tuck-gateway --all-features`、`cargo test --workspace --all-features`、
Anaphase `cargo test --test security_gate`（13 passed）通过。原记录保留作 before。
