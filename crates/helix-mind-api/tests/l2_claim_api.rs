//! P4 read-only L2 claim API integration: persisted signed claim → RPC list/get.

use helix_mind_api::proto::{L2AdmitDerivationRequest, L2ClaimGetRequest, L2ClaimListRequest, L2DerivationPremise, L2VerifyDerivationRequest};
use helix_mind_api::{claim_api, server::claim_signers_path, HelixMindServiceImpl};
use helix_mind_core::config::Config;
use helix_mind_core::graph::{ContributorRole, ContributorType, EvidenceType, HonorStamp};
use helix_mind_core::l2_claim::*;
use helix_mind_storage::StorageEngine;
use std::sync::Arc;
use tonic::Request;

use chrono::{DateTime, Utc};
use ed25519_dalek::SigningKey;

fn hk() -> SigningKey { SigningKey::from_bytes(&[51u8; 32]) }
fn xk() -> SigningKey { SigningKey::from_bytes(&[61u8; 32]) }
fn when() -> DateTime<Utc> { DateTime::parse_from_rfc3339("2026-12-21T00:00:00Z").unwrap().with_timezone(&Utc) }
fn stamp(name: &str, kind: ContributorType, role: ContributorRole, l0: Option<&str>, key: &SigningKey) -> HonorStamp {
    HonorStamp { contributor_name: name.into(), contributor_type: kind, l0_hash: l0.map(str::to_string),
        contributor_role: Some(role), public_key: Some(hex::encode(key.verifying_key().to_bytes())),
        evidence_type: EvidenceType::HumanCitation, citation: None, timestamp: when(),
        original_cid: String::new(), signature: String::new() }
}
fn sign(mut c: ClaimVersion) -> ClaimVersion {
    let msg = c.signing_message().unwrap();
    let cid = c.content_cid().unwrap();
    for (a, k) in c.authors.iter_mut().zip([hk(), xk()]) {
        a.original_cid = cid.clone();
        a.signature = hex::encode(ed25519_dalek::Signer::sign(&k, &msg).to_bytes());
    }
    c
}
fn signers() -> SignerDirectory {
    let mut d = SignerDirectory::default();
    d.register_human("Jason", hk().verifying_key()).unwrap();
    d.register_helix("l0:test-dash", xk().verifying_key()).unwrap();
    d
}
fn signed_claim() -> ClaimVersion {
    let mut c = ClaimVersion { claim_id: "first_law".into(), version: 1, name: "热力学第一定律".into(), language: "zh".into(), claim_kind: ClaimKind::Law,
        aliases: vec!["闭系能量守恒".into()], gloss: "闭系能量守恒".into(),
        formal: Some(FormalStatement { grammar_id: "algebra-v0".into(),
            expression: Statement::Eq { lhs: Expr::var("Q"), rhs: Expr::var("Q") } }),
        scope: vec!["thermo".into()], assumptions: vec![], sources: vec!["src".into()], authors: vec![
            stamp("Jason", ContributorType::Human, ContributorRole::Originator, None, &hk()),
            stamp("Helix 7th Dash", ContributorType::Helix, ContributorRole::Registrar, Some("l0:test-dash"), &xk()),
        ], slots: vec![SlotDef { slot_id: "s1".into(), requirement: "source".into() }],
        retraction_condition: Some("when contradicted".into()), supersedes: None };
    c = sign(c); c
}

async fn build_service(db: &std::path::Path, signer_dir: SignerDirectory) -> HelixMindServiceImpl {
    let mut config = Config::default();
    config.storage.sqlite_path = db.to_string_lossy().to_string();
    config.storage.wal_dir = db.with_extension("wal").to_string_lossy().to_string();
    config.storage.lodestone_dir = db.with_extension("lodestone").to_string_lossy().to_string();
    std::fs::write(claim_signers_path(&config.storage.sqlite_path), signer_dir.to_json().unwrap()).unwrap();
    let storage = StorageEngine::new(&config.storage).await.unwrap();
    let retrieval = Arc::new(helix_mind_retrieval::RetrievalEngine::new(config.retrieval.clone(), storage.clone()));
    let metabolism = Arc::new(helix_mind_metabolism::MetabolismEngine::new(config.metabolism.clone(), storage.clone()));
    let federation = Arc::new(helix_mind_federation::FederationEngine::new(config.federation.clone(), storage.clone()));
    let reincarnation = Arc::new(helix_mind_reincarnation::ReincarnationEngine::new(config.lifecycle.clone(), storage.clone()));
    HelixMindServiceImpl::new(config, storage, retrieval, metabolism, federation, reincarnation,
        Arc::new(helix_mind_cognitive::CognitiveCraft::new(
            Arc::new(helix_mind_metabolism::DeterministicAdapter::new(helix_mind_core::config::MetabolismConfig::default())),
            helix_mind_cognitive::CraftConfig::default(),
        )))
}

#[tokio::test]
async fn list_and_get_only_citable_signed_claims() {
    let db = std::env::temp_dir().join(format!("helix_claim_api_{}.db", uuid::Uuid::new_v4()));
    let svc = build_service(&db, signers()).await;
    let mut ledger = ClaimLedger::with_directory(signers());
    let c = signed_claim(); ledger.add_claim(c.clone()).unwrap();
    ledger.add_source(SourceRecord { source_id: "src".into(), url: "https://example.invalid/x".into(),
        permanent_ref: Some("oldid:1".into()), fetched_at: "2026-12-21T00:00:00Z".into(),
        content_hash: "sha256:test".into(), excerpt: "x".into(), source_class: "primary".into(), license: None }).unwrap();
    ledger.add_edge(EdgeCandidate { edge_id: "edge".into(), target_claim_id: "first_law".into(), target_version: 1,
        target_slot_id: "s1".into(), kind: EvidenceKind::Source, source_ref: "src".into(), premises: vec![] });
    ledger.admit("edge", "verifier");
    {
        let mut store = svc.storage.claims.lock().await;
        for e in ledger.events() { store.append(e).unwrap(); }
    }
    let list = claim_api::handle_list(&svc, Request::new(L2ClaimListRequest {
        query: "热力学".into(), include_non_citable: false, limit: 10,
    })).await.unwrap().into_inner();
    assert_eq!(list.total, 1); assert_eq!(list.claims.len(), 1);
    let card = &list.claims[0];
    assert_eq!(card.name, "热力学第一定律");
    assert_eq!(card.use_class, "citable");
    assert_eq!(card.language, "zh"); assert_eq!(card.claim_kind, "law");
    assert_eq!(card.phase, "crystal");
    assert_eq!(card.supported, 1); assert_eq!(card.total, 1);
    assert!(card.formal_json.contains("algebra-v0"));
    assert_eq!(card.source_ids, vec!["src".to_string()]);
    let empty = claim_api::handle_list(&svc, Request::new(L2ClaimListRequest {
        query: "no-such".into(), include_non_citable: false, limit: 10,
    })).await.unwrap().into_inner();
    assert_eq!(empty.total, 0); assert!(empty.claims.is_empty());
    let got = claim_api::handle_get(&svc, Request::new(L2ClaimGetRequest { claim_id: "first_law".into() })).await.unwrap().into_inner();
    assert!(got.found); assert_eq!(got.claim.unwrap().claim_id, "first_law");
    let miss = claim_api::handle_get(&svc, Request::new(L2ClaimGetRequest { claim_id: "missing".into() })).await.unwrap().into_inner();
    assert!(!miss.found); assert!(miss.claim.is_none());
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_file(claim_signers_path(&db.to_string_lossy()));
}

fn thermo_claim(id: &str, formal: FormalStatement, scope: &[&str]) -> ClaimVersion {
    let display = match id { "c1" => "热力学第一定律", "c3" => "准静态定压功", "target" => "定压热关系", _ => id };
    let mut c = ClaimVersion { claim_id: id.into(), version: 1, name: display.into(), aliases: vec![], language: "zh".into(), claim_kind: ClaimKind::Law,
        gloss: id.into(), formal: Some(formal), scope: scope.iter().map(|s| s.to_string()).collect(),
        assumptions: vec![], sources: vec![], authors: vec![
            stamp("Jason", ContributorType::Human, ContributorRole::Originator, None, &hk()),
            stamp("Helix 7th Dash", ContributorType::Helix, ContributorRole::Registrar, Some("l0:test-dash"), &xk()),
        ], slots: vec![SlotDef { slot_id: "s1".into(), requirement: "source".into() }],
        retraction_condition: Some("when contradicted".into()), supersedes: None };
    sign(c)
}

#[tokio::test]
async fn verify_derivation_rpc_green_is_candidate_only() {
    let db = std::env::temp_dir().join(format!("helix_claim_verify_{}.db", uuid::Uuid::new_v4()));
    let svc = build_service(&db, signers()).await;
    let mut l = ClaimLedger::with_directory(signers());
    for d in [
        SymbolDef { symbol: "dU".into(), aliases: vec![], meaning: "".into(), dimension: [1,2,-2,0,0,0], unit: "J".into() },
        SymbolDef { symbol: "Q".into(), aliases: vec![], meaning: "".into(), dimension: [1,2,-2,0,0,0], unit: "J".into() },
        SymbolDef { symbol: "W".into(), aliases: vec![], meaning: "".into(), dimension: [1,2,-2,0,0,0], unit: "J".into() },
        SymbolDef { symbol: "P".into(), aliases: vec!["p".into()], meaning: "".into(), dimension: [1,-1,-2,0,0,0], unit: "Pa".into() },
        SymbolDef { symbol: "V1".into(), aliases: vec!["v1".into()], meaning: "".into(), dimension: [0,3,0,0,0,0], unit: "m3".into() },
        SymbolDef { symbol: "V2".into(), aliases: vec!["v2".into()], meaning: "".into(), dimension: [0,3,0,0,0,0], unit: "m3".into() },
    ] { l.add_symbol(d); }
    let c1 = thermo_claim("c1", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("dU"), rhs: Expr::add(vec![Expr::var("Q"), Expr::neg(Expr::var("W"))]) } }, &["closed_system","thermo"]);
    let c3 = thermo_claim("c3", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("W"), rhs: Expr::mul(vec![Expr::var("P"), Expr::add(vec![Expr::var("V2"), Expr::neg(Expr::var("V1"))])]) } }, &["quasi_static","constant_pressure","thermo"]);
    let target = thermo_claim("target", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("Q"), rhs: Expr::add(vec![Expr::var("dU"), Expr::mul(vec![Expr::var("p"), Expr::add(vec![Expr::var("v2"), Expr::neg(Expr::var("v1"))])])]) } }, &["thermo"]);
    for c in [&c1,&c3,&target] { l.add_claim(c.clone()).unwrap(); }
    for (c,sid) in [(&c1,"sa"),(&c3,"sb")] {
        l.add_source(SourceRecord { source_id: sid.into(), url: "https://example.invalid/s".into(), permanent_ref: Some("oldid:1".into()),
            fetched_at: "2026-12-21T00:00:00Z".into(), content_hash: "sha256:test".into(), excerpt: "x".into(), source_class: "primary".into(), license: None }).unwrap();
        let eid = format!("e-{}", c.claim_id);
        l.add_edge(EdgeCandidate { edge_id: eid.clone(), target_claim_id: c.claim_id.clone(), target_version: 1, target_slot_id: "s1".into(),
            kind: EvidenceKind::Source, source_ref: sid.into(), premises: vec![] }); l.admit(&eid, "verifier");
    }
    { let mut store = svc.storage.claims.lock().await; for e in l.events() { store.append(e).unwrap(); } }
    let cert = serde_json::to_string(&vec![Expr::num(-1), Expr::num(1)]).unwrap();
    let r = claim_api::handle_verify_derivation(&svc, Request::new(L2VerifyDerivationRequest {
        premises: vec![L2DerivationPremise { claim_id: "c1".into(), version: 1, slot_id: "s1".into() },
                       L2DerivationPremise { claim_id: "c3".into(), version: 1, slot_id: "s1".into() }],
        target_claim_id: "target".into(), target_slot_id: "s1".into(), certificate_json: cert.clone(),
    })).await.unwrap().into_inner();
    assert_eq!(r.verdict, "green", "reason={}", r.reason);
    assert_eq!(r.used_premise_indices, vec![0,1]); assert!(!r.admitted);
    assert_eq!(r.target_version, 1);
    assert!(r.proof_chain.contains("热力学第一定律") && r.proof_chain.contains("准静态定压功") && r.proof_chain.contains("定压热关系"), "chain={}", r.proof_chain);
    assert!(r.proof_chain.contains("× -1") && r.proof_chain.contains("× 1"), "chain={}", r.proof_chain);
    // Wrong certificate is red, not an admission.
    let bad = serde_json::to_string(&vec![Expr::num(1), Expr::num(1)]).unwrap();
    let red = claim_api::handle_verify_derivation(&svc, Request::new(L2VerifyDerivationRequest {
        premises: vec![L2DerivationPremise { claim_id: "c1".into(), version: 1, slot_id: "s1".into() },
                       L2DerivationPremise { claim_id: "c3".into(), version: 1, slot_id: "s1".into() }],
        target_claim_id: "target".into(), target_slot_id: "s1".into(), certificate_json: bad,
    })).await.unwrap().into_inner();
    assert_eq!(red.verdict, "red"); assert_eq!(red.reason, "NO_DERIVATION"); assert!(!red.admitted);
    // The candidate is deterministic and usable as the signing target.
    let edge: EdgeCandidate = serde_json::from_str(&r.edge_candidate_json).unwrap();
    let mut verifier = stamp("Helix 7th Dash", ContributorType::Helix, ContributorRole::Verifier, Some("l0:test-dash"), &xk());
    verifier.original_cid = edge_candidate_cid(&edge).unwrap();
    let amsg = admission_signing_message(&edge, &verifier).unwrap();
    verifier.signature = hex::encode(ed25519_dalek::Signer::sign(&xk(), &amsg).to_bytes());
    let mut forged = verifier.clone(); forged.signature = hex::encode([0u8;64]);
    let rejected = claim_api::handle_admit_derivation(&svc, Request::new(L2AdmitDerivationRequest {
        edge_candidate_json: r.edge_candidate_json.clone(), certificate_json: cert.clone(), verifier_json: serde_json::to_string(&forged).unwrap(),
    })).await.unwrap().into_inner();
    assert!(!rejected.admitted, "forged verifier must not admit"); assert_eq!(rejected.reason, "ADMISSION_SIGNATURE_INVALID");
    let admitted = claim_api::handle_admit_derivation(&svc, Request::new(L2AdmitDerivationRequest {
        edge_candidate_json: r.edge_candidate_json.clone(), certificate_json: cert.clone(), verifier_json: serde_json::to_string(&verifier).unwrap(),
    })).await.unwrap().into_inner();
    assert!(admitted.admitted, "reason={}", admitted.reason); assert_eq!(admitted.target_phase, "crystal");
    let listed = claim_api::handle_list(&svc, Request::new(L2ClaimListRequest { query: "target".into(), include_non_citable: false, limit: 10 })).await.unwrap().into_inner();
    assert_eq!(listed.total, 1); assert_eq!(listed.claims[0].use_class, "citable");
    // Withdraw a premise from the freshly reloaded ledger: no cached phase is edited.
    let mut current = { let store = svc.storage.claims.lock().await; store.load_ledger(signers()).unwrap() };
    let before = current.events().len(); current.withdraw("e-c1", "test"); let phase_after = current.phase("target").unwrap().phase;
    { let mut store = svc.storage.claims.lock().await; for e in &current.events()[before..] { store.append(e).unwrap(); } }
    assert_eq!(phase_after, ClaimPhase::Liquid);
    let gone = claim_api::handle_list(&svc, Request::new(L2ClaimListRequest { query: "target".into(), include_non_citable: false, limit: 10 })).await.unwrap().into_inner();
    assert_eq!(gone.total, 0, "withdrawn derivation must leave Citable search");
    let _ = std::fs::remove_file(&db); let _ = std::fs::remove_file(claim_signers_path(&db.to_string_lossy()));
}

#[tokio::test]
async fn real_wikipedia_oldid_source_makes_a_signed_claim_citable() {
    let db = std::env::temp_dir().join(format!("helix_claim_wiki_{}.db", uuid::Uuid::new_v4()));
    let svc = build_service(&db, signers()).await;
    let mut l = ClaimLedger::with_directory(signers());
    for d in [
        SymbolDef { symbol: "P".into(), aliases: vec!["p".into()], meaning: "压强".into(), dimension: [1,-1,-2,0,0,0], unit: "Pa".into() },
        SymbolDef { symbol: "V".into(), aliases: vec![], meaning: "体积".into(), dimension: [0,3,0,0,0,0], unit: "m3".into() },
        SymbolDef { symbol: "n".into(), aliases: vec![], meaning: "物质的量".into(), dimension: [0,0,0,0,1,0], unit: "mol".into() },
        SymbolDef { symbol: "R".into(), aliases: vec![], meaning: "理想气体常数".into(), dimension: [1,2,-2,-1,-1,0], unit: "J/(mol K)".into() },
        SymbolDef { symbol: "T".into(), aliases: vec![], meaning: "热力学温度".into(), dimension: [0,0,0,1,0,0], unit: "K".into() },
    ] { l.add_symbol(d); }
    let formal = FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::mul(vec![Expr::var("P"), Expr::var("V")]),
        rhs: Expr::mul(vec![Expr::var("n"), Expr::var("R"), Expr::var("T")]),
    } };
    let mut gas = thermo_claim("ideal_gas", formal, &["ideal_gas","thermo"]);
    gas.name = "理想气体状态方程".into(); gas.aliases = vec!["理想气体定律".into(), "PV=nRT".into()];
    gas.sources = vec!["wiki:zh:88221924".into()];
    let gas = sign(gas);
    l.add_claim(gas.clone()).unwrap();
    let excerpt = r#":<math>{p} {V} = {n} {R} {T} = {N} {k} {T}</math>
:亦可写为 <math>\frac{pV}{T}={C}</math>；"#;
    let source = SourceRecord { source_id: "wiki:zh:88221924".into(),
        url: "https://zh.wikipedia.org/w/index.php?oldid=88221924".into(),
        permanent_ref: Some("oldid:88221924".into()), fetched_at: "2026-12-21T21:55:00+08:00".into(),
        content_hash: format!("sha256:{}", helix_mind_core::sha256_digest(excerpt.as_bytes())),
        excerpt: excerpt.into(), source_class: "community/secondary".into(), license: Some("CC BY-SA 4.0".into()) };
    l.add_source(source).unwrap();
    l.add_edge(EdgeCandidate { edge_id: "e-wiki".into(), target_claim_id: "ideal_gas".into(), target_version: 1,
        target_slot_id: "s1".into(), kind: EvidenceKind::Source, source_ref: "wiki:zh:88221924".into(), premises: vec![] });
    l.admit("e-wiki", "verifier");
    { let mut store = svc.storage.claims.lock().await; for e in l.events() { store.append(e).unwrap(); } }
    let listed = claim_api::handle_list(&svc, Request::new(L2ClaimListRequest { query: "理想气体".into(), include_non_citable: false, limit: 10 })).await.unwrap().into_inner();
    assert_eq!(listed.total, 1); let c = &listed.claims[0];
    assert_eq!(c.name, "理想气体状态方程"); assert_eq!(c.use_class, "citable"); assert_eq!(c.phase, "crystal");
    assert!(c.formal_json.contains("P")); assert_eq!(c.source_ids, vec!["wiki:zh:88221924".to_string()]);
    let got = claim_api::handle_get(&svc, Request::new(L2ClaimGetRequest { claim_id: "ideal_gas".into() })).await.unwrap().into_inner();
    assert!(got.found); assert_eq!(got.claim.unwrap().source_ids, vec!["wiki:zh:88221924".to_string()]);
    let _ = std::fs::remove_file(&db); let _ = std::fs::remove_file(claim_signers_path(&db.to_string_lossy()));
}


/// Manual C-stage fixture: writes a complete signed C1/C3/target ledger + sidecar
/// to $L2_ISO_DB. Ignored by default; run with cargo test -- --ignored.
#[test]
#[ignore = "manual isolated C-stage acceptance fixture"]
fn seed_iso_acceptance_fixture() {
    let db = std::path::PathBuf::from(std::env::var("L2_ISO_DB").expect("set L2_ISO_DB"));
    let db_s = db.to_string_lossy().to_string();
    let mut l = ClaimLedger::with_directory(signers());
    for d in [
        SymbolDef { symbol: "dU".into(), aliases: vec![], meaning: "".into(), dimension: [1,2,-2,0,0,0], unit: "J".into() },
        SymbolDef { symbol: "Q".into(), aliases: vec![], meaning: "".into(), dimension: [1,2,-2,0,0,0], unit: "J".into() },
        SymbolDef { symbol: "W".into(), aliases: vec![], meaning: "".into(), dimension: [1,2,-2,0,0,0], unit: "J".into() },
        SymbolDef { symbol: "P".into(), aliases: vec!["p".into()], meaning: "".into(), dimension: [1,-1,-2,0,0,0], unit: "Pa".into() },
        SymbolDef { symbol: "V1".into(), aliases: vec!["v1".into()], meaning: "".into(), dimension: [0,3,0,0,0,0], unit: "m3".into() },
        SymbolDef { symbol: "V2".into(), aliases: vec!["v2".into()], meaning: "".into(), dimension: [0,3,0,0,0,0], unit: "m3".into() },
    ] { l.add_symbol(d); }
    let c1 = thermo_claim("c1", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("dU"), rhs: Expr::add(vec![Expr::var("Q"), Expr::neg(Expr::var("W"))]) } }, &["closed_system","thermo"]);
    let c3 = thermo_claim("c3", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("W"), rhs: Expr::mul(vec![Expr::var("P"), Expr::add(vec![Expr::var("V2"), Expr::neg(Expr::var("V1"))])]) } }, &["quasi_static","constant_pressure","thermo"]);
    let target = thermo_claim("target", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("Q"), rhs: Expr::add(vec![Expr::var("dU"), Expr::mul(vec![Expr::var("p"), Expr::add(vec![Expr::var("v2"), Expr::neg(Expr::var("v1"))])])]) } }, &["thermo"]);
    for c in [&c1,&c3,&target] { l.add_claim(c.clone()).unwrap(); }
    for (c,sid) in [(&c1,"sa"),(&c3,"sb")] {
        l.add_source(SourceRecord { source_id: sid.into(), url: "https://example.invalid/s".into(), permanent_ref: Some("oldid:1".into()),
            fetched_at: "2026-12-21T00:00:00Z".into(), content_hash: "sha256:test".into(), excerpt: "x".into(), source_class: "primary".into(), license: None }).unwrap();
        let eid = format!("e-{}", c.claim_id);
        l.add_edge(EdgeCandidate { edge_id: eid.clone(), target_claim_id: c.claim_id.clone(), target_version: 1, target_slot_id: "s1".into(),
            kind: EvidenceKind::Source, source_ref: sid.into(), premises: vec![] }); l.admit(&eid, "verifier");
    }
    let mut store = helix_mind_storage::l2_claim_store::ClaimEventStore::open(&db).unwrap();
    for e in l.events() { store.append(e).unwrap(); }
    std::fs::write(claim_signers_path(&db_s), signers().to_json().unwrap()).unwrap();
    eprintln!("SEEDED {}", db_s);
}
