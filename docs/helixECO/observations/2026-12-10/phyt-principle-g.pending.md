# 待迁移：原则 G → phyt-DNA/VISION_self.md（2026-12-10）

**归属裁定（gardener）**：原则 G 属 phyt 的通用能力纪律，**通用源在 `phyt-DNA/VISION_self.md`**；
`helix-mind/docs/VISION.md` 现有那节是**投影 + 指针**。

**为什么还没迁**：phyt 的 pre-commit 跑 `ci-local`，当前 **3b 存量红 2 条 · 3c 逾期 5 条** ⇒ 拒绝提交
（"红不许溜出本机"）。这与"通用能力必须可提交"同族：**不许用 `--no-verify` 绕过**。

**迁移动作（phyt 转绿后原样执行）**：

1. 在 `phyt-DNA/VISION_self.md` 增一节（② 升级，须 gardener 批准 + 留痕——本条即有裁定）：

```md
## 七、通用能力的按需可用（2026-12-10 · gardener 裁定）

- **定义**：通用能力落盘后若无人知道、无人会调、撞墙时无人想起 ⇒ 与不存在等价，但多一份维护成本。
- **三条件**：可见 · 可消费 · 在需要的时刻出现。
- **机制**：撞墙信号 → 能力索引（与预测地图共用同一张表；现表在 `helix-mind/docs/helixECO/capabilities.md`）。
- **副本规则**：项目内只能是投影 + 指针；**删掉指针还能独立工作 ⇒ 第二事实源**。
- **判据**：索引每条路径必须存在（`helix-mind/tools/capability-index-check.py` 已实现）；无触发信号不得入索引。
- **地位**：机制 = 晶体；索引结构 / 消费率度量 = 胶体（未实装）。
```

2. 把 `helix-mind` 那份**降级为指针**（保留一节 + 指向 phyt），逻辑不两头维护；
3. 把 `capability-index-check.py` 视作**跨仓检测器候选**（见 asks `GROWTH.md#instrument-lies` 同一主题）。
