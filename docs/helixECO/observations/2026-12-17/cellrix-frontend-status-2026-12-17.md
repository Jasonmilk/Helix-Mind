# Cellrix 前端现状（回答 owner 2026-12-17 的问题）

> owner 问：“什么时候完善 Cellrix？我现在看不到类似 DSH / Claude Code / 元宝的前端。”
> 只记录现状，不改 Cellrix。

## 当前事实

- **现在只有终端 TUI**。`Cellrix/README.md` 写明：`cellrix-cli run` / `audit` 是
  当前唯一 UI 入口（另一条 `snapshot --mode stdio` 是无 TTY 等价链路）。
- **没有可访问的 Web 前端。** 独立的 `web/` 于 2026-11-05 被删除
  （`docs/deaths/DEATH-CERT-standalone-webui.md`，commit `725c66f`，
  原 1396 文件 / 18M）；`web-ui/` 只剩 2 个没有构建入口的组件文件。
  `README` 也明确说旧的一键直达浏览器入口 `up` 已不在本仓。
- 删除原因不是“没时间做”，而是：它原本只为“没有前端时也能看事件”而活；
  AG-UI 出口落地后这个存在理由消失了，所以按本生态“会死的才算活”被退役。
- `docs/PLAN.md` 里 T1b–T5 的 `web/` 路线是 **2026-09-17 的旧快照**；
  文件里的“现量提醒（2026-12-04）”已声明 `git ls-files web` = 0、不能按现行树判进度。

## 最近真的做了的前端工作

- `docs/PLAN-frontend-rework.md`（2026-12-11）：针对真机截图做 **TUI** 结构修正：
  F1 去空（空面板不占位）→ F2 比例（侧栏≤30%、输入贴底）→ F3 选中反馈 →
  F4 焦点语义 → F5 错误槽。
- 同日有落地提交（例如 F1 的 `8e9231a`；选中/焦点/宽度/失败槽在 12-11 的
  `c99f3bb`、`47c415f` 等）。这是 **TUI 修整**，不是 Web 前端。
- `docs/PLAN-interactive-surface.md`（2026-12-04，owner 已批为预案）：
  owner 五条里有“Cellrix 只是一个观察与交互窗口之一”“TUI 只在视觉表达时才需要”
  “交互体验底线：不低于 DSH 与 AG-UI”。但这是**预案**，不写日期排期。
- `docs/VISION.md` 说视图层可有 TUI / WebUI / 字符网格；不等于现在已有一个
  WebUI，也不等于它是当前优先项。

## 回答“什么时候”

**没有可诚实地给出的日期，也没有 owner 已批的 Web 前端实施项。**
当前 queue 没有 Web 前端；现有已批准的工作是 TUI 修正和生态接线。
若要做“类似 DSH / Claude Code / 元宝”的网页或桌面聊天界面，
那是一个**新的客户端项目**（需要 ADR/owner 选题），不能再复活已被判死的
`web/` 为默认；可以先说清它只消费 AG-UI/事件流，是视图层而不是第二真源。

**现在能用的入口**：终端里运行 `cellrix-cli run --mode stdio --exec <agent>`；
`anaphase-helix` 的 `cargo run --bin up -- --cockpit` 是生态的一键入口。
它不是浏览器页面。
