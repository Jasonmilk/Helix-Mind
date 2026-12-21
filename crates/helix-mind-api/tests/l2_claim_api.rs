//! P4 read-only L2 claim API integration: persisted signed claim → RPC list/get.

use helix_mind_api::proto::{L2AdmitDerivationRequest, L2ClaimGetRequest, L2ClaimListRequest, L2DerivationPremise, L2ListObservationProposalsRequest, L2ProposeObservationRequest, L2VerifyDerivationRequest};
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
    let derived_w = thermo_claim("derived_w", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("W"), rhs: Expr::mul(vec![Expr::var("P"), Expr::add(vec![Expr::var("V2"), Expr::neg(Expr::var("V1"))])]) } }, &["thermo"]);
    for c in [&c1,&c3,&target,&derived_w] { l.add_claim(c.clone()).unwrap(); }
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
    // Snowball: the newly Crystal target can itself be a premise in the next verification.
    // target + first law => W = P(V2 - V1); the target must now be Crystal.
    let reuse = claim_api::handle_verify_derivation(&svc, Request::new(L2VerifyDerivationRequest {
        premises: vec![L2DerivationPremise { claim_id: "target".into(), version: 1, slot_id: "s1".into() },
                       L2DerivationPremise { claim_id: "c1".into(), version: 1, slot_id: "s1".into() }],
        target_claim_id: "derived_w".into(), target_slot_id: "s1".into(),
        certificate_json: serde_json::to_string(&vec![Expr::num(1), Expr::num(1)]).unwrap(),
    })).await.unwrap().into_inner();
    assert_eq!(reuse.verdict, "green", "admitted target must be reusable: {}", reuse.reason);
    assert_eq!(reuse.used_premise_indices, vec![0,1]);
    assert!(!reuse.admitted);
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


/// Acceptance-only fixture for the user-visible live L2 demonstration. It uses
/// real zh-Wikipedia oldids/excerpts for c1/c3/ideal-gas, a local-acceptance
/// Helix identity and a collective human attribution; it is NOT a canonical L0.
#[test]
#[ignore = "manual live L2 acceptance seed (requires L2_LIVE_SEED_DB)"]
fn seed_live_wiki_acceptance() {
    let db = std::path::PathBuf::from(std::env::var("L2_LIVE_SEED_DB").expect("set L2_LIVE_SEED_DB"));
    let db_s = db.to_string_lossy().to_string();
    let d = {
        let mut d = SignerDirectory::default();
        d.register_human("Wikipedia 编者", hk().verifying_key()).unwrap();
        d.register_helix("l0:local-acceptance", xk().verifying_key()).unwrap();
        d
    };
    fn wiki_authors(mut c: ClaimVersion) -> ClaimVersion {
        c.authors[0].contributor_name = "Wikipedia 编者".into();
        c.authors[1].l0_hash = Some("l0:local-acceptance".into());
        sign(c)
    }
    let mut l = ClaimLedger::with_directory(d.clone());
    for sym in ["dU","Q","W","P","V1","V2","n","R","T"] {
        let dim = match sym { "P" => [1,-1,-2,0,0,0], "V1"|"V2" => [0,3,0,0,0,0], "n" => [0,0,0,0,1,0], "R" => [1,2,-2,-1,-1,0], "T" => [0,0,0,1,0,0], _ => [1,2,-2,0,0,0] };
        let unit = match sym { "P" => "Pa", "V1"|"V2" => "m3", "n" => "mol", "R" => "J/(mol K)", "T" => "K", _ => "J" };
        let aliases = match sym { "P" => vec!["p".into()], "V1" => vec!["v1".into()], "V2" => vec!["v2".into()], _ => vec![] };
        l.add_symbol(SymbolDef { symbol: sym.into(), aliases, meaning: sym.into(), dimension: dim, unit: unit.into() });
    }
    let c1 = wiki_authors(thermo_claim("c1", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq { lhs: Expr::var("dU"), rhs: Expr::add(vec![Expr::var("Q"), Expr::neg(Expr::var("W"))]) } }, &["closed_system","thermo"]));
    let c3 = wiki_authors(thermo_claim("c3", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq { lhs: Expr::var("W"), rhs: Expr::mul(vec![Expr::var("P"), Expr::add(vec![Expr::var("V2"), Expr::neg(Expr::var("V1"))])]) } }, &["isobaric","quasi_static","thermo"]));
    let target = wiki_authors(thermo_claim("target", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq { lhs: Expr::var("Q"), rhs: Expr::add(vec![Expr::var("dU"), Expr::mul(vec![Expr::var("p"), Expr::add(vec![Expr::var("v2"), Expr::neg(Expr::var("v1"))])])]) } }, &["thermo"]));
    let mut gas = wiki_authors(thermo_claim("ideal_gas", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq { lhs: Expr::mul(vec![Expr::var("P"), Expr::var("V")]), rhs: Expr::mul(vec![Expr::var("n"), Expr::var("R"), Expr::var("T")]) } }, &["ideal_gas","thermo"]));
    gas.name = "理想气体状态方程".into(); gas.aliases = vec!["理想气体定律".into(), "PV=nRT".into()]; gas.claim_kind = ClaimKind::Model; gas.sources = vec!["wiki:zh:88221924".into()]; let gas = wiki_authors(gas);
    let mut c3n = c3.clone(); c3n.name = "等压过程的体积功".into(); c3n.claim_kind = ClaimKind::Law; let c3 = wiki_authors(c3n);
    let mut tn = target.clone(); tn.claim_kind = ClaimKind::Derived; let target = wiki_authors(tn);
    let mut c3 = c3; c3.sources = vec!["wiki:zh:76802273".into()]; let c3 = wiki_authors(c3);
    let mut c1 = c1; c1.sources = vec!["wiki:zh:95505933".into()]; let c1 = wiki_authors(c1);
    let mut target = target; target.sources = vec![];
    for c in [&c1,&c3,&target,&gas] { l.add_claim(c.clone()).unwrap(); }
    let ex1 = r#"式中<math>\Delta U</math>为系统[[内能]]的变化量，若系統对外界作[[功|正功]]，则<math>W</math>为正，反之則為負。

写成[[微分]]形式为：
:<math>\qquad \mathrm dU = \delta Q - \delta W </math>"#;
    let ex3 = r#"根据[[热力学第一定律]]，其中''W''是系统所做的功，''U''是内能，''Q''是热量。系统所做的压强-体积功，定义为：（Δ表示整个过程中的变化，不是微分的意思）

:<math> W = \Delta (p\,V)</math>

由于压强是常数，因此

:<math> W = p \Delta V\, </math>."#;
    let exg = r#":<math>{p} {V} = {n} {R} {T} = {N} {k} {T}</math>
:亦可写为 <math>\frac{pV}{T}={C}</math>；"#;
    for (sid,rev,excerpt) in [("wiki:zh:95505933",95505933u64,ex1),("wiki:zh:76802273",76802273u64,ex3),("wiki:zh:88221924",88221924u64,exg)] {
        l.add_source(SourceRecord { source_id: sid.into(), url: format!("https://zh.wikipedia.org/w/index.php?oldid={rev}"), permanent_ref: Some(format!("oldid:{rev}")), fetched_at: "2026-12-22T00:25:00+08:00".into(), content_hash: format!("sha256:{}", helix_mind_core::sha256_digest(excerpt.as_bytes())), excerpt: excerpt.into(), source_class: "community/secondary".into(), license: Some("CC BY-SA 4.0".into()) }).unwrap();
    }
    for (eid,claim,sid) in [("e-wiki-c1","c1","wiki:zh:95505933"),("e-wiki-c3","c3","wiki:zh:76802273"),("e-wiki-gas","ideal_gas","wiki:zh:88221924")] {
        l.add_edge(EdgeCandidate { edge_id: eid.into(), target_claim_id: claim.into(), target_version: 1, target_slot_id: "s1".into(), kind: EvidenceKind::Source, source_ref: sid.into(), premises: vec![] }); l.admit(eid, "verifier");
    }
    let mut store = helix_mind_storage::l2_claim_store::ClaimEventStore::open(&db).unwrap();
    assert!(store.load_events().unwrap().is_empty(), "refusing to seed a non-empty claim ledger");
    for e in l.events() { store.append(e).unwrap(); }
    std::fs::write(claim_signers_path(&db_s), d.to_json().unwrap()).unwrap();
    eprintln!("SEEDED LIVE WIKI DB {} (events={})", db_s, l.events().len());
}


#[tokio::test]
async fn memory_observation_proposal_is_pending_and_never_becomes_a_citable_claim() {
    use helix_mind_core::graph::{Node, NodeContent, NodeType};
    let db = std::env::temp_dir().join(format!("helix_claim_obs_{}.db", uuid::Uuid::new_v4()));
    let svc = build_service(&db, signers()).await;
    let mut node = Node::default();
    node.id = uuid::Uuid::new_v4();
    node.node_type = NodeType::L3;
    node.content = NodeContent::Text("User said: the blue kettle boiled at 10:05.\nCycle completed. p_death: 0.00\nSession: run-obs-p1".into());
    node.sensitivity = Some(helix_mind_core::graph::Sensitivity::Private);
    node.abstract_provenance = None;
    let node_id = node.id.to_string();
    svc.storage.write_node(node, helix_mind_storage::WritePriority::Critical).await.unwrap();
    let r = claim_api::handle_propose_observation(&svc, Request::new(L2ProposeObservationRequest {
        memory_node_id: node_id.clone(), name: "用户说蓝水壶在 10:05 烧开".into(),
        gloss: "仅记录一次用户说法，不是世界事实".into(), formal_json: String::new(),
        scope: vec!["episode".into()], assumptions: vec!["user report".into()], proposer: "test".into(),
    })).await.unwrap().into_inner();
    assert!(r.created, "reason={}", r.reason);
    let p = r.proposal.unwrap();
    assert_eq!(p.status, "pending"); assert_eq!(p.claim_kind, "observation");
    assert_eq!(p.source_session, "run-obs-p1"); assert_eq!(p.speaker, "user");
    assert!(p.excerpt.contains("blue kettle")); assert_eq!(p.memory_node_id, node_id);
    let listed = claim_api::handle_list_observation_proposals(&svc, Request::new(L2ListObservationProposalsRequest { status: "pending".into(), limit: 10 })).await.unwrap().into_inner();
    assert_eq!(listed.proposals.len(), 1);
    // A proposal is not a claim: it cannot be found in claims, nor does the ledger contain it.
    let claims = claim_api::handle_list(&svc, Request::new(L2ClaimListRequest { query: "kettle".into(), include_non_citable: true, limit: 10 })).await.unwrap().into_inner();
    assert_eq!(claims.total, 0);
    let ledger = { let s = svc.storage.claims.lock().await; s.load_ledger(signers()).unwrap() };
    assert!(ledger.events().is_empty(), "proposal must not enter ClaimLedger");
    let _ = std::fs::remove_file(&db); let _ = std::fs::remove_file(claim_signers_path(&db.to_string_lossy()));
}


#[tokio::test]
async fn signed_observation_admission_produces_a_reusable_premise_after_real_proposal() {
    use helix_mind_core::graph::{Node, NodeContent, NodeType, Sensitivity};
    let db = std::env::temp_dir().join(format!("helix_claim_obs_admit_{}.db", uuid::Uuid::new_v4()));
    let svc = build_service(&db, signers()).await;
    // 1) A real L3 observation. A proposal copies its content/session; it is not a claim.
    let mut node = Node::default();
    node.id = uuid::Uuid::new_v4(); node.node_type = NodeType::L3;
    node.content = NodeContent::Text("User said: dU = Q - W (closed system)\nSession: run-obs-p2".into());
    node.sensitivity = Some(Sensitivity::Private); node.abstract_provenance = None;
    let node_id = node.id.to_string();
    svc.storage.write_node(node, helix_mind_storage::WritePriority::Critical).await.unwrap();
    let obs_formal = FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("dU"), rhs: Expr::add(vec![Expr::var("Q"), Expr::neg(Expr::var("W"))]) } };
    let pr = claim_api::handle_propose_observation(&svc, Request::new(L2ProposeObservationRequest {
        memory_node_id: node_id.clone(), name: "热力学第一定律".into(), gloss: "闭系能量守恒".into(),
        formal_json: serde_json::to_string(&obs_formal).unwrap(), scope: vec!["closed_system".into(), "thermo".into()],
        assumptions: vec![], proposer: "operator-test".into(),
    })).await.unwrap().into_inner();
    let p = pr.proposal.unwrap(); assert_eq!(p.status, "pending");
    // 2) Author signs a ClaimVersion from the proposal (claim_id == proposal_id).
    let mut obs = thermo_claim("x", obs_formal, &["closed_system", "thermo"]);
    obs.claim_id = p.proposal_id.clone(); obs.name = p.name.clone(); obs.gloss = p.gloss.clone();
    obs.claim_kind = ClaimKind::Observation; obs.assumptions = vec![];
    let obs = sign(obs); let obs_id = obs.claim_id.clone();
    let c3 = thermo_claim("c3", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("W"), rhs: Expr::mul(vec![Expr::var("P"), Expr::add(vec![Expr::var("V2"), Expr::neg(Expr::var("V1"))])]) } }, &["quasi_static", "constant_pressure", "thermo"]);
    let target = thermo_claim("target", FormalStatement { grammar_id: "algebra-v0".into(), expression: Statement::Eq {
        lhs: Expr::var("Q"), rhs: Expr::add(vec![Expr::var("dU"), Expr::mul(vec![Expr::var("p"), Expr::add(vec![Expr::var("v2"), Expr::neg(Expr::var("v1"))])])]) } }, &["thermo"]);
    let mut l = ClaimLedger::with_directory(signers());
    for d in [
        SymbolDef { symbol: "dU".into(), aliases: vec![], meaning: "".into(), dimension: [1,2,-2,0,0,0], unit: "J".into() },
        SymbolDef { symbol: "Q".into(), aliases: vec![], meaning: "".into(), dimension: [1,2,-2,0,0,0], unit: "J".into() },
        SymbolDef { symbol: "W".into(), aliases: vec![], meaning: "".into(), dimension: [1,2,-2,0,0,0], unit: "J".into() },
        SymbolDef { symbol: "P".into(), aliases: vec!["p".into()], meaning: "".into(), dimension: [1,-1,-2,0,0,0], unit: "Pa".into() },
        SymbolDef { symbol: "V1".into(), aliases: vec!["v1".into()], meaning: "".into(), dimension: [0,3,0,0,0,0], unit: "m3".into() },
        SymbolDef { symbol: "V2".into(), aliases: vec!["v2".into()], meaning: "".into(), dimension: [0,3,0,0,0,0], unit: "m3".into() },
    ] { l.add_symbol(d); }
    for c in [&obs, &c3, &target] { l.add_claim(c.clone()).unwrap(); }
    let obs_premise = vec![PremiseRef { claim_id: obs_id.clone(), version: 1, slot_id: "s1".into() }];
    let cert = vec![Expr::num(-1), Expr::num(1)];
    let before = l.verify_derivation(&obs_premise, "target", "s1", &cert).unwrap_err();
    assert!(before.contains("PREMISE_NOT_CRYSTAL"), "pending observation must not be a premise: {before}");
    // 3) Add a source edge that names the real memory, then verifier-sign admission.
    let sid = format!("memory:{node_id}"); let eid = "e-obs-premise".to_string();
    l.add_source(SourceRecord { source_id: sid.clone(), url: format!("memory://{node_id}"), permanent_ref: Some(p.source_session.clone()),
        fetched_at: p.observed_at.clone(), content_hash: format!("sha256:{}", helix_mind_core::sha256_digest(p.excerpt.as_bytes())),
        excerpt: p.excerpt.clone(), source_class: "episode_observation".into(), license: None }).unwrap();
    let edge = EdgeCandidate { edge_id: eid.clone(), target_claim_id: obs_id.clone(), target_version: 1, target_slot_id: "s1".into(),
        kind: EvidenceKind::Source, source_ref: sid, premises: vec![] };
    l.add_edge(edge.clone());
    let mut verifier = stamp("Helix 7th Dash", ContributorType::Helix, ContributorRole::Verifier, Some("l0:test-dash"), &xk());
    verifier.original_cid = edge_candidate_cid(&edge).unwrap();
    let msg = admission_signing_message(&edge, &verifier).unwrap();
    verifier.signature = hex::encode(ed25519_dalek::Signer::sign(&xk(), &msg).to_bytes());
    l.admit_signed(&eid, verifier).unwrap();
    let pv = l.phase(&obs_id).unwrap(); assert_eq!(pv.use_class, UseClass::Citable); assert_eq!(pv.phase, ClaimPhase::Crystal);
    // c3 is an ordinary sourced premise; make it Crystal with the legacy test helper.
    l.add_source(SourceRecord { source_id: "c3-src".into(), url: "https://example.invalid/c3".into(), permanent_ref: Some("oldid:1".into()),
        fetched_at: "2026-12-21T00:00:00Z".into(), content_hash: "sha256:t".into(), excerpt: "x".into(), source_class: "primary".into(), license: None }).unwrap();
    l.add_edge(EdgeCandidate { edge_id: "e-c3".into(), target_claim_id: "c3".into(), target_version: 1, target_slot_id: "s1".into(),
        kind: EvidenceKind::Source, source_ref: "c3-src".into(), premises: vec![] }); l.admit("e-c3", "test");
    assert_eq!(l.phase("c3").unwrap().phase, ClaimPhase::Crystal);
    { let mut store = svc.storage.claims.lock().await; for e in l.events() { store.append(e).unwrap(); } }
    // 4) The admitted observation is now a real premise in the next verification.
    let r = claim_api::handle_verify_derivation(&svc, Request::new(L2VerifyDerivationRequest {
        premises: vec![L2DerivationPremise { claim_id: obs_id, version: 1, slot_id: "s1".into() },
                       L2DerivationPremise { claim_id: "c3".into(), version: 1, slot_id: "s1".into() }],
        target_claim_id: "target".into(), target_slot_id: "s1".into(),
        certificate_json: serde_json::to_string(&cert).unwrap(),
    })).await.unwrap().into_inner();
    assert_eq!(r.verdict, "green", "reason={}", r.reason); assert_eq!(r.used_premise_indices, vec![0,1]); assert!(!r.admitted);
    let _ = std::fs::remove_file(&db); let _ = std::fs::remove_file(claim_signers_path(&db.to_string_lossy()));
}
