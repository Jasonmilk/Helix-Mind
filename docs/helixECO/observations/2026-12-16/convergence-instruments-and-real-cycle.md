# 2026-12-16 · 合拢推进：量具修复 + 真链一轮（/tmp/l2）

> **状态**：观测记录（append-only）。不是验收、不是 ADR；**不写「已闭合 / 合拢完成」**。
> **依据**：本机 2026-12-16 21:33–21:52 CST 实跑（含本地 commit，未 push）。
> **范围**：owner 指示下的非阻塞项（量具 / 账目 / CI 红 / 真链读数）；需 owner 签字的项仍留在 §4。

---

## 1. 真链一轮（L2 证据，2026-12-16 21:45 CST）

**条件**（实测组装；helix-mind `:50052` **未起**，health 的 `mind` 项 `ok=false`，不影响本轮工具轮）：

| 组件 | 起法 | 读数 |
|---|---|---|
| 推理 | `llama-swap -config ~/llama-swap/config.yaml -listen 127.0.0.1:8080`；模型 `coder-3b` | 预热 22.5s；`/v1/models` 列出 `coder-3b` |
| 工具 | `helix-tentacle/target/debug/tentacle --transport grpc --grpc-port 50051 --plugins-dir ./fixtures` | 插件扫描 5 / 注册 5 |
| 身体 | `anaphase-helix/target/debug/anaphase --config config.toml`，`ANAPHASE_SESSION_EVENTS_PATH=/tmp/l2/events`，`HELIX_CODEX=…/knowledge_base/fixture-codex.json` | `/v1/health` 可达；tentacle `ok=true`；mind `ok=false` |
| 请求 | `POST /v1/chat`，prompt = `Reply with ONLY this JSON in a \`\`\`json fence: {"calls":[{"tool":"calc","args":{"expression":"9**9"},"expect":"ok"}]}` | 完成 |

**读数**：

- `job_id = run-605c9e5003508d92` · `period = run-605c9e5003508d92-p006b2295f2000001` · tape **15 行**。
- **`model = coder-3b`（真上游，不是 `stub`）** · `verdict = Met` · `tool/call = 1` · `tool/result = 1` · `turn/end.success = true` · `impasse = false`。
- 回复为自然语言（非裸 JSON 计划）：`"Dash has a memory of 9**9, which is 387420489."`
- `bin/agui` 投影 **8 条**标准事件；`d1_d2_check.js` rc=0（官方副本 schema `sha256_16=4b5c93226838a0e7`）。
- `l2_casefile.js` rc=0（`selection=expect:run-605c9e5003508d92`；选中边 5 条）；`d3_compare.js` rc=0：**5 项对得上 + 1 项具名缺口**（`unselected_reason` / 未选原因）。
- 落点（**临时**，重启/清理会丢）：`/tmp/l2/{events/, ring.json, chat.json, agui.jsonl, d1d2.out, casefile.json, case.json, d3.json}`。
- `/tmp/cycle-20261213-*` 是 `model=stub` 轮，**不**作 L2 证据（本轮也**没有**使用它）。

> 这不替代 L2 闭合签（C-069：园丁签；且按 11-20 裁定只落 `execution-queue.md` 这一本账）。本轮只把**可复跑的读数**重新摆出来。

---

## 2. 本轮修复（本地 commit；每条都带实跑读数）

### 2.1 合拢一屏（修后）

```
⓪ 未闭合段：3 项
① 7 仓全 dirty=0（Cellrix 071f234 · Tuck 69742b4 · anaphase b90dda7 ·
   helix-mind 4353736 · FlowModus f61c514 · helix-tentacle 2554ebf · phyt-DNA 984d898）
② 证轨 D1/D2 OK · 证轨 D3 对照 OK · 文档反哺(docgen) OK
   台账 evidence OK · 术语准入 OK · source-language selftest OK · kernel selftest OK · 触发器 lint 0 违规
③ 环：ready=[] blocked=ring0..ring6（STALE）；队列：ready=[] blocked=6 项（STALE）
④ SIGNOFF gardener · 2026-11-03（屏读 governance/signoff.toml）
── 分项判定: 达标（rc=0）
```

**读法（别越权）**：

- `rc=0` 只表示 `fail=0 && unmeas=0`；**⓪ 的「未闭合段 3 项」不进 rc**（脚本 25–38 行：只打印）。按「一屏达标 = 合拢完成」的定义要读到 0；本轮**仍 3 项**（L2 / D3 / `web/`）。
- 签收口径：11-20 裁定 queue 是唯一作数账、`signoff.toml` 是历史快照；queue 的 L2 仍是「读数齐备**未签**」。屏 ④ 读 signoff 是工具现状，不是本轮结论。
- 环/队列仍是 STALE（最旧 28/43 天），本轮未刷新；它们不阻塞合拢，但给不出连通性读数。
- `/tmp/l2` 是临时目录：屏的 D1/D2、D3 读数依赖它；清理或重启后需按 §5 重跑才能再判，不能把这一次 rc=0 当永久绿。

### 2.2 修了什么（收据）

| # | 仓 / commit | 改了什么 | 实跑收据 |
|---|---|---|---|
| 1 | driver `b4a38b4` | 刷新 `docs/STATUS.md` 生成段（源指纹已变） | `python3 tools/docgen.py` ⇒ `docgen --check OK` |
| 2 | phyt-DNA `984d898` | `tools/ci-matrix.sh`：`OWNER=` 被中间注释切断，Python 抛 `KeyError: 'OWNER'` ⇒ 把 env 链移到紧邻 `python3` 前 | `ci-matrix.sh` rc=0，输出 12 仓矩阵（不再 KeyError） |
| 3 | 同上 | `tools/validate.sh` 的 `gates()` 加 `LC_ALL=C sort`（原来依赖 glob 的 locale 排序）；`tools/hooks/pre-commit` 的 INDEX 重生改为**只取 stdout**、写带换行、按字节比较（原 `2>&1` 把 layout 噪声写进 INDEX） | 默认 locale 与 `LC_ALL=C` 的 `--index` 输出逐字节相同；`decisions/INDEX.md` 的 `--timing post` gate ⇒ pass；该提交的 pre-commit `ci-local` 全绿（改动含 tools ⇒ 快层放大为全量） |
| 4 | helix-mind `218e9fa` | 删除 `todo-ready.sh` 里 2026-10-11 迁走手打自证后遗留的 12 行参数（它们被 shell 当命令执行 ⇒ `✅: 未找到命令`） | `--report-head` rc=0；stderr 空；自证七段全 ✅（含矩阵） |
| 5 | helix-mind `c52bea1` | 修复 `KNOWN_ISSUES.md`：K5 行被 2026-10-11 事故恢复时的拼接吞掉、K15 行被重复粘到末尾 ⇒ 恢复 K5（来自 `c5e6e39`）、K15 收回 §1 表 | `KNOWN_ISSUES` 的 K5/K15 各一行，表格可解析 |
| 6 | helix-mind `4353736` | K21 按收据改 class=已修；`todo-ready` 增加「已结案」桶（`已修` / `结案` 不进「现在能做」） | 默认输出不再把 K21/K23 列成可做；它们落到「已结案」 |
| 7 | helix-mind `6159d03` | 两条「活表」测试并发时都会 `bump_llm_calls()`，并行 CI 互相污染 ⇒ 加同一把 `tokio::sync::Mutex` 串行 | `cargo test -p helix-mind-api --test assemble_context -- --test-threads=16` ×8 轮 = 12 passed / 0 failed |
| 8 | anaphase `b90dda7` | `tests/session_events_snapshot.rs` 的 `emit_period_start` 少第 9 个参数（`fold_report`）⇒ 补 `None`（签名同步，golden 不动） | **本地重跑未取到读数**：两次 `cargo test --all-features --test session_events_snapshot` 都在编译 anaphase lib 时卡住（0% CPU，约 3 分钟；进程已终止）⇒ **不宣称本地测试通过**；CI annotation 已精确给出 E0061 错因，push 后由 CI 复核 |
| 9 | helix-mind（本文件） | 本观测落盘 | 见提交 |

**上表第 2/3 条的背景（CI 红的三处根因）**：`ci-matrix.sh` 修好后第一次能读到矩阵，显示
`anaphase-helix`、`helix-mind`、`phyt-DNA` 最新 run 为 ★红（均是其**当前 HEAD**）。取 annotation 定位：

- **helix-mind** run `49594537803`（HEAD `452e324`）：失败 `-p helix-mind-api --test assemble_context` 的 `a4_mind_llm_calls_is_reported_and_the_table_is_alive` @ `:195`（11 passed / 1 failed）——是**测试并发**，不是产品；见第 7 条。
- **anaphase-helix** run `49770624022`（HEAD `13fdc96`）：`tests/session_events_snapshot.rs` 编译错 `E0061: this method takes 9 arguments but 8 arguments were supplied`——见第 8 条。
- **phyt-DNA** run `48547182168`（HEAD `10f643d`）：step 4 全仓 post 扫描报 `ADR-20261009-index-must-be-regenerated`；根因是 `gates()` 的 glob 顺序随 locale 变（macOS 默认 vs Linux CI）且 hook 的生成源带 stderr ——见第 3 条。

**CI 复核**：以上修复只在**本地 commit，未 push**；CI 对新 HEAD 的 run 需 push 后重看（本地不能宣称 CI 绿）。

**另一条本轮工具读数**：`bash phyt-DNA/tools/meter.sh`（21:48:59）⇒ `活门 25 · deprecated 4`；`f` 因母仓无生产样本如实 `f=?`（不是 0）；`T_gate` p50=102000ms（caller=ci-local timing=post）；`override 0`；心跳 probe block 85 / pass 5257。仪器只给数，判读归园丁。

---

## 3. 仍然未做 / 被阻塞

- **L2 闭合签**：读数已有（本轮重跑 + 11-18 首绿），但仍需园丁在 queue 签（C-069；11-20 裁定 queue 唯一作数）。
- **D3**：`unselected_reason` 尚无 tape 字段（t4 门项）；是否加字段 = owner 裁（新语义面）。
- **`web/` 终局验收**：D3 不闭不闭。
- **M7 四条件**：条件 1 的两处具名缺口（M4 全量变异集无清单、K-132 未接 CI；另有 M2 整体不勾 / M3 I4 生产入口 0）、条件 3 轴②（`slice_consumption.rs` + `--slice-file` 是候选读数，锚文档仍写 0）、条件 4（按 A 继续，不判绿）。
- **新主线**：`SemanticSnapshot.conversation` 字段；K15 A/B；K14 行为；K16 翻执行态；G5/O10；D 层 Supersede；`ring5` A/B；anaphase 8 条行预算豁免；环/队列收据刷新。
- 本轮**未**新增面、**未**改产品行为语义（改动全部是测试 / 工具 / 账本 / 生成物）；**未**动 `execution-queue.md` 的 3 行；**未**签「已闭合」。
- 本机遗留：真链服务（llama-swap / tentacle / anaphase）已按本轮结束清理；`/tmp/l2` 保留供屏复跑，临时目录清理后按 §5 重跑。

---

## 4. 需要 owner 拍板（按阻塞顺序）

1. **L2 签收**：在 `execution-queue.md` 的 L2 行签闭合（依据本轮读数 / 11-18 首绿）——阻塞「合拢完成」。
2. **D3 / t4**：给 tape 补 `unselected_reason`（新语义面，先红）还是保持 1 项具名缺口？——阻塞 D3 与 `web/` 终局验收。
3. **`SemanticSnapshot.conversation`**：协议字段落不落、由 Helix-Mind 谁写/何时写——阻塞 Cellrix 对话正文（S1/S4 解冻触发）。
4. **K15 A/B（建议 A 纯视图消费）与 K14 行为（分页/不截断/明确 limit）**——阻塞会话线。
5. **M7 条件 3 轴②口径**：12-03 的 slice 测试 + `--slice-file` 是否算「展示层消费」。
6. **屏的口径**（本轮新暴露）：屏 `rc=0` 时仍打印「达标」、并且 ④ 读历史 `signoff.toml`；而 11-20 裁定 queue 唯一作数、⓪ 3 个未闭合段不进 rc。要不要让「未闭合段=0」进 rc / 把 ④ 换成 queue 口径？（属改判据形态，等 owner。）

---

## 5. 复现命令（本轮实际用过的关键路径）

```bash
# 真链（服务由本机按需起；本轮未用 stub）
# 1) llama-swap @8080（coder-3b）
llama-swap -config ~/llama-swap/config.yaml -listen 127.0.0.1:8080 &
# 2) tentacle gRPC @50051（必须带 --plugins-dir）
( cd helix-tentacle && ./target/debug/tentacle --transport grpc --grpc-port 50051 --plugins-dir ./fixtures & )
# 3) anaphase @50061（config 读 reasoning 8080 / tentacle 50051）
( cd anaphase-helix && ANAPHASE_SESSION_EVENTS_PATH=/tmp/l2/events \
  HELIX_CODEX=$PWD/knowledge_base/fixture-codex.json ./target/debug/anaphase --config config.toml & )
# 4) 一轮；prompt 见 §1；响应里的 job_id 钉 tape
curl -s -m 60 -X POST http://127.0.0.1:50061/v1/chat -H 'content-type: application/json' \
  -d '{"message":"Reply with ONLY this JSON in a ```json fence: {\"calls\":[{\"tool\":\"calc\",\"args\":{\"expression\":\"9**9\"},\"expect\":\"ok\"}]}"}'
# 5) 读数
anaphase-helix/target/debug/agui /tmp/l2/events/<tape>.jsonl | wc -l
( cd Cellrix && node tools/d1_d2_check.js /tmp/l2/events/<tape>.jsonl )
( cd Cellrix && node tools/l2_casefile.js /tmp/l2/ring.json /tmp/l2/events \
   ../anaphase-helix/src/run_cycle/mod.rs --expect run-605c9e5003508d92 > /tmp/l2/case.json )
( cd Cellrix && node tools/d3_compare.js /tmp/l2/case.json )

# 合拢一屏
bash helix-mind/tools/convergence-screen.sh

# 本轮验证
cd helix-mind && cargo test -p helix-mind-api --test assemble_context -- --test-threads=16
cd phyt-DNA && bash tools/validate.sh --index   # 与 LC_ALL=C 版逐字节一致
cd phyt-DNA && bash tools/ci-matrix.sh
```

---

*本文件只记录读数与修复；不替代任何人的签字。*

---

## 补 · 2026-12-16 owner 签收/裁决（append-only）

> **授权**：owner（园丁）· 2026-12-16（Asia/Shanghai）· 原文：「我接受你的建议!签!」
> **已签/已裁**：L2 证轨接入闭合（C-088）；D3 对照按「6 项逐条有交代，缺项具名」收口（C-089，`unselected_reason` 保持具名缺口、不补模型自述）；一屏口径改为「fail=0 ∧ unmeas=0 ∧ 未闭合段=0，且签收读 queue」（C-090）；`conversation` 方向接受（先尾窗 + 水位/`has_more`，写方归 Mind，写方归属的语义确认见后续工作记录）；K15 选 A；K14 先让截断可见；M7 条件 3 轴②按轻口径认。
> **未签（不代签）**：`web/` 终局验收；写方归属的语义确认（"身体不得传" vs 传输转发）见后续工作记录。

**落地文件**：
- `execution-queue.md`：删除 L2 / D3 行；`web/` 依赖改为「D3 已闭（C-089）；终局验收待 owner 签」；顶部签收账改为 queue（11-20 裁定）；新增 owner 裁决块。
- `consensus-ledger.md`：新增 C-088（L2 闭合）、C-089（D3 收口）、C-090（一屏口径）。
- `tools/convergence-screen.sh`：未闭合段 >0 计入 fail；④ 读 queue、`signoff.toml` 标历史快照；终局文案区分「未闭合段 N 项」。
- `center/SESSION-DAG-IS-THE-CENTER.md`：M7 条件 3 轴②的轻口径 owner 注记。

**修后一屏读数（2026-12-16T14:18Z）**：未闭合段 **1 项（`web/`）** · 7 仓 dirty=0 · 证轨 D1/D2 OK · 证轨 D3 OK · docgen OK · `SIGNOFF(queue) ★ 未签` · `SIGNOFF(历史) signoff.toml gardener 2026-11-03（历史快照）` · **rc=1，分项判定 ★ 未达标（未闭合段 1 项）**。L2 已签、D3 已按新口径收口；`web/` 的终局验收不自签。

---

## 补 2 · 2026-12-16 22:37 owner 补签 `web/` + 确认写方 A（append-only）

> **授权**：owner（园丁）· 2026-12-16（Asia/Shanghai）· 原文：「1. 签web! 2. 接受推荐A! 其它按照你的建议来!」
> **落地**：`web/` 行删除；队列 mark「三项全部闭合」+「合拢签收」（owner 2026-12-16）；台账 C-091。
> **写方 A 确认**：`conversation` 由 Mind 写内容，anaphase 原样转运（不代写、不代决）；协议字段仍按「可选 + 尾窗 + 水位/`has_more`」推进（实施未做，归 queue）。
> **本机一屏读数（22:37Z 后）**：**rc=0** · 未闭合段 0 项（全部闭合）· 7 仓 dirty=0 · 证轨 D1/D2 OK · D3 OK · docgen OK · `SIGNOFF(queue)` = owner 合拢签收 · `SIGNOFF(历史)` = signoff.toml gardener 2026-11-03（历史快照）· 分项判定 = 达标（可判；未闭合段 0；合拢结论由 queue 签收，屏不自签）。
> 注：`/tmp/l2` 的证轨证据仍是临时目录；清理后需按 §5 重跑，不能把这次 rc=0 当永久绿。
