use helix_mind_core::graph::*;
use helix_mind_core::config::*;
use helix_mind_storage::StorageEngine;
use helix_mind_storage::WritePriority;
use helix_mind_retrieval::{RetrievalEngine, FakeAdapter};
use helix_mind_metabolism::decay::DecayEngine;
use helix_mind_core::symbolic::SymbolicSolver;
use helix_mind_core::symbolic::LogicAssertion;
use helix_mind_core::symbolic::Predicate;
use uuid::Uuid;
use std::sync::Arc;

async fn create_test_storage() -> Arc<StorageEngine> {
    // 临时**文件**库，不是 `:memory:`（r2d2 池的每条 `:memory:` 连接都是私有空库，
    // schema 只在其中一条上 ⇒ 并发偶发 `no such table`）。见 `sqlite_pool.rs:477`。
    //
    // 顺带修掉原先写死的共享目录：`/tmp/test_human_view`、`/tmp/test_parquet`、
    // `/tmp/test_wal` 与本仓 `helix-mind-federation/tests/outbound_gate_test.rs`
    // 是**同名字面量**，两个测试二进制并行跑时会互相踩。改为按 uuid 各自独立。
    let db = std::env::temp_dir().join(format!("hm_cli_{}.db", Uuid::new_v4()));
    let base = db.to_string_lossy().to_string();
    let config = StorageConfig {
        sqlite_path: base.clone(),
        human_view_dir: format!("{base}.human_view"),
        human_view_max_size_mb: 1,
        lodestone_dir: format!("{base}.lodestone"),
        node_cache_capacity: 100,
        deep_cold_dir: format!("{base}.deep_cold"),
        deferred_write_interval_sec: 60,
        l3_merge_similarity_threshold: 0.85,
        parquet_dir: format!("{base}.parquet"),
        topology_max_nodes: 100000,
        vector_similarity_threshold: 0.7,
        wal_enabled: true, // 文件库：可用 WAL（`:memory:` 才需关闭）
        wal_dir: format!("{base}.wal"),
    };
    StorageEngine::new(&config).await.unwrap()
}

fn create_l2_node(content: &str, utility: f64) -> Node {
    Node {
        id: Uuid::new_v4(),
        node_type: NodeType::L2,
        content: NodeContent::Text(content.to_string()),
        dominance: 0.5,
        utility,
        heat: 0.5,
        is_hypothetical: false,
        is_recessive: false,
        sensitivity: Some(Sensitivity::Public),
        generation: 1,
        created_at: chrono::Utc::now(),
        last_accessed_at: chrono::Utc::now(),
        access_count: 0,
        initial_impact: 0.5,
        corrected_by: None,
        notes: None,
        corroborations: 0,
        attribution_ledger: vec![],
        source: NodeSource::Local,
        high_risk: false,
        abstract_provenance: None,
        derived_from: vec![],
        // P0 (ADR-0011): L2 nodes are Low subject-dependency, Liquid phase.
        phase_state: PhaseState::Liquid,
        subject_dependency: SubjectDependency::Low,
        meta: PhaseMeta::default(),
    }
}

#[tokio::test]
async fn test_write_and_retrieve_node() {
    let storage = create_test_storage().await;
    let node = create_l2_node("Rust memory safety", 0.8);
    let node_id = node.id;

    storage.write_node(node.clone(), WritePriority::Critical).await.unwrap();

    let retrieved = storage.get_nodes_by_ids(&[node_id]).await.unwrap();
    assert_eq!(retrieved.len(), 1);
    assert_eq!(retrieved[0].utility, 0.8);
    // P0 (ADR-0011): phase-state & subject-dependency survive the SQLite round-trip.
    assert_eq!(retrieved[0].phase_state, PhaseState::Liquid);
    assert_eq!(retrieved[0].subject_dependency, SubjectDependency::Low);
    assert_eq!(retrieved[0].meta.concentration, Concentration::Dissolved);
    assert_eq!(retrieved[0].meta.tension, 0.0);
}

#[tokio::test]
async fn test_retrieval_engine_basic() {
    let storage = create_test_storage().await;

    let node_a = create_l2_node("A leads to B", 0.9);
    let node_b = create_l2_node("B is the result", 0.9);
    let id_a = node_a.id;
    let id_b = node_b.id;

    storage.write_node(node_a.clone(), WritePriority::Critical).await.unwrap();
    storage.write_node(node_b.clone(), WritePriority::Critical).await.unwrap();

    let edge = Edge {
        source_id: id_a,
        target_id: id_b,
        weight: 0.9,
        relation_type: RelationType::Causal,
        is_soft: false,
    };
    storage.add_edge(&edge).await.unwrap();

    let retrieval_config = RetrievalConfig {
        stopwords: Vec::new(),
        beam_width: 3,
        // ADR-0042 D0: no threshold workaround needed — the gate is relative
        // to the activation mass, so a 1-hop leaf survives the default τ=0.02.
        // (`weight_threshold: 0.2` used to be required to slip under the
        // absolute 0.8 gate, which sat above the first-hop ceiling α.)
        max_nodes_per_query: 100,
        dead_end_penalty_factor: 0.8,
        max_hops: 5,
        soft_edge_decay_factor: 0.8,
        soft_edge_min_weight: 0.1,
        tentative_edge_weight: 0.3,
        ..Default::default()
    };
    // P0.5: inject the deterministic FakeAdapter as the start-node extractor.
    let mut fake = FakeAdapter::new();
    fake.add("test", vec![id_a]);
    let retrieval = RetrievalEngine::with_extractor(
        retrieval_config,
        storage.clone(),
        Arc::new(fake),
    );

    let energy = EnergyContext {
        token_budget: 1000,
        heliotropism: 0.0,
        pulse: 0.3,
        vigilance: 0.2,
        latency_limit_ms: 500,
        system_load: 0.0,
        familiarity: 0.5,
        impasse_depth: 0,
        budget_tier: BudgetTier::Augmentable,
    };

    let result = retrieval.query(
        "test",
        CognitiveMode::Anchor,
        &energy,
        false,
        false,
        AutonomyLevel::Open,
    ).await.unwrap();

    // P0.5: extraction is now wired (FakeAdapter), so the pipeline must return
    // real nodes — start node A and its causal neighbor B.
    let returned: Vec<uuid::Uuid> = result.nodes.iter().map(|n| n.id).collect();
    assert!(!result.nodes.is_empty(), "retrieval must return nodes via FakeAdapter");
    assert!(
        returned.contains(&id_a) && returned.contains(&id_b),
        "skilled traversal should reach B from A via the causal edge"
    );
    println!("Impasse: {:?}, stages: {}", result.impasse_level, result.stages_attempted);
}

#[tokio::test]
async fn test_damped_momentum_decay() {
    let storage = create_test_storage().await;
    let node = create_l2_node("Important knowledge", 1.0);
    storage.write_node(node.clone(), WritePriority::Critical).await.unwrap();

    let decay_engine = DecayEngine::new(0.95, 0.15, storage.clone());

    let new_utility = decay_engine.apply_decay(&node, 0.5).await.unwrap();
    assert!(new_utility > 0.94);

    let mut updated = node.clone();
    updated.utility = new_utility;
    for _ in 0..10 {
        updated.utility = decay_engine.apply_decay(&updated, 0.8).await.unwrap();
    }
    assert!(updated.utility < 0.6);
}

#[tokio::test]
async fn test_symbolic_solver_contradiction() {
    let solver = SymbolicSolver::new();

    let new = vec![LogicAssertion {
        subject: "action.rm".into(),
        predicate: Predicate::Causes,
        object: "cleanup".into(),
    }];
    let l0 = vec![LogicAssertion {
        subject: "action.rm".into(),
        predicate: Predicate::Prevents,
        object: "cleanup".into(),
    }];

    assert!(solver.check_clash(&new, &l0, &[]).is_err());
}

#[tokio::test]
async fn test_user_trait_serialization() {
    use helix_mind_core::persona::{UserTraitNode, TraitType, NodeLifecycle};

    let node = UserTraitNode {
        node_id: Uuid::new_v4(),
        trait_type: TraitType::Preference,
        confidence: 0.9,
        evidence: vec![],
        abstract_provenance: Some("Based on observations".into()),
        lifecycle: NodeLifecycle::CreatorImprint,
        evidence_solidified_at: Some(chrono::Utc::now()),
        created_generation: 1,
        last_updated_generation: 1,
    };

    let json = serde_json::to_string(&node).unwrap();
    let back: UserTraitNode = serde_json::from_str(&json).unwrap();
    assert_eq!(back.confidence, 0.9);
    assert_eq!(back.lifecycle, NodeLifecycle::CreatorImprint);
}
