//! gRPC surface for the Lodestone card store (minimal tool contract).

use crate::proto::*;
use crate::HelixMindServiceImpl;
use helix_mind_storage::lodestone::{LodestoneApplyRequest as StoreApplyRequest, LodestoneError};
use tonic::{Request, Response, Status};

fn to_status(e: LodestoneError) -> Status {
    match e {
        LodestoneError::Invalid(m) => Status::invalid_argument(m),
        LodestoneError::NotFound(m) => Status::not_found(m),
        LodestoneError::Conflict(m) => Status::failed_precondition(m),
        LodestoneError::Io(m) => Status::internal(m),
    }
}

pub async fn handle_list(
    service: &HelixMindServiceImpl,
    _request: Request<LodestoneListRequest>,
) -> Result<Response<LodestoneListResult>, Status> {
    let cards = service.lodestone.list_cards().map_err(to_status)?;
    Ok(Response::new(LodestoneListResult { cards }))
}

pub async fn handle_read(
    service: &HelixMindServiceImpl,
    request: Request<LodestoneReadRequest>,
) -> Result<Response<LodestoneReadResult>, Status> {
    let req = request.into_inner();
    let slug = (!req.slug.is_empty()).then_some(req.slug.as_str());
    let anchor = (!req.anchor.is_empty()).then_some(req.anchor.as_str());
    let out = service
        .lodestone
        .read(&req.card, &req.depth, slug, anchor)
        .map_err(to_status)?;
    Ok(Response::new(LodestoneReadResult {
        text: out.text,
        diagnostics: out.diagnostics,
        slugs: out.slugs,
        handles: out.handles,
    }))
}

pub async fn handle_apply(
    service: &HelixMindServiceImpl,
    request: Request<LodestoneApplyRequest>,
) -> Result<Response<LodestoneApplyResult>, Status> {
    let req = request.into_inner();
    let out = service
        .lodestone
        .apply(&StoreApplyRequest {
            card: req.card,
            op: req.op,
            slug: req.slug,
            title: req.title,
            text: req.text,
            topic: req.topic,
            signer: req.signer,
            reason: req.reason,
        })
        .map_err(to_status)?;
    Ok(Response::new(LodestoneApplyResult {
        ok: true,
        text: out.text,
        audit: out.audit,
        diagnostics: out.diagnostics,
        event_seq: out.event_seq,
        slug: out.slug,
        handle: out.handle,
        accepted_revisions: out.accepted_revisions,
    }))
}
