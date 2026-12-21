//! Read-only gRPC surface for the P4 L2 claim projection (ADR-0046).
//! No write RPCs: list/get only. Trust is loaded from the SignerDirectory sidecar.

use crate::proto::*;
use crate::HelixMindServiceImpl;
use helix_mind_core::l2_claim::{ClaimCard, ClaimPhase, UseClass};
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
