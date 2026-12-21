//! Read-only gRPC surface for the P4 L2 claim projection (ADR-0046).
//! No write RPCs: list/get only. Trust is loaded from the SignerDirectory sidecar.

use crate::proto::*;
use crate::HelixMindServiceImpl;
use helix_mind_core::l2_claim::{ClaimCard, ClaimPhase, Expr, PremiseRef, UseClass};
use tonic::{Request, Response, Status};

fn phase_str(p: ClaimPhase) -> &'static str {
    match p { ClaimPhase::Liquid => "liquid", ClaimPhase::Crystal => "crystal" }
}
fn use_class_str(u: UseClass) -> &'static str {
    match u { UseClass::Candidate => "candidate", UseClass::AssumptionOnly => "assumption_only", UseClass::Citable => "citable" }
}
fn to_summary(c: ClaimCard) -> L2ClaimSummary {
    L2ClaimSummary {
        claim_id: c.claim_id, version: c.version, name: c.name, aliases: c.aliases, gloss: c.gloss,
        formal_json: c.formal.and_then(|f| serde_json::to_string(&f).ok()).unwrap_or_default(),
        scope: c.scope, assumptions: c.assumptions, source_ids: c.sources,
        phase: phase_str(c.phase).into(), use_class: use_class_str(c.use_class).into(),
        supported: c.supported as u32, total: c.total as u32, originators: c.originators,
        registrars: c.registrars, content_cid: c.content_cid,
    }
}
fn read_error(e: String) -> Status { Status::failed_precondition(format!("L2CLAIM_READ_FAILED: {e}")) }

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
            Ok(Response::new(L2VerifyDerivationResult { verdict: "green".into(), reason: String::new(),
                used_premise_indices: used.iter().map(|i| *i as u32).collect(), used_premises,
                target_claim_id: req.target_claim_id, target_slot_id: req.target_slot_id,
                target_version, derivation_json: derivation, admitted: false, proof_chain: chain }))
        }
        Err(reason) => Ok(Response::new(L2VerifyDerivationResult { verdict: "red".into(), proof_chain: format!("RED: {reason}"), reason,
            used_premise_indices: vec![], used_premises: vec![], target_claim_id: req.target_claim_id,
            target_slot_id: req.target_slot_id, target_version, derivation_json: String::new(), admitted: false })),
    }
}
