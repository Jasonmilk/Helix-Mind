//! Read-only gRPC surface for the P4 L2 claim projection (ADR-0046).
//! No write RPCs: list/get only. Trust is loaded from the SignerDirectory sidecar.

use crate::proto::*;
use crate::HelixMindServiceImpl;
use helix_mind_core::l2_claim::{ClaimCard, ClaimEvent, ClaimKind, ClaimPhase, EdgeCandidate, EvidenceKind, Expr, FormalStatement, ObservationProposal, PremiseRef, UseClass};
use helix_mind_core::graph::{HonorStamp, Node, NodeContent};
use tonic::{Request, Response, Status};

fn phase_str(p: ClaimPhase) -> &'static str {
    match p { ClaimPhase::Liquid => "liquid", ClaimPhase::Crystal => "crystal" }
}
fn use_class_str(u: UseClass) -> &'static str {
    match u { UseClass::Candidate => "candidate", UseClass::AssumptionOnly => "assumption_only", UseClass::Citable => "citable" }
}
fn to_summary(c: ClaimCard) -> L2ClaimSummary {
    L2ClaimSummary {
        claim_id: c.claim_id, version: c.version, name: c.name, aliases: c.aliases, language: c.language,
        claim_kind: c.claim_kind.as_str().into(), gloss: c.gloss,
        formal_json: c.formal.and_then(|f| serde_json::to_string(&f).ok()).unwrap_or_default(),
        scope: c.scope, assumptions: c.assumptions, source_ids: c.sources,
        phase: phase_str(c.phase).into(), use_class: use_class_str(c.use_class).into(),
        supported: c.supported as u32, total: c.total as u32, originators: c.originators,
        registrars: c.registrars, content_cid: c.content_cid,
    }
}
fn read_error(e: String) -> Status { Status::failed_precondition(format!("L2CLAIM_READ_FAILED: {e}")) }

fn node_text(n: &Node) -> String {
    match &n.content {
        NodeContent::Text(s) => s.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}
fn proposal_session(text: &str) -> Option<String> {
    let pos = text.find("Session: ")?;
    let t = text[pos + 9..].split_whitespace().next()?.trim_end_matches('.');
    t.starts_with("run-").then(|| t.to_string())
}
fn proposal_to_proto(p: &ObservationProposal) -> L2ObservationProposal {
    L2ObservationProposal {
        proposal_id: p.proposal_id.clone(), memory_node_id: p.memory_node_id.clone(),
        source_session: p.source_session.clone().unwrap_or_default(),
        speaker: p.speaker.clone().unwrap_or_default(),
        observed_at: p.observed_at.clone().unwrap_or_default(), excerpt: p.excerpt.clone(),
        name: p.name.clone(), gloss: p.gloss.clone(),
        formal_json: p.formal.as_ref().and_then(|f| serde_json::to_string(f).ok()).unwrap_or_default(),
        scope: p.scope.clone(), assumptions: p.assumptions.clone(), status: p.status.clone(),
        created_at: p.created_at.clone(), proposer: p.proposer.clone(), claim_kind: p.claim_kind.as_str().into(),
    }
}

/// Memory → pending observation proposal. This is deliberately not a claim:
/// no signatures, no ClaimLedger event, never Citable or a derivation premise.
pub async fn handle_propose_observation(
    service: &HelixMindServiceImpl,
    request: Request<L2ProposeObservationRequest>,
) -> Result<Response<L2ProposeObservationResult>, Status> {
    let req = request.into_inner();
    if req.name.trim().is_empty() || req.gloss.trim().is_empty() || req.scope.is_empty() {
        return Err(Status::invalid_argument("REQUIRED_FIELD_EMPTY: name/gloss/scope"));
    }
    let id = uuid::Uuid::parse_str(&req.memory_node_id)
        .map_err(|e| Status::invalid_argument(format!("MEMORY_NODE_ID_INVALID: {e}")))?;
    let nodes = service.storage.get_nodes_by_ids(&[id]).await.map_err(|e| Status::internal(e.to_string()))?;
    let node = nodes.first().ok_or_else(|| Status::not_found("MEMORY_NODE_NOT_FOUND"))?;
    if node.node_type == helix_mind_core::graph::NodeType::L0 || node.node_type == helix_mind_core::graph::NodeType::L2 {
        return Err(Status::invalid_argument("MEMORY_NODE_MUST_BE_L1_OR_L3"));
    }
    let text = node_text(node);
    let formal = if req.formal_json.trim().is_empty() { None } else {
        Some(serde_json::from_str::<FormalStatement>(&req.formal_json)
            .map_err(|e| Status::invalid_argument(format!("FORMAL_JSON_INVALID: {e}")))?)
    };
    let basis = format!("{}|{}|{}", id, req.name.trim(), req.formal_json.trim());
    let digest = helix_mind_core::sha256_digest(basis.as_bytes());
    let p = ObservationProposal {
        proposal_id: format!("obs:{}", &digest[..16]), memory_node_id: id.to_string(),
        source_session: node.abstract_provenance.as_deref()
            .and_then(|x| x.strip_prefix("craft#"))
            .and_then(|x| x.split_whitespace().next())
            .filter(|x| x.starts_with("run-")).map(str::to_string)
            .or_else(|| proposal_session(&text)),
        speaker: if text.trim_start().starts_with("User said:") { Some("user".into()) }
            else if node.abstract_provenance.as_deref().map(|x| x.starts_with("craft#")).unwrap_or(false) { Some("helix-craft".into()) }
            else { None },
        observed_at: Some(node.created_at.to_rfc3339()),
        excerpt: text.chars().take(1000).collect(),
        name: req.name.trim().to_string(), gloss: req.gloss.trim().to_string(),
        claim_kind: ClaimKind::Observation, formal,
        scope: req.scope, assumptions: req.assumptions, status: "pending".into(),
        created_at: chrono::Utc::now().to_rfc3339(), proposer: req.proposer,
    };
    let created = {
        let store = service.storage.claims.lock().await;
        store.insert_proposal(&p).map_err(read_error)?
    };
    Ok(Response::new(L2ProposeObservationResult {
        created, reason: if created { "PENDING_HUMAN_REVIEW".into() } else { "PROPOSAL_ALREADY_EXISTS".into() },
        proposal: Some(proposal_to_proto(&p)),
    }))
}

pub async fn handle_list_observation_proposals(
    service: &HelixMindServiceImpl,
    request: Request<L2ListObservationProposalsRequest>,
) -> Result<Response<L2ListObservationProposalsResult>, Status> {
    let req = request.into_inner();
    let limit = if req.limit == 0 { 50 } else { req.limit as usize };
    let status = if req.status.trim().is_empty() { None } else { Some(req.status.as_str()) };
    let store = service.storage.claims.lock().await;
    let rows = store.list_proposals(status, limit).map_err(read_error)?;
    Ok(Response::new(L2ListObservationProposalsResult { proposals: rows.iter().map(proposal_to_proto).collect() }))
}

async fn load_ledger(service: &HelixMindServiceImpl) -> Result<helix_mind_core::l2_claim::ClaimLedger, Status> {
    let store = service.storage.claims.lock().await;
    store.load_ledger(service.claim_signers.clone()).map_err(read_error)
}

pub async fn handle_list(
    service: &HelixMindServiceImpl,
    request: Request<L2ClaimListRequest>,
) -> Result<Response<L2ClaimListResult>, Status> {
    let req = request.into_inner();
    let ledger = load_ledger(service).await?;
    let all = ledger.search_cards(&req.query, req.include_non_citable, 0).map_err(read_error)?;
    let total = all.len() as u32;
    let limit = if req.limit == 0 { 50usize } else { req.limit as usize };
    let claims = all.into_iter().take(limit).map(to_summary).collect();
    Ok(Response::new(L2ClaimListResult { claims, total }))
}

pub async fn handle_get(
    service: &HelixMindServiceImpl,
    request: Request<L2ClaimGetRequest>,
) -> Result<Response<L2ClaimGetResult>, Status> {
    let req = request.into_inner();
    let ledger = load_ledger(service).await?;
    if ledger.get_claim(&req.claim_id).is_none() {
        return Ok(Response::new(L2ClaimGetResult { found: false, claim: None }));
    }
    let card = ledger.claim_card(&req.claim_id).map_err(read_error)?;
    Ok(Response::new(L2ClaimGetResult { found: true, claim: Some(to_summary(card)) }))
}


fn proof_chain_text(ledger: &helix_mind_core::l2_claim::ClaimLedger, req: &L2VerifyDerivationRequest,
                    used: &[usize], certificate: &[Expr]) -> String {
    let mut out = String::new();
    for (n, i) in used.iter().enumerate() {
        let p = &req.premises[*i];
        let cv = ledger.get_claim(&p.claim_id);
        let name = cv.map(|c| c.name.clone()).unwrap_or_else(|| p.claim_id.clone());
        let formula = cv.and_then(|c| c.formal.as_ref()).map(|f| format!("{}", f.expression)).unwrap_or_default();
        let q = certificate.get(*i).map(|e| format!("{e}")).unwrap_or_default();
        out.push_str(&format!("{}. {} [{}@v{} / {}]  {}   × {}\n", n + 1, name, p.claim_id, p.version, p.slot_id, formula, q));
    }
    if let Some(t) = ledger.get_claim(&req.target_claim_id) {
        let f = t.formal.as_ref().map(|x| format!("{}", x.expression)).unwrap_or_default();
        out.push_str(&format!("⇒ {} [{}@v{} / {}]  {}\n", t.name, t.claim_id, t.version, req.target_slot_id, f));
    }
    out
}

/// Deterministic candidate edge for a verified derivation. The client may sign
/// this exact edge CID; L2AdmitDerivation recomputes the proof, never trusts this.
fn derivation_proposal(req: &L2VerifyDerivationRequest, target_version: u32, certificate: &[Expr]) -> (EdgeCandidate, String) {
    let cert_json = serde_json::to_string(certificate).unwrap_or_default();
    let basis = format!("{}|{}|{}|{}", req.target_claim_id, req.target_slot_id, target_version, cert_json);
    let digest = helix_mind_core::sha256_digest(basis.as_bytes());
    let edge = EdgeCandidate {
        edge_id: format!("deriv:{}", &digest[..16]), target_claim_id: req.target_claim_id.clone(),
        target_version, target_slot_id: req.target_slot_id.clone(), kind: EvidenceKind::Derivation,
        source_ref: format!("derivation:{digest}"),
        premises: req.premises.iter().map(|p| PremiseRef { claim_id: p.claim_id.clone(), version: p.version, slot_id: p.slot_id.clone() }).collect(),
    };
    let json = serde_json::to_string(&edge).unwrap_or_default();
    (edge, json)
}

/// P5: verify a caller-supplied derivation certificate. This is read-only: it
/// never creates an edge or writes phase. A green result is a candidate only.
pub async fn handle_verify_derivation(
    service: &HelixMindServiceImpl,
    request: Request<L2VerifyDerivationRequest>,
) -> Result<Response<L2VerifyDerivationResult>, Status> {
    let req = request.into_inner();
    let certificate: Vec<Expr> = serde_json::from_str(&req.certificate_json)
        .map_err(|e| Status::invalid_argument(format!("CERTIFICATE_JSON_INVALID: {e}")))?;
    let ledger = load_ledger(service).await?;
    let premises: Vec<PremiseRef> = req.premises.iter().map(|p| PremiseRef {
        claim_id: p.claim_id.clone(), version: p.version, slot_id: p.slot_id.clone(),
    }).collect();
    let target_version = ledger.get_claim(&req.target_claim_id).map(|c| c.version).unwrap_or(0);
    match ledger.verify_derivation(&premises, &req.target_claim_id, &req.target_slot_id, &certificate) {
        Ok(used) => {
            let used_premises = used.iter().filter_map(|i| req.premises.get(*i).cloned()).collect();
            let derivation = serde_json::json!({
                "target_claim_id": req.target_claim_id, "target_slot_id": req.target_slot_id,
                "target_version": target_version, "certificate": certificate,
                "used_premise_indices": used, "admitted": false
            }).to_string();
            let chain = proof_chain_text(&ledger, &req, &used, &certificate);
            let (_, edge_json) = derivation_proposal(&req, target_version, &certificate);
            Ok(Response::new(L2VerifyDerivationResult { verdict: "green".into(), reason: String::new(),
                used_premise_indices: used.iter().map(|i| *i as u32).collect(), used_premises,
                target_claim_id: req.target_claim_id, target_slot_id: req.target_slot_id,
                target_version, derivation_json: derivation, admitted: false, proof_chain: chain, edge_candidate_json: edge_json }))
        }
        Err(reason) => Ok(Response::new(L2VerifyDerivationResult { verdict: "red".into(), proof_chain: format!("RED: {reason}"), reason,
            used_premise_indices: vec![], used_premises: vec![], target_claim_id: req.target_claim_id,
            target_slot_id: req.target_slot_id, target_version, derivation_json: String::new(), admitted: false, edge_candidate_json: String::new() })),
    }
}


/// P5 signed admission. Accepts the exact candidate returned by
/// L2VerifyDerivation, re-verifies its certificate, then requires a valid
/// verifier-signed AdmissionEvent before persisting edge + admission.
pub async fn handle_admit_derivation(
    service: &HelixMindServiceImpl,
    request: Request<L2AdmitDerivationRequest>,
) -> Result<Response<L2AdmitDerivationResult>, Status> {
    let req = request.into_inner();
    let edge: EdgeCandidate = serde_json::from_str(&req.edge_candidate_json)
        .map_err(|e| Status::invalid_argument(format!("EDGE_CANDIDATE_JSON_INVALID: {e}")))?;
    let certificate: Vec<Expr> = serde_json::from_str(&req.certificate_json)
        .map_err(|e| Status::invalid_argument(format!("CERTIFICATE_JSON_INVALID: {e}")))?;
    let verifier: HonorStamp = serde_json::from_str(&req.verifier_json)
        .map_err(|e| Status::invalid_argument(format!("VERIFIER_JSON_INVALID: {e}")))?;
    let red = |reason: String| Response::new(L2AdmitDerivationResult { admitted: false, reason, target_phase: String::new() });
    if edge.kind != EvidenceKind::Derivation { return Ok(red("NOT_A_DERIVATION_EDGE".into())); }
    let mut store = service.storage.claims.lock().await;
    let mut ledger = store.load_ledger(service.claim_signers.clone()).map_err(read_error)?;
    if ledger.events().iter().any(|e| matches!(e, ClaimEvent::Edge(x) if x.edge_id == edge.edge_id)) { return Ok(red("EDGE_ID_ALREADY_EXISTS".into())); }
    let current_version = ledger.get_claim(&edge.target_claim_id).map(|c| c.version).unwrap_or(0);
    if current_version == 0 || edge.target_version != current_version { return Ok(red("TARGET_VERSION_MISMATCH".into())); }
    if let Err(reason) = ledger.verify_derivation(&edge.premises, &edge.target_claim_id, &edge.target_slot_id, &certificate) {
        return Ok(red(reason));
    }
    let before = ledger.events().len();
    ledger.add_edge(edge.clone());
    if let Err(reason) = ledger.admit_signed(&edge.edge_id, verifier) { return Ok(red(reason)); }
    for e in &ledger.events()[before..] { store.append(e).map_err(read_error)?; }
    let phase = ledger.phase(&edge.target_claim_id).map(|p| phase_str(p.phase)).unwrap_or("");
    Ok(Response::new(L2AdmitDerivationResult { admitted: true, reason: String::new(), target_phase: phase.into() }))
}
