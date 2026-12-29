# SD-03 第 0 单 Lead 复核（2026-12-30）

- **状态**：`REPORT_ACCEPTED`（只读取证/选项报告验收通过）；**SD-03 仍 OPEN，未实现、未选型**
- **交付**：db-agent 报告 + 11 份证据 `fa05956`；lead 仅清理证据文件行尾空白/EOF 后 `2f66f75`；**fast-forward 合入 `helix-mind rs@2f66f75`**。worktree `.sd03-step0` 已移除，分支 `db-agent/sd03-step0` 保留。
- **本记录提交**：`helix-mind rs@cfad501`（含 SD-05 登记与 lead 复跑日志）；其后仅一个回填本行的元数据提交。
- **报告**：[sd03-tentacle-permissions-baseline-and-options-2026-12-30.md](sd03-tentacle-permissions-baseline-and-options-2026-12-30.md)
- **基线**：`helix-tentacle rs@afc3ebd`（只读）、`helix-mind rs@e8b46e0`、`Tuck rs@b2389ce`、`anaphase-helix rs@325246f`；收尾四仓干净。未 push。

## 独立复核

1. **测试复跑**：`CARGO_NET_OFFLINE=true cargo test --workspace`，在 `helix-tentacle rs@afc3ebd` 上 **exit 0，153 passed / 0 failed**；日志 [lead-recheck-cargo-test-workspace.txt](assets/sd03-tentacle-permissions-baseline-2026-12-30/lead-recheck-cargo-test-workspace.txt)。运行前后 `git status --short` 为空。
2. **关键事实抽查**（均与报告一致）：
   - `crates/tentacle-core/src/manifest.rs` 声明 `network`/`filesystem`/`execute`/`max_memory_mb`/`max_cpu_time_ms`；全仓 `PermissionDenied` 仅定义与 Display，无构造点；只有 `tentacle-wasm` 读取 `filesystem` 做 WASI preopen。
   - `crates/tentacle/Cargo.toml` 的正常依赖不含 `tentacle-tools`、`tentacle-wasm`、`tentacle-js`、`tentacle-transport-mcp`；`main.rs` 对所有扫描到的 manifest 只要 executable 存在就实例化 `ProcessTool`；`ProcessTool` 对 `.js` 调 `node`、其它直接执行，不检查 `execute`/`network`/`filesystem`/资源上限。
   - fixtures 反证：`calc.js` 调 `python3`、`weather.js`/`web_search.js` 调 `curl`，对应 manifest 无 `permissions`；`fs-mcp.read_text_file.manifest.json` 声明 `execute:false`、`filesystem` 只读，却通过 `../scripts/mcp-sdk-bridge/mcp_sdk_proxy.js` 启动 node 并二次 spawn MCP server。
   - Critical 共识缺口（新发现）：只有 `NoopConsensus` 且恒批准；`main.rs` 的 `--consensus` 参数未被使用；HTTP `execute_tool` 有 Critical 检查而 `execute_stream` 没有；gRPC/MCP 库无检查。报告 §6.8 已列为需裁决问题，lead 另登记 **SD-05**（见安全债总账）。
   - `targeted_scraper` 对任意 URL 直接出网、无域名白名单；WASM 无 socket/network 注入；JS 无宿主 fs/network；传输层无统一权限门。
3. **交付规范**：报告与证据均在白名单内；无 `helix-tentacle`/Tuck/Anaphase 源码改动；报告内相对链接全部可解析；证据文件均为 `.txt`（仓库忽略 `*.log`）；证据白空格清理仅去除行尾空白，不改内容；`git diff --check` 通过。

## 结论与待决

- 报告验收通过：**权限声明在主二进制无强制、执行面绕过沙箱、fixtures 与文档承诺不一致**，SD-03 不能按现状关闭。
- **尚未批准任何实现方向**。报告给出 A/B/C 三个选项与 9 个需 Accountable 裁决的问题（§6）；在裁决前不得开始实现或对外声称 Tentacle 权限是强制安全控制。
- Lead 的初步建议（非裁决）：优先考虑报告中的 **C（分阶段收敛）**——先做统一权限门、所有传输层拒绝路径与主二进制默认拒绝 `ProcessTool`，再处理 network 白名单与文件系统硬化；若生态接受“声明仅 advisory”，B 是更小的诚实收口；若要求所有外部进程/网络路径无例外强制，只有 A 的 OS 隔离路线成立。
- Critical 共识缺口另登记为 **SD-05 OPEN**；是否并入 SD-03 实施范围由 Accountable 裁决。
