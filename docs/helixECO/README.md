# docs/helixECO —— 目录契约（**"新文件放哪"的唯一说明**）

> **2026-10-25 立。** 定这条契约的原因很具体：这里曾**平铺 94 个文件**（2026-10-09 一天的会话产物与权威卷混放，
> 谁该读哪个、哪些能删全靠记忆）⇒ 一次没有引用完整性检查的批量删除造成 11 条断链。
> **结论：目录本身要有契约，否则"整理"永远只能靠人重做一遍。**

## 一眼看懂（先读这张表再动手）

| 位置 | 放什么 | 判据（可复核） |
|---|---|---|
| **根（受管 · 逐名登记）** | 见下「★ 消费者」表逐名列出的根文件（生态总图 · 欠账 · 本契约 · 台账三件套 · 不可逆清单 · 验收备料） | **个数不写死**：`ls docs/helixECO/*.md \| wc -l` 现量；新增 ⇒ 同批登记本表 + 消费者表，否则断链 |
| `canon/` | **权威引用件**：他处/他仓按名引用，或代码 SSOT | 见下「消费者」表；改动属"动权威" |
| `register/` | **登记册**：`KNOWN_ISSUES.md` · `IP-LEDGER.md` | 只增不改；条目带 ID |
| `gen/` | **生成物**：`BRANCH-MAP.md` | 只由 `tools/branch-map.sh` 写；`--check` 过期即红；**禁手编** |
| `center/` | **中心命题与收敛计划**：`SESSION-DAG-IS-THE-CENTER.md` · `CONVERGENCE-M0-M7.md` | 改它 = 动**方向**，须人裁定 |
| `proposals/` | **提案与裁决**（`PROPOSAL-*` · `RULING-BRIEF-*`） | 带 `revisit-on`；**冻结条款必须写解冻条件** |
| `handoff/` | **交接与状态快照**（`HANDOFF.md` · `STATUS-<日期>.md`） | 只增不改；新快照另起文件 |
| `usage/` | **使用日志**（append-only）：`USAGE-candidate-tools.md` | 一行一条：`时间 · 命令 · 读数 · **行动变化**` |
| `observations/<YYYY-MM-DD>/` | **会话产物**（probe/verdict/dump/finding；**非权威**） | 按日期分目录；**不进根、不进 canon** |
| `patches/` | **补丁暂存**：`*.patch`（未应用件，**非权威**） | 不进根、不进 canon；应用后按「归档与删除」处理 |

## 命名（三条，够用）

1. **权威/生成物**：`UPPER-KEBAB.md`（`ECOSYSTEM.md` · `BRANCH-MAP.md` · `AITL-CONTRACT.md`）
2. **带日期的文档**：`UPPER-KEBAB-YYYY-MM-DD.md`（提案/裁决/状态快照）
3. **会话产物**：`lower-kebab-YYYY-MM-DD.(md|json)`，放在 `observations/<YYYY-MM-DD>/`
   · **禁**：中文文件名（历史遗留的两个已改名：`center/SESSION-DAG-IS-THE-CENTER.md` · `center/CONVERGENCE-M0-M7.md`）；`M0.5-dump` 这类**层级点号**名。

## ★ 消费者（**搬任何文件前，先看这张表**）

| 文件 | 谁按路径读/写它 |
|---|---|
| `register/KNOWN_ISSUES.md` · `usage/USAGE-candidate-tools.md` · `proposals/PROPOSAL-workitem-dag.md` · `canon/DIAGNOSIS-METHODS.md` | `tools/todo-ready.sh`（报告头与顾问模式） |
| `gen/BRANCH-MAP.md` | `tools/branch-map.sh`（**写**）+ `--check`（读） |
| `canon/ports.json` | `crates/helix-mind-core/src/config.rs`（端口 SSOT） |
| `canon/AITL-CONTRACT.md` | phyt-DNA `ADR-20261009-dangerous-action-shapes-must-be-blocked` 正文 |
| `center/*` | `ECOSYSTEM.md` §3（中心命题） |
| `DEBTS.md` | `tools/todo-ready.sh` + phyt-DNA 的 DEBTS 行（跨仓指路） |
| `ECOSYSTEM.md` | 生态总图 / 语义层入口；`tools/install-hooks.sh` · 各仓 README · §3 中心命题指向它 |
| `README.md`（本契约） | 目录契约自身；形态① 自检以 `--exclude=README.md` 排除它 |
| `execution-queue.md` | `tools/convergence-screen.sh`（「当前管道段」格）· `tools/check-queue-sha.py` · `ECOSYSTEM.md` 入口指针 |
| `consensus-ledger.md` | `tools/convergence-screen.sh`（台账 evidence）· `governance/triggers.toml` C-041 · `check_ci144_profile.py` |
| `pending-decisions.md` | `execution-queue.md`（与台账配对的「待裁」半） |
| `irreversible-actions.md` | `consensus-ledger.md`（不可逆动作留痕） |
| `agui-chapter-a-acceptance.md` | `execution-queue.md`（章 A 备料；**不代签**） |

⇒ **改路径 = 同一批改上表所有消费者**（工具内的路径字符串 + Rust 注释 + 他仓正文），否则就是断链。

## 归档与删除（**不靠记忆**）

- **历史全树**：tag `helixECO-before-cleanup-2026-10-25`（清理前 94 文件原样）⇒
  `git show helixECO-before-cleanup-2026-10-25:docs/helixECO/<名>` 可取回任何一份。
- **删文件前**：`git grep -F '<文件名>'` 全仓扫引用；引用 > 0 ⇒ **同批改指针**，否则别删。
  （待 phyt-DNA 的 `dangling-pointer-must-not-exist` 门落地后，这一步由门守；在那之前靠本条。）

## 变更记录

| 日期 | 变更 |
|---|---|
| 2026-10-25 | 立契约；16 个文件从根搬入 8 个子目录；两个中文名改为 UPPER-KEBAB；消费者 6 处同步；交叉引用 12 份文档改写；`branch-map` 生成物路径迁到 `gen/` |
| 2026-11-30 | 契约一格改准：根由「恰好 3」改为「逐名登记 · 个数现量」（实测根上 8 份均有真实消费者，搬走会当场断链）；消费者表补 5 行 + `patches/` 目录格 + 自检白名单同步；`ECOSYSTEM.md` 启动 SOP 改三行现量、§1 存态改指针、§8 **整节删**（历史在 `git log -- docs/helixECO/ECOSYSTEM.md` 与 tag `helixECO-before-cleanup-2026-10-25`）；自检白名单**未扩张**（按本契约「讲解不写完整字面路径」正解）。裁决依据：**运行事实 > 写死的确定性**（决策链-2） |

## ★ 搬迁/删除后：**自检命令（名字从 tag 动态派生，不许手列）**

手列名字必漏（2026-10-25 实测：我列了 8/17 个名字、又只扫 `docs/` ⇒ 报"残留 0"，而根 README 里有 3 处假话 + 2 处断链）。
**正确量法**：名字从归档 tag 派生，扫描面 = **全仓**，根上「受管文件」（见「★ 消费者」表逐名）不算残留；个数由 `ls docs/helixECO/*.md \| wc -l` 现量，**禁写死**。

```bash
# ★ 形态①（首选）：**字面路径存在性**——与"变更集"无关，连【变更之前就已断】的引用也抓得住。
#   实测教训：从 tag→HEAD 的 diff 派生名字，扫不到 `docs/helixECO/PROTECTION.md`（它**从未存在**）⇒ 半截版。
# ★ 选项必须写在路径【之前】：BSD grep 在第一个非选项参数（`.`）后**不再解析选项**
#   （实测两层坑：① 放在 `.` 之后 = 无效；② `--exclude` 匹配的是**基名** ⇒ 写完整路径永远不生效）
grep -rhoE --include='*.md' --include='*.sh' --include='*.rs' --include='*.yml' \
  --exclude=README.md 'docs/helixECO/[A-Za-z0-9_./-]+\.(md|json)' . \   # ★ --exclude 匹配【基名】，不是完整路径
 | sort -u | while read -r p; do [ -e "$p" ] || echo "★ 断链: $p"; done

# ★ 形态②（补充）：**搬运后**再看"旧名是否还被引用"（此时变更集才对）
git diff --name-only helixECO-before-cleanup-2026-10-25 HEAD -- docs/helixECO \
 | sed 's|.*/||' | sort -u | while read -r b; do
     git grep -nF "helixECO/$b" -- . \
       | grep -vE 'helixECO/(register|proposals|usage|canon|gen|center|handoff|observations)/' \
       | grep -vE "helixECO/(ECOSYSTEM|DEBTS)\.md" && echo "★ 残留引用: $b"
   done
```

> `--exclude=docs/helixECO/README.md` 是**必需**的：本契约自己就写着上面这些路径与 `已于 .* 清理` 这类样例串 ⇒ 不排除就会**自己命中自己**（假红/装饰品）。

**另加一条**（散文式说谎抓不住，靠人读）：搬完 `grep -rn '已于 .* 清理' README.md README.zh-CN.md docs/ --exclude=docs/helixECO/README.md`（同样排除契约自身）—— **假话比断链更坏：断链会报错，说谎不会**。
**★ 本门（形态①）的具名局限**：它抓不住**讲解性引用**——即"文档为了说明某条历史，把旧路径原文写出来"（今天实测被自己扫到两次：契约里的样例、以及 PLAN 的更正说明）。
⇒ 处理：讲解时**别写完整字面路径**（写"本目录下的 PROTECTION.md"这类）；确实要写 ⇒ 在契约里**具名登记**该例外（不许静默保留）。

## 入口：编排仓与合拢屏

- **任务编排（环/队列/触发器/术语/词汇表）** → `thinking/phyt-DNA的任务编排思路/README.md`（先读这一页）
- **一屏看全生态** → `bash helix-mind/tools/convergence-screen.sh`
- **合拢签收位**（人签，屏不自签） → `helix-mind/governance/signoff.toml`
