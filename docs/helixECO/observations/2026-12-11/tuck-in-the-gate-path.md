# P5 读数：tuck 到底在不在门禁路径上（2026-12-11 · 只读普查，不改跨仓代码）

> **性质：读数，不是立项。** 只回答"现在有没有、钉没钉住、缺什么"；
> 三仓**一行未改**（本文件是唯一写入）。

## 一、结论先行

| 仓 | tuck 与门禁的关系 | 读数 |
|---|---|---|
| **anaphase-helix** | **在**：`tests/tuck_gate.rs` 用 `tuck-core` 的 `TuckSecurityGate` 做**真判定**，CI 常跑（无 `#[ignore]`），本地实测 **3/3 绿** | `tuck_low_risk_passes_and_executes` · `tuck_catastrophic_risk_blocks_and_records_blocked` · `tuck_critical_risk_escalates_to_hitl` |
| **Cellrix** | **不在**：`ci.yml` 里 tuck 命中 **0** 次；`tools/*` 只有 `surface-count.js` 读 Tuck 的路由（读数，不判）；TUI 里 tuck 是**运行时**客户端（`tuck_audit_client` / `prove_track` / `security_notification`） | 门禁路径上零判定 |
| **helix-mind** | **不在**：`tools/gates.sh` 里 tuck 命中 **0** 次；`tools/canon-drift.py` 只把它记成"已知不一致、**不进 rc**"（默认端口 8443 vs 两份 SSOT 的 60052） | 记了，不判 |

⇒ 路线图 P5「tuck 真参与门禁（现在只被探活）」这句话**一半已经过时**：
**anaphase 侧它已经在判定路径上**，且是**真判定**（通过 / 阻断并记账 / 升级 HITL 三条都有用例）。
真正没接的是 **Cellrix 侧**与 **helix-mind 的 gates.sh**。

## 二、钉没钉住（这条比"在不在"更要紧）

`anaphase-helix/Cargo.toml:49`：

```toml
tuck-core = { git = "https://github.com/Jasonmilk/Tuck", branch = "rs", features = ["test-utils"] }
```

`Cargo.lock` 记的是 `?branch=rs#c8d6d905ae4506c5839f27f359104f3a413c19d2`。

- **今天**：锁文件钉住 rev ⇒ 可复现。
- **风险**：manifest 钉的是**分支**。任何一次 `cargo update`（哪怕是无关改动带出来的）都会
  把**安全门禁的输入**换成一个新的 Tuck 提交，而 diff 里只看到 lockfile 一行。
  这不是"会不会出错"，而是"**出错时没人会去看那一行**"。
- 可选收敛（**未做，属跨仓 ②**）：`rev = "<40 位>"` 或打 tag；或在 `gates.sh` 里加一条
  "tuck-core 的 rev 必须等于审计过的那个"。

## 三、Cellrix 侧为什么没接（现状描述，不是批评）

Cellrix 的 tuck 客户端是**展示型**：审计条目上屏（`[ tool:calc ✓ … ]` 那类行由 `prove_track` 投影）。
它不参与"这次调用能不能发"的判定——那判定在 anaphase 的 pipeline 里，由 `SecurityGate` 做。
⇒ 若要让 tuck 进 Cellrix 门禁，先要回答一个问题：**Cellrix 有什么判定是它会做的？**
目前候选只有"凭据标签/覆盖标志是否可见"这类**展示完整性**判据，不是安全判定。
**这条属 ② 口径，需 owner 裁**；本读数不提案实现。

## 四、可复现（不存 sha，要读数跑命令）

```
cd anaphase-helix && cargo test --test tuck_gate          # 3/3 绿（本机实测 2026-12-11）
cd anaphase-helix && grep -n tuck-core Cargo.toml Cargo.lock
cd Cellrix && grep -c tuck .github/workflows/ci.yml      # 0
cd helix-mind && grep -c tuck tools/gates.sh             # 0
```

## 五、边界

- 三仓**未改动**（本文件除外）；`tuck` 上游（`Jasonmilk/Tuck`）**未取回、未核对**该 rev 的内容。
- "CI 常跑"依据：`anaphase-helix/.github/workflows/ci.yml:60` 的
  `cargo test --all-features --no-fail-fast -- --skip <一个无关用例>`；该用例无 `#[ignore]`。
  **未**在 CI 里读过它那一行的日志（本地跑过，绿）。
- 全部为**提议权**；要不要把 tuck 的 rev 钉死、要不要让 Cellrix 接 tuck 判定，归 owner。
