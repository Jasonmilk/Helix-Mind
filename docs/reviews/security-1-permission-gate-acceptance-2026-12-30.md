# Security-1 验收：统一权限门与默认拒绝（SD-03 选项 C Phase 1，2026-12-30）

- **状态**：`ACCEPTED_AND_MERGED`（**仅 Security-1**；SD-03 未全部关闭，SD-05 仍 OPEN，CLI-1 未开工；默认仍为 legacy，旧内核未归档）
- **执行 owner**：db-agent；**独立验收 / 合入**：lead
- **交付与合入**：`helix-tentacle rs@a47217a`（工作树从 `1546828` 出发；23 files，+2048 / −67；未 push）
- **ADR**：`ADR-0003` 已由 lead 验收并转 **Active**（Accountable 确认采用 SD-03 选项 C）；`ADR-0002` 原文未改
- **依据**：[Security-1 交接单](/Users/jason/Developer/Jasonmilk/临时资料存放/db-agent-handoff-security-1-permission-gate-2026-12-30.md)、[安全与受控 CLI 架构指引](/Users/jason/Developer/Jasonmilk/临时资料存放/helix-security-and-cli-architecture-guide-2026-12-30.md)、[ADR-0002](/Users/jason/Developer/Jasonmilk/helix-tentacle/docs/decisions/ADR-0002-unified-plugin-runtime-and-trust-layer.md)、Lead 2026-12-30 验收分工
- **范围核对**：只改 `helix-tentacle`；新增 `crates/tentacle-core/src/permission.rs`、`crates/tentacle/tests/security_permission_e2e.rs`、`ADR-0003`；五只读仓干净。未发现越界文件。

## 独立验收（按 GM 轻量验收分工）

1. **独立全量测试**：lead 本人复跑 `cargo test --workspace`（`CARGO_NET_OFFLINE=true`）→ **exit 0，23 个套件，190 passed / 0 failed**；日志：[lead-independent-rerun/all-tests.log](assets/security-1-2026-12-30/lead-independent-rerun/all-tests.log)。较基线 164 增加 26，与 db-agent 报告一致。
2. **故障注入证据**：核对 `evidence/06`–`09`：临时放开 network 拒绝后 core 1 failed、E2E 3/4 failed；恢复后 core 1 passed、E2E 4/4 passed。**该红→绿过程为 db-agent 留证，lead 未重复执行注入**；独立全量测试与代码抽验是其补充。
3. **关键安全点抽验**（2–3 个硬红线，未逐行通读全部 diff）：
   - **唯一权限门、默认拒绝**：`PermissionGate::authorize` / `authorize_unified`（`crates/tentacle-core/src/permission.rs:118`、`:161`）统一裁定；`network`、`execute:true`、资源声明在受支持路径上具名拒绝（`:180`、`:215`、`:226`），非空但无法强制的能力不降级为 advisory；空权限纯计算放行，WASM `filesystem` 保留 preopen 强制。
   - **trust layer 只能显式开启**：唯一入口是操作者的 `--trust-layer <TOOL>` 参数（`crates/tentacle/src/main.rs:58`、`:103`）；静态路由由扩展名与成员列表在加载期决定，未登记 legacy 工具具名拒绝，`.wasm`/沙箱 JS 不因列名切层（`crates/tentacle-tools/src/runtime_loader.rs:171`、`:279`）；成功时日志/回执明确 `permissions_enforced=false`、非沙箱、无自动回落。
   - **流式路径先拒绝**：HTTP `/execute_stream` 在构造 SSE 之前调用同一权限门并返回 403（`crates/tentacle-transport-http/src/lib.rs:198`）；gRPC `ExecuteToolStream` 在构造响应流之前返回 `Status::permission_denied`（`crates/tentacle-transport-grpc/src/lib.rs:162`）。两传输专项均有拒绝断言，lead 全量测试通过。
   - **畸形 manifest 不放行**：扫描期非法 JSON、非法名称/空 executable 被跳过或拒绝（`crates/tentacle-core/src/registry.rs:251` 起）；受支持路径上非法权限条目录名拒绝。未发现绕过权限门直接执行的可达传输路径。

## 非阻断边界与备注

- **trust layer 的权限声明不做语法/结构校验**：在显式 `--trust-layer` 下，`permissions` 即使非法或不支持也被忽略、不阻止执行；但 manifest 基本身份、executable、完整性仍校验，非法 JSON 仍被跳过。这是选项 C“trust layer 不受权限强制、不是沙箱”的显式代价，已在 ADR-0003 与 README 写明，**不视为该层已验证权限安全**。若未来要求 trust layer 也强制/校验权限声明，必须改走选项 A/OS 沙箱，另行裁决。
- **非阻断风格项**：新增 Rust 文件 `rustfmt --check` 通过、`git diff --check` 通过；`cargo fmt --all --check` 因基线多文件格式问题仍非 0，本单不顺手全仓格式化。属风格，不影响安全判定。
- **SD-03 未全部关闭**：`network` allowlist、资源配额硬接线、WASM 文件系统路径硬化属 Security-2；`targeted_scraper` 在 Security-2 前一律在出网前拒绝。
- **SD-05 仍 OPEN**：Critical 共识/调用方认证未实现；本单不宣称关闭。CLI-1 未开工。默认 runtime、旧 `run_cycle`/`pipeline` 与旧 period 均未改动。
- 既有编译 warning 未清理，属已知工程债。

## 结论与下一步

Security-1 作为 **SD-03 选项 C Phase 1** 验收通过并已合入 `helix-tentacle rs@a47217a`；ADR-0003 为 Active。CLI-1 的基线已确认为 `helix-tentacle rs@a47217a`，按 GM 的省 token 分工以短目标卡交接。Security-2、SD-05 与默认切换前的集成缺口（`up`/工具目录、真实审计/模型、非空记忆、governance/SIGTERM 等）继续开放，默认仍为 legacy、旧内核未归档。

- 验收证据归档：[SECURITY-1 报告与原始证据](assets/security-1-2026-12-30/)（含 db-agent 报告/计划、`00`–`13` 原始日志与 lead 独立全量测试日志；未见凭据）。
