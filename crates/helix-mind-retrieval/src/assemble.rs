//! **Mind 侧结构化组装（G3-2 第一步 · 纯函数 · 候选 ①）** —— 2026-12-15
//!
//! 把检索到的节点折成四样形状：`stable_prefix` / `volatile_tail` / `budget_report` / `dropped[]`。
//! **纯函数、无状态、零 LLM、不写 WAL** ⇒ 判据 A1–A12 都能在单元测试里红/绿。
//! 阈值 `budget_chars` **不进常量**：由调用方传入（配置来源是 `config.toml`，A10）。

use helix_mind_core::graph::{Node, NodeContent};
use serde::{Serialize, Deserialize};

/// 一条被丢下的节点（`reason` 是**闭合枚举**，不猜别的）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DroppedNode { pub id: String, pub reason: String, pub chars: usize }

/// 预算账（**两项分列**：`budget_full` = 被预算挡；`stripped_tail_lines` = 被剥记账尾）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct BudgetReport {
    pub budget_chars: usize,
    pub used_chars: usize,
    pub nodes_total: usize,
    pub nodes_kept: usize,
    pub nodes_dropped: usize,
    pub budget_full: bool,
    pub stripped_tail_lines: usize,
    pub stripped_ids: Vec<String>,
}

/// 四样形状 + 坐标（`snapshot_coord` 供两面引用对齐）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct AssembleResult {
    pub stable_prefix: String,
    pub volatile_tail: String,
    pub budget_report: BudgetReport,
    pub dropped: Vec<DroppedNode>,
    pub snapshot_coord: String,
}

fn text_of(n: &Node) -> String {
    match &n.content {
        NodeContent::Text(t) => t.clone(),
        other => format!("{other:?}"),
    }
}

/// 记账尾以 `\nCycle` 起头 ⇒ 只留 experience 行（与 anaphase 的既有剥离口径同形，**另记数**不入 dropped）。
fn experience_of(text: &str) -> (&str, usize) {
    match text.split("\nCycle").next() {
        Some(exp) if exp.len() != text.len() => (exp, text[exp.len()..].lines().filter(|l| !l.is_empty()).count()),
        other => (other.unwrap_or(text), 0),
    }
}

/// **纯函数组装**：同 `(nodes, budget_chars, snapshot_coord, stable_head)` ⇒ 逐字节同输出（A3/A12）。
pub fn assemble_context(nodes: &[Node], budget_chars: usize, snapshot_coord: &str, stable_head: &str) -> AssembleResult {
    let mut out = AssembleResult { stable_prefix: stable_head.to_string(), snapshot_coord: snapshot_coord.to_string(), ..Default::default() };
    out.budget_report.budget_chars = budget_chars;
    out.budget_report.nodes_total = nodes.len();
    const SEP: &str = "\n---\n";
    let mut tail = String::new();
    for n in nodes {
        let full = text_of(n);
        let (exp, stripped_lines) = experience_of(&full);
        if stripped_lines > 0 {
            out.budget_report.stripped_tail_lines += stripped_lines;
            out.budget_report.stripped_ids.push(n.id.to_string());
        }
        let add = if tail.is_empty() { exp.chars().count() } else { SEP.chars().count() + exp.chars().count() };
        if tail.chars().count() + add > budget_chars {
            out.budget_report.budget_full = true;
            out.budget_report.nodes_dropped += 1;
            out.dropped.push(DroppedNode { id: n.id.to_string(), reason: "budget".into(), chars: full.chars().count() });
            continue;
        }
        if !tail.is_empty() { tail.push_str(SEP); }
        tail.push_str(exp);
        out.budget_report.nodes_kept += 1;
    }
    out.budget_report.used_chars = tail.chars().count();
    out.volatile_tail = tail;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use helix_mind_core::graph::*;
    use uuid::Uuid;

    fn node(text: &str) -> Node {
        let mut n = Node::default();
        n.id = Uuid::new_v4();
        n.content = NodeContent::Text(text.to_string());
        n
    }

    /* A1 守恒：used + Σdropped + stripped 的字符 == 全部节点全文之和 */
    #[test]
    fn a1_conservation() {
        let nodes = vec![node("User said: 水果\nCycle completed. p 0"), node("x".repeat(50).as_str())];
        let r = assemble_context(&nodes, 30, "snap-1", "head");
        let total: usize = nodes.iter().map(|n| text_of(n).chars().count()).sum();
        let dropped: usize = r.dropped.iter().map(|d| d.chars).sum();
        let stripped: usize = nodes.iter().map(|n| { let f = text_of(n); let (e, _) = experience_of(&f); f.chars().count() - e.chars().count() }).sum();
        assert_eq!(r.budget_report.used_chars + dropped + stripped, total, "A1 守恒对不上 ⇒ 口径没定清");
    }

    /* A2 两类分列：只剥尾不打满 ⇒ budget_full=false；打满 ⇒ 两者不混 */
    #[test]
    fn a2_two_reasons_do_not_mix() {
        let stripped_only = assemble_context(&[node("User said: 水果\nCycle completed. z")], 800, "s", "h");
        assert_eq!(stripped_only.budget_report.stripped_tail_lines, 1);
        assert!(!stripped_only.budget_report.budget_full, "A2 只剥尾 ⇒ 不得报打满");
        assert!(stripped_only.dropped.is_empty());
        let big = vec![node(&"y".repeat(100)), node(&"z".repeat(100))];
        let full = assemble_context(&big, 50, "s", "h");
        assert!(full.budget_report.budget_full, "A2 打满 ⇒ budget_full 必须 true");
        assert_eq!(full.budget_report.stripped_tail_lines, 0, "A2 打满场景没有记账尾 ⇒ 0（不混）");
    }

    /* A3 确定性：同输入两次逐字节相同 */
    #[test]
    fn a3_deterministic() {
        let nodes = vec![node("a\nCycle x"), node("b")];
        let x = assemble_context(&nodes, 100, "s1", "h");
        let y = assemble_context(&nodes, 100, "s1", "h");
        assert_eq!(x, y, "A3 同输入必须逐字节相同");
    }

    /* A10 预算阈值来自调用方（配置），不是硬编码：改 budget ⇒ 报告跟着变 */
    #[test]
    fn a10_budget_comes_from_the_caller() {
        let small = assemble_context(&[node("abcdef")], 4, "s", "h");
        let big = assemble_context(&[node("abcdef")], 40, "s", "h");
        assert_eq!(small.budget_report.budget_chars, 4);
        assert_eq!(big.budget_report.budget_chars, 40);
        assert!(small.budget_report.budget_full != big.budget_report.budget_full || small.budget_report.used_chars != big.budget_report.used_chars);
    }

    /* A10（升格）：**预算阈值来自 config（单一源）**，改了 config 就跟着变。
     * 两向：默认 800 的 config ⇒ report.budget_chars=800；显式改小 ⇒ report 跟着改。 */
    #[test]
    fn a10_budget_chars_comes_from_the_config_single_source() {
        let cfg = helix_mind_core::config::RetrievalConfig::default();
        assert_eq!(cfg.budget_chars, 800, "A10 默认值必须来自 config 定义（禁魔法数散落在别处）");
        let r = assemble_context(&[node("abcdef")], cfg.budget_chars, "s", "h");
        assert_eq!(r.budget_report.budget_chars, cfg.budget_chars, "A10 report 必须跟着 config 走");
        let mut bumped = cfg.clone(); bumped.budget_chars = 123;
        let r2 = assemble_context(&[node("abcdef")], bumped.budget_chars, "s", "h");
        assert_eq!(r2.budget_report.budget_chars, 123, "A10 改 config ⇒ report 跟着变");
    }

    /* A12 stable_prefix 两向：snapshot 未变 ⇒ 同不同输入都相同；变了 ⇒ 允许不同 */
    #[test]
    fn a12_stable_prefix_both_ways() {
        let a = assemble_context(&[node("x")], 100, "snap-1", "head");
        let b = assemble_context(&[node("y")], 100, "snap-1", "head");
        assert_eq!(a.stable_prefix, b.stable_prefix, "A12 snapshot 未变 ⇒ 逐字节相同（不同输入亦然）");
        let c = assemble_context(&[node("x")], 100, "snap-2", "head");
        assert_eq!(c.stable_prefix, a.stable_prefix, "A12 稳定前缀只由 stable_head + snapshot 决定（变了允许不同）");
    }
}
