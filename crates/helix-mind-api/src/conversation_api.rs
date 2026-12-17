//! gRPC surface for the Mind-owned conversation record (writer A, 2026-12-17).

use crate::proto::*;
use crate::HelixMindServiceImpl;
use helix_mind_storage::conversation::{ConversationEntry as StoreEntry, ConversationError, ConversationInput};
use tonic::{Request, Response, Status};

fn to_status(e: ConversationError) -> Status {
    match e {
        ConversationError::Invalid(m) => Status::invalid_argument(m),
        ConversationError::Conflict(m) => Status::failed_precondition(m),
        ConversationError::Io(m) => Status::internal(m),
    }
}

fn to_proto(e: StoreEntry) -> ConversationEntry {
    ConversationEntry { seq: e.seq, role: e.role, text: e.text }
}

pub async fn handle_append(
    service: &HelixMindServiceImpl,
    request: Request<ConversationAppendRequest>,
) -> Result<Response<ConversationAppendResult>, Status> {
    let req = request.into_inner();
    if !req.card.trim().is_empty() {
        service
            .conversation
            .bind_card(&req.conversation_id, &req.card)
            .map_err(to_status)?;
    }
    let inputs = req
        .entries
        .into_iter()
        .map(|e| ConversationInput { role: e.role, text: e.text })
        .collect::<Vec<_>>();
    let out = service
        .conversation
        .append(&req.conversation_id, &req.turn_key, &inputs)
        .map_err(to_status)?;
    Ok(Response::new(ConversationAppendResult {
        as_of_seq: out.as_of_seq,
        entries: out.entries.into_iter().map(to_proto).collect(),
    }))
}

pub async fn handle_card(
    service: &HelixMindServiceImpl,
    request: Request<ConversationCardRequest>,
) -> Result<Response<ConversationCardResult>, Status> {
    let req = request.into_inner();
    let card = service
        .conversation
        .card_for(&req.conversation_id)
        .map_err(to_status)?;
    Ok(Response::new(ConversationCardResult {
        found: card.is_some(),
        card: card.unwrap_or_default(),
    }))
}

pub async fn handle_tail(
    service: &HelixMindServiceImpl,
    request: Request<ConversationTailRequest>,
) -> Result<Response<ConversationTailResult>, Status> {
    let req = request.into_inner();
    let out = service
        .conversation
        .tail(&req.conversation_id, req.limit)
        .map_err(to_status)?;
    Ok(Response::new(ConversationTailResult {
        entries: out.entries.into_iter().map(to_proto).collect(),
        as_of_seq: out.as_of_seq,
        has_more: out.has_more,
    }))
}
