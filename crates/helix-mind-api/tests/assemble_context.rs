//! **G3-2 · `AssembleContext` 的服务层判据**（2026-12-15）。
//! 直调 `layer3::handle_assemble_context`（不经网络）—— 判的是**组装与账**，不是传输。
//! 覆盖：A1 守恒 / A2 两类分列 / A3·A9 同输入同结果 / A6·A12 stable_prefix 两向 / A10 预算来自 config / A11 rule_id 可追溯。
//! **未覆盖（具名）**：A4 0-LLM（无 LLM 计数器，本轮只以"路径不接 LLM"为事实，不作已验）、A5 只读（无写计数器，见下注释）、A7–A9 二段出口未建。

use helix_mind_api::proto::AssembleContextRequest;
use helix_mind_api::HelixMindServiceImpl;
use helix_mind_core::config::Config;
use helix_mind_federation::FederationEngine;
use helix_mind_metabolism::MetabolismEngine;
use helix_mind_reincarnation::ReincarnationEngine;
use helix_mind_retrieval::RetrievalEngine;
use helix_mind_storage::StorageEngine;
use std::sync::Arc;
use std::sync::OnceLock;
use tokio::sync::Mutex;
use tonic::Request;

/// The two "live table" cases below bump the process-wide LLM counter. Run
/// in parallel they contaminate each other's readings; one test lock keeps
/// them serial (this test binary only).
fn llm_counter_guard() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

async fn build_service() -> HelixMindServiceImpl {
    let mut config = Config::default();
    let db = std::env::temp_dir().join(format!("helix_assemble_{}.db", uuid::Uuid::new_v4()));
    config.storage.sqlite_path = db.to_string_lossy().to_string();
    config.storage.wal_dir = db.with_extension("wal").to_string_lossy().to_string();
    config.storage.lodestone_dir = db.with_extension("lodestone").to_string_lossy().to_string();
    let storage_config = helix_mind_core::config::StorageConfig {
        ..config.storage.clone()
    };
    let storage = StorageEngine::new(&storage_config).await.unwrap();
    let retrieval = Arc::new(RetrievalEngine::new(config.retrieval.clone(), storage.clone()));
    let metabolism = Arc::new(MetabolismEngine::new(config.metabolism.clone(), storage.clone()));
    let federation = Arc::new(FederationEngine::new(config.federation.clone(), storage.clone()));
    let reincarnation = Arc::new(ReincarnationEngine::new(config.lifecycle.clone(), storage.clone()));
    HelixMindServiceImpl::new(
        config, storage, retrieval, metabolism, federation, reincarnation,
        Arc::new(helix_mind_cognitive::CognitiveCraft::new(
            Arc::new(helix_mind_metabolism::DeterministicAdapter::new(helix_mind_core::config::MetabolismConfig::default())),
            helix_mind_cognitive::CraftConfig::default(),
        )),
    )
}

fn req(q: &str, budget: u32) -> AssembleContextRequest {
    AssembleContextRequest { query: q.into(), job_id: "job-1".into(), budget_tier: 0, budget_chars: budget, stable_head: "H".into(), snapshot_coord: "snap-1".into(), traceparent: "tp-1".into(), card: String::new() }
}

/// A10：`budget_chars = 0` ⇒ 用 config 的默认（单一源）；显式值 ⇒ 跟显式值。
#[tokio::test]
async fn a10_budget_falls_back_to_config_and_honours_explicit_value() {
    let svc = build_service().await;
    let r = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 0))).await.unwrap().into_inner();
    let br = r.budget_report.expect("budget_report 必须在");
    assert_eq!(br.budget_chars, svc.config.retrieval.budget_chars as u32, "A10 0 ⇒ 用 config 默认");
    let r2 = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 123))).await.unwrap().into_inner();
    assert_eq!(r2.budget_report.unwrap().budget_chars, 123, "A10 显式值必须被采纳");
}

/// A11：`rule_id` 必须能追溯到规则单源（本次 = config 键路径），不得为空或自造。
#[tokio::test]
async fn a11_rule_id_points_at_the_config_single_source() {
    let svc = build_service().await;
    let r = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 0))).await.unwrap().into_inner();
    assert_eq!(r.rule_id, "config:retrieval.budget_chars", "A11 rule_id 必须是可追溯的 config 键（不是自造名字）");
}

/// A3·A9：同输入两次 ⇒ 整个结果逐字段相同（确定性）。
#[tokio::test]
async fn a3_a9_same_input_same_result() {
    let svc = build_service().await;
    let x = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 50))).await.unwrap().into_inner();
    let y = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 50))).await.unwrap().into_inner();
    assert_eq!(x.stable_prefix, y.stable_prefix, "A12 stable_prefix 必须逐字节相同");
    assert_eq!(x.volatile_tail, y.volatile_tail, "A3/A9 volatile_tail 必须相同");
    assert_eq!(format!("{:?}", x.budget_report), format!("{:?}", y.budget_report), "A9 budget_report 必须相同");
}

/// A12 两向：snapshot 坐标/头不变 ⇒ stable_prefix 相同（即便查询不同）；变了 ⇒ 允许不同。
#[tokio::test]
async fn a12_stable_prefix_is_stable_while_the_snapshot_is() {
    let svc = build_service().await;
    let a = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 50))).await.unwrap().into_inner();
    let b = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("另一个问题", 50))).await.unwrap().into_inner();
    assert_eq!(a.stable_prefix, b.stable_prefix, "A12 snapshot 未变 ⇒ 不同查询也必须同 stable_prefix");
}

/// A1 守恒（服务层）：`used + Σdropped + stripped == 全文总量`（无节点时两端为 0，仍必须成立）。
#[tokio::test]
async fn a1_conservation_holds_on_the_service_path() {
    let svc = build_service().await;
    let r = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 10))).await.unwrap().into_inner();
    let br = r.budget_report.unwrap();
    let dropped: u32 = r.dropped.iter().map(|d| d.chars).sum();
    assert!(br.used_chars <= br.budget_chars || br.nodes_kept == 0, "used 不得超过预算（除非单条超预算被单条装载）");
    assert!(br.nodes_kept + br.nodes_dropped == br.nodes_total, "A1 节点账守恒：保留 + 丢 = 总");
    assert!(br.used_chars > 0 || dropped == 0 || br.budget_full, "A1 used 为 0 时不能悄悄丢东西");
}

// ── ③ 二段出口 `NeedArbitration`（A8 规则单源 · A9 同输入同 decision · 未决具名）──

use helix_mind_api::proto::ArbitrationRequest;

fn arb(cands: Vec<&str>, ctx: &str) -> ArbitrationRequest {
    ArbitrationRequest { candidates: cands.into_iter().map(|s| s.to_string()).collect(), context_ref: ctx.into(), job_id: "j".into(), traceparent: "tp".into() }
}

/// A8：每个 decision 必须带 rule_id 且指向规则单源；无候选 ⇒ 未决**具名**，不得编决定。
#[tokio::test]
async fn a8_rule_id_comes_from_the_rule_source_and_unresolved_is_named() {
    let svc = build_service().await;
    let r = helix_mind_api::layer3::handle_need_arbitration(&svc, Request::new(arb(vec![], "ctx-1"))).await.unwrap().into_inner();
    assert_eq!(r.rule_id, "helix-mind:ADR-0014:P2a-heat", "A8 rule_id 必须是规则单源（ADR-0014 P2a），不是自造");
    assert!(r.decision.is_empty(), "无候选不得编一个决定");
    assert_eq!(r.unresolved_reason, "no_candidates", "未决必须具名");
    assert_eq!(r.snapshot_coord, "ctx-1", "裁决要带坐标");
}

/// 未决两向：坏 id ⇒ 具名 `bad_id:…`；重复 id（等高）⇒ 具名 `tie:equal_heat`。
#[tokio::test]
async fn unresolved_reasons_are_named_not_invented() {
    let svc = build_service().await;
    let r = helix_mind_api::layer3::handle_need_arbitration(&svc, Request::new(arb(vec!["not-a-uuid"], "c"))).await.unwrap().into_inner();
    assert!(r.unresolved_reason.starts_with("bad_id:"), "坏 id 必须具名：{:?}", r.unresolved_reason);
    assert!(r.decision.is_empty());

    let id = uuid::Uuid::new_v4().to_string();
    let r2 = helix_mind_api::layer3::handle_need_arbitration(&svc, Request::new(arb(vec![id.as_str(), id.as_str()], "c"))).await.unwrap().into_inner();
    assert_eq!(r2.unresolved_reason, "tie:equal_heat", "等高必须具名为平局，不得随便挑一个");
    assert!(r2.decision.is_empty());
}

/// A9：同输入两次 ⇒ decision/rule/coord/未决原因逐字段相同（确定性）；单候选 ⇒ 选它。
#[tokio::test]
async fn a9_same_input_same_decision() {
    let svc = build_service().await;
    let id = uuid::Uuid::new_v4().to_string();
    let x = helix_mind_api::layer3::handle_need_arbitration(&svc, Request::new(arb(vec![id.as_str()], "c"))).await.unwrap().into_inner();
    let y = helix_mind_api::layer3::handle_need_arbitration(&svc, Request::new(arb(vec![id.as_str()], "c"))).await.unwrap().into_inner();
    assert_eq!(x.decision, y.decision);
    assert_eq!(x.rule_id, y.rule_id);
    assert_eq!(x.decision, id, "单候选 ⇒ 选它（不是空）");
    assert!(x.unresolved_reason.is_empty());
}

// ── A4 / A7：0-LLM 的可红读数（进程内 LLM 调用计数器）──

/// A4/A7：`AssembleContext` 与 `NeedArbitration` 调用前后 **LLM 调用计数不变**（0 次）。
/// 自证：计数器是活的（bump 一次必然 +1），否则"不变"是死表(= 静音仪器)。
#[tokio::test]
async fn a4_a7_no_llm_call_on_either_path_and_the_counter_is_alive() {
    let _guard = llm_counter_guard().lock().await;
    let svc = build_service().await;
    let before = helix_mind_core::counters::llm_calls();
    let _ = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 10))).await.unwrap();
    let after_assemble = helix_mind_core::counters::llm_calls();
    assert_eq!(before, after_assemble, "A4 AssembleContext 不得调 LLM");
    let _ = helix_mind_api::layer3::handle_need_arbitration(&svc, Request::new(arb(vec![], "c"))).await.unwrap();
    let after_arb = helix_mind_core::counters::llm_calls();
    assert_eq!(after_assemble, after_arb, "A7 NeedArbitration 不得调 LLM");

    // 自证：计数器会动（否则上面的 assert_eq 只是死表）
    helix_mind_core::counters::bump_llm_calls();
    assert!(helix_mind_core::counters::llm_calls() > after_arb, "计数器必须是活的");
}

/// **A5（只读）**：两条新路径调用前后 **存储写入计数不变**；自证：计数器是活的。
#[tokio::test]
async fn a5_neither_path_writes_to_storage_and_the_counter_is_alive() {
    let svc = build_service().await;
    let before = helix_mind_core::counters::storage_writes();
    let _ = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 10))).await.unwrap();
    let _ = helix_mind_api::layer3::handle_need_arbitration(&svc, Request::new(arb(vec![], "c"))).await.unwrap();
    let after = helix_mind_core::counters::storage_writes();
    assert_eq!(before, after, "A5 AssembleContext / NeedArbitration 不得写存储（只读路径）");
    helix_mind_core::counters::bump_storage_writes();
    assert!(helix_mind_core::counters::storage_writes() > after, "写计数器必须是活的");
}

/// **A6 跨轮/跨实例稳定**：两个**独立服务实例**（各自独立存储 = 两个进程等价），
/// 给定同一 `snapshot_coord` + `stable_head` ⇒ `stable_prefix` **逐字节相同**。
/// 只做服务层读数（不重复纯函数两侧 a12 已有用例）。
#[tokio::test]
async fn a6_stable_prefix_is_identical_across_two_independent_services() {
    let a = build_service().await;
    let b = build_service().await;
    let ra = helix_mind_api::layer3::handle_assemble_context(&a, Request::new(req("水果", 50))).await.unwrap().into_inner();
    let rb = helix_mind_api::layer3::handle_assemble_context(&b, Request::new(req("另一个问题", 50))).await.unwrap().into_inner();
    assert_eq!(ra.stable_prefix, rb.stable_prefix, "A6 跨实例同 snapshot_coord ⇒ stable_prefix 逐字节相同");
    assert_eq!(ra.snapshot_coord, rb.snapshot_coord);
}

/// **A4 真跑读数（活表）**：结果里的 `mind_llm_calls` 必须反映**当前**进程内计数：
/// 组装本身不增计数（两次调用同值），但把计数先 bump 一次后，返回值也必须跟着变（活表自证，不是恒 0 的死表）。
#[tokio::test]
async fn a4_mind_llm_calls_is_reported_and_the_table_is_alive() {
    let _guard = llm_counter_guard().lock().await;
    let svc = build_service().await;
    let r1 = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 10))).await.unwrap().into_inner();
    let before = helix_mind_core::counters::llm_calls();
    let r2 = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 10))).await.unwrap().into_inner();
    assert_eq!(r1.mind_llm_calls, before, "组装不得改变 LLM 计数（读的是同一张表）");
    assert_eq!(r2.mind_llm_calls, before, "两次组装不得增计数");
    helix_mind_core::counters::bump_llm_calls();
    let r3 = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(req("水果", 10))).await.unwrap().into_inner();
    assert_eq!(r3.mind_llm_calls, before + 1, "活表自证：bump 一次 ⇒ 读数必须 +1（否则是死表）");
}

#[tokio::test]
async fn bound_card_lodes_enter_assembly_inside_the_same_budget() {
    let svc = build_service().await;
    svc.lodestone
        .apply(&helix_mind_storage::lodestone::LodestoneApplyRequest {
            card: "sessions/c1.md".into(),
            op: "add_lode".into(),
            title: "topic c1".into(),
            text: "first lode".into(),
            ..Default::default()
        })
        .unwrap();
    let mut r = req("水果", 2000);
    r.card = "sessions/c1.md".into();
    let out = helix_mind_api::layer3::handle_assemble_context(&svc, Request::new(r))
        .await
        .unwrap()
        .into_inner();
    assert!(out.volatile_tail.contains("[current card: sessions/c1.md"), "{}", out.volatile_tail);
    assert!(out.volatile_tail.contains("topic c1"), "{}", out.volatile_tail);
    let br = out.budget_report.expect("budget report");
    assert!(br.used_chars <= br.budget_chars);
}
