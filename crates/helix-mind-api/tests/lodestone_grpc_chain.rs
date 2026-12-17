//! Lodestone tool · real gRPC + real store chain (2026-12-17).
//!
//! Unlike the storage unit tests, this drives a live in-process HelixMindServer
//! and the generated client through the whole Mind side:
//! list cards -> add_lode topic/slice -> read lodes -> absorb -> converge ->
//! self_sign -> compress -> move_pointer -> read lode/body -> journal + pointer.

use helix_mind_api::proto::helix_mind_client::HelixMindClient;
use helix_mind_api::proto::helix_mind_server::HelixMindServer;
use helix_mind_api::proto::{
    ConversationAppendRequest, ConversationCardRequest, ConversationEntry, ConversationTailRequest, LodestoneApplyRequest,
    LodestoneListRequest, LodestoneReadRequest,
};
use helix_mind_api::HelixMindServiceImpl;
use helix_mind_core::config::Config;
use helix_mind_federation::FederationEngine;
use helix_mind_metabolism::MetabolismEngine;
use helix_mind_reincarnation::ReincarnationEngine;
use helix_mind_retrieval::RetrievalEngine;
use helix_mind_storage::StorageEngine;
use std::path::PathBuf;
use std::sync::Arc;
use tokio_stream::wrappers::TcpListenerStream;
use tonic::transport::Server;

const CARD: &str = "sessions/coffee.md";
const TOPIC_TITLE: &str = "topic tomato";
const TOPIC: &str = "topic-tomato";
const SLICE_TITLE: &str = "slice a";
const SLICE: &str = "slice-a";

async fn build_service() -> (HelixMindServiceImpl, PathBuf) {
    let root = std::env::temp_dir().join(format!("helix_lodestone_grpc_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let mut config = Config::default();
    config.storage.sqlite_path = root.join("mind.db").to_string_lossy().into_owned();
    config.storage.wal_dir = root.join("wal").to_string_lossy().into_owned();
    config.storage.lodestone_dir = root.join("lodestone").to_string_lossy().into_owned();
    let storage = StorageEngine::new(&config.storage).await.unwrap();
    let retrieval = Arc::new(RetrievalEngine::new(config.retrieval.clone(), storage.clone()));
    let metabolism = Arc::new(MetabolismEngine::new(config.metabolism.clone(), storage.clone()));
    let federation = Arc::new(FederationEngine::new(config.federation.clone(), storage.clone()));
    let reincarnation = Arc::new(ReincarnationEngine::new(config.lifecycle.clone(), storage.clone()));
    let service = HelixMindServiceImpl::new(
        config,
        storage,
        retrieval,
        metabolism,
        federation,
        reincarnation,
        Arc::new(helix_mind_cognitive::CognitiveCraft::new(
            Arc::new(helix_mind_metabolism::DeterministicAdapter::new(
                helix_mind_core::config::MetabolismConfig::default(),
            )),
            helix_mind_cognitive::CraftConfig::default(),
        )),
    );
    (service, root)
}

fn apply(op: &str) -> LodestoneApplyRequest {
    LodestoneApplyRequest {
        card: CARD.into(),
        op: op.into(),
        slug: String::new(),
        title: String::new(),
        text: String::new(),
        topic: String::new(),
        signer: String::new(),
        reason: String::new(),
    }
}

#[tokio::test]
async fn real_grpc_lodestone_chain_converges_self_signs_and_moves_pointer() {
    let (service, root) = build_service().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let incoming = TcpListenerStream::new(listener);
    let server = tokio::spawn(async move {
        Server::builder()
            .add_service(HelixMindServer::new(service))
            .serve_with_incoming(incoming)
            .await
            .unwrap();
    });
    let mut client = HelixMindClient::connect(format!("http://{addr}")).await.unwrap();

    let cards = client
        .lodestone_list(LodestoneListRequest {})
        .await
        .unwrap()
        .into_inner()
        .cards;
    assert!(cards.is_empty(), "fresh store must be empty, got {cards:?}");

    let mut req = apply("add_lode");
    req.title = TOPIC_TITLE.into();
    let added_topic = client.lodestone_apply(req).await.unwrap().into_inner();
    assert_eq!(added_topic.slug, TOPIC, "add_lode must return the resolved slug");
    assert!(added_topic.handle.starts_with("@r"), "handle: {}", added_topic.handle);

    let mut req = apply("add_lode");
    req.title = SLICE_TITLE.into();
    req.text = "## 思考\nfirst thought\n## 结论\nfirst conclusion\n".into();
    let added_slice = client.lodestone_apply(req).await.unwrap().into_inner();
    assert_eq!(added_slice.slug, SLICE);
    assert!(added_slice.handle.starts_with("@r"));

    let cards = client
        .lodestone_list(LodestoneListRequest {})
        .await
        .unwrap()
        .into_inner()
        .cards;
    assert_eq!(cards, vec![CARD.to_string()]);

    let lodes = client
        .lodestone_read(LodestoneReadRequest {
            card: CARD.into(),
            depth: "lodes".into(),
            slug: String::new(),
            anchor: String::new(),
        })
        .await
        .unwrap()
        .into_inner();
    assert!(lodes.text.contains("slice a  [draft]"), "{}", lodes.text);
    assert_eq!(lodes.slugs, vec![TOPIC.to_string(), SLICE.to_string()]);
    assert_eq!(lodes.handles, vec![added_topic.handle.clone(), added_slice.handle.clone()]);
    let slice_handle = added_slice.handle.clone();
    let topic_handle = added_topic.handle.clone();

    let mut req = apply("absorb");
    req.slug = slice_handle.clone();
    req.text = "accepted revision: add salt\n".into();
    let absorbed = client.lodestone_apply(req).await.unwrap().into_inner();
    assert_eq!(absorbed.accepted_revisions, 1);
    let mut req = apply("converge");
    req.slug = slice_handle.clone();
    client.lodestone_apply(req).await.unwrap();
    let con = client
        .lodestone_read(LodestoneReadRequest {
            card: CARD.into(),
            depth: "lodes".into(),
            slug: String::new(),
            anchor: String::new(),
        })
        .await
        .unwrap()
        .into_inner();
    assert!(con.text.contains("slice a  [converged]"), "{}", con.text);

    let mut req = apply("self_sign");
    req.slug = slice_handle.clone();
    req.signer = "helix".into();
    req.reason = "this is the conclusion I stand on now".into();
    let signed = client.lodestone_apply(req).await.unwrap().into_inner();
    assert!(signed.event_seq > 0);
    let mut req = apply("compress");
    req.slug = slice_handle.clone();
    req.text = "just the conclusion".into();
    client.lodestone_apply(req).await.unwrap();
    let mut req = apply("move_pointer");
    req.topic = topic_handle;
    req.slug = slice_handle.clone();
    client.lodestone_apply(req).await.unwrap();

    let lode = client
        .lodestone_read(LodestoneReadRequest {
            card: CARD.into(),
            depth: "lode".into(),
            slug: slice_handle.clone(),
            anchor: String::new(),
        })
        .await
        .unwrap()
        .into_inner();
    assert!(lode.text.contains("summary: just the conclusion"), "{}", lode.text);
    let body = client
        .lodestone_read(LodestoneReadRequest {
            card: CARD.into(),
            depth: "body".into(),
            slug: SLICE.into(),
            anchor: String::new(),
        })
        .await
        .unwrap()
        .into_inner();
    assert!(body.text.contains("[全文]"), "{}", body.text);

    let events = std::fs::read_to_string(root.join("lodestone").join("lodestone-events.jsonl")).unwrap();
    assert!(events.contains("\"kind\":\"self_sign\""), "{events}");
    assert!(events.contains("\"signer\":\"helix\""), "{events}");
    assert!(events.contains("\"kind\":\"move_pointer\""), "{events}");
    let pointers: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("lodestone").join("pointers.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(pointers[CARD][TOPIC], serde_json::json!(SLICE));

    server.abort();
}

#[tokio::test]
async fn real_grpc_conversation_append_tail_roundtrip() {
    let (service, root) = build_service().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let incoming = TcpListenerStream::new(listener);
    let server = tokio::spawn(async move {
        Server::builder().add_service(HelixMindServer::new(service)).serve_with_incoming(incoming).await.unwrap();
    });
    let mut client = HelixMindClient::connect(format!("http://{addr}")).await.unwrap();

    let entries = vec![
        ConversationEntry { seq: 0, role: "driver".into(), text: "hello".into() },
        ConversationEntry { seq: 0, role: "helix".into(), text: "hi".into() },
    ];
    let added = client
        .conversation_append(ConversationAppendRequest {
            conversation_id: "run-abc-p1".into(),
            turn_key: "turn-1".into(),
            entries: entries.clone(),
            card: "sessions/abc.md".into(),
        })
        .await
        .unwrap()
        .into_inner();
    assert_eq!(added.as_of_seq, 2);
    assert_eq!(added.entries.into_iter().map(|e| e.seq).collect::<Vec<_>>(), vec![1, 2]);

    let repeated = client
        .conversation_append(ConversationAppendRequest {
            conversation_id: "run-abc-p1".into(),
            turn_key: "turn-1".into(),
            entries,
            card: "sessions/abc.md".into(),
        })
        .await
        .unwrap()
        .into_inner();
    assert_eq!(repeated.as_of_seq, 2);
    assert!(repeated.entries.is_empty(), "same turn_key must not duplicate entries");

    let card = client
        .conversation_card(ConversationCardRequest { conversation_id: "run-abc-p1".into() })
        .await
        .unwrap()
        .into_inner();
    assert!(card.found);
    assert_eq!(card.card, "sessions/abc.md");

    let tail = client
        .conversation_tail(ConversationTailRequest { conversation_id: "run-abc-p1".into(), limit: 1 })
        .await
        .unwrap()
        .into_inner();
    assert_eq!(tail.as_of_seq, 2);
    assert!(tail.has_more);
    assert_eq!(tail.entries.len(), 1);
    assert_eq!(tail.entries[0].role, "helix");
    assert_eq!(tail.entries[0].text, "hi");
    assert!(root.join("conversations").join("run-abc-p1.jsonl").exists());

    server.abort();
}
