# 契约三轴普查（2026-12-09）

只查"**声明了却没人接**"这一族（同族于死按钮 `K16-M14` 与 `NodeType` 双侧漂移）。

## 轴 1 · 节点类型：无缺口（消费者是产出的超集）

```
anaphase 产出：ActionButton · Metrics · StateTree · TextPanel      （4/8）
Cellrix 覆盖：ActionButton · CodeDiff · Metrics · ProgressBar · StateTree · TagStrip · TextPanel · Unknown（8/8）
```

⇒ 消费者覆盖全部，未知类型还有 `Unknown` 兜底。**这一轴是健康的**。

## 轴 2 · 动作：今天修好（有机器检查）

`tests/declared_actions_have_handlers.rs`：声明的 `action_id` 必须 ⊆ 已处理清单。
发现时：`confirm_action`（`confirm_intent`）无处理者，从上线起按下必失败 ⇒ 已删。

## 轴 3 · metrics：**四个键，零消费者**（写-only 面）

| 键 | 产方 | 读方（Cellrix） |
|---|---|---|
| `ecosystem_up` | anaphase | **0** |
| `ecosystem_total` | anaphase | **0** |
| `ledger_entries` | anaphase | **0** |
| `episode_step` | anaphase | **0** |

⇒ 这些数字**一直在发**，屏幕上一个都没用。它们正好是 `when` 条件的**天然求值对象**
（条件只读快照自己的 metrics），但**今天没有任何节点写 `when`** ⇒ 见 `PLAN-interactive-surface.md` 附录 D 的具名欠账。

## 结论

| 轴 | 状态 |
|---|---|
| 节点类型 | **健康**（消费者超集 + 未知兜底） |
| 动作 | **已加门**（声明必须 ⊆ 处理） |
| metrics | **写-only**：可作 `when` 的底座，缺第一个使用者 |

**下一步建议**：给 `metrics` 加一条同样的机器检查——**每个被产出的键必须在某处被读到**，
否则"发了没人看"与"没发"在读数上完全相同（同族于计进度 §"跳过必须被计数"）。
