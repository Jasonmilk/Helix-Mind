use helix_mind_core::config::{ApiConfig, Transport};
use helix_mind_core::config::Config;
use helix_mind_core::l2_claim::SignerDirectory;
use helix_mind_storage::StorageEngine;
use helix_mind_storage::conversation::ConversationStore;
use helix_mind_storage::lodestone::LodestoneStore;
use helix_mind_retrieval::RetrievalEngine;
use helix_mind_metabolism::MetabolismEngine;
use helix_mind_cognitive::CognitiveCraft;
use helix_mind_federation::FederationEngine;
use helix_mind_reincarnation::ReincarnationEngine;
use crate::proto::helix_mind_server::HelixMindServer;
use crate::proto::*;          // 导入所有 gRPC 消息类型
use std::sync::Arc;
use tonic::{Request, Response, Status};
use std::net::SocketAddr;

pub struct HelixMindServiceImpl {
    pub config: Config,
    pub storage: Arc<StorageEngine>,
    pub retrieval: Arc<RetrievalEngine>,
    pub metabolism: Arc<MetabolismEngine>,
    pub federation: Arc<FederationEngine>,
    pub reincarnation: Arc<ReincarnationEngine>,
    pub cognitive: Arc<CognitiveCraft>,
    pub lodestone: Arc<LodestoneStore>,
    pub conversation: Arc<ConversationStore>,
    /// Trusted verification keys for reading signed L2 claims. Loaded from a sidecar.
    pub claim_signers: SignerDirectory,
}

impl HelixMindServiceImpl {
    pub fn new(
        config: Config,
        storage: Arc<StorageEngine>,
        retrieval: Arc<RetrievalEngine>,
        metabolism: Arc<MetabolismEngine>,
        federation: Arc<FederationEngine>,
        reincarnation: Arc<ReincarnationEngine>,
        cognitive: Arc<CognitiveCraft>,
    ) -> Self {
        let lodestone = Arc::new(LodestoneStore::new(config.storage.lodestone_dir.clone()));
        let conversation_root = std::path::Path::new(&config.storage.lodestone_dir).with_file_name("conversations");
        let conversation = Arc::new(ConversationStore::new(conversation_root));
        let claim_signers = load_claim_signers(&config.storage.sqlite_path);
        Self {
            config,
            storage,
            retrieval,
            metabolism,
            federation,
            reincarnation,
            cognitive,
            lodestone,
            conversation,
            claim_signers,
        }
    }
}

/// Sidecar trust file: next to the SQLite DB, `<db-stem>.claim_signers.json`.
/// Shape: {"helix":[{"l0_hash","public_key"}],"human":[{"name","public_key"}]}.
/// Missing file = empty directory (then signed claim reads fail closed).
pub fn claim_signers_path(sqlite_path: &str) -> std::path::PathBuf {
    std::path::Path::new(sqlite_path).with_extension("claim_signers.json")
}
fn load_claim_signers(sqlite_path: &str) -> SignerDirectory {
    let path = claim_signers_path(sqlite_path);
    match std::fs::read_to_string(&path) {
        Ok(text) => match SignerDirectory::from_json(&text) {
            Ok(d) => d,
            Err(e) => { tracing::warn!(path = %path.display(), error = %e, "L2 claim signer sidecar invalid; using empty directory"); SignerDirectory::default() }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => SignerDirectory::default(),
        Err(e) => { tracing::warn!(path = %path.display(), error = %e, "L2 claim signer sidecar unreadable; using empty directory"); SignerDirectory::default() }
    }
}

/// 启动 gRPC 服务（ADR-0019 P3b：支持 Tcp / Unix 双传输模式）。
///
/// - `Transport::Tcp`：远程部署；`listen_addr` 解析为 SocketAddr，mTLS 预留。
/// - `Transport::Unix`：本地 UDS；`listen_addr` 视为 socket 路径，
///   SO_PEERCRED 白名单鉴权（`trusted_uids`，fail-closed）。
pub async fn serve(
    config: &ApiConfig,
    service: HelixMindServiceImpl,
) -> Result<(), Box<dyn std::error::Error>> {
    let server = HelixMindServer::new(service);
    // Z3 (P0-Pre): health probe is core gRPC infrastructure (the "serving lamp"),
    // standard gRPC/tonic probe — belongs here, not deferred to P3.
    let health = crate::health::HealthServer::new(crate::health::HealthServiceImpl);

    match config.transport {
        Transport::Tcp => {
            let addr: SocketAddr = config.listen_addr.parse()?;
            tracing::info!("Starting gRPC server (TCP) on {}", addr);
            let validation =
                crate::middleware::ValidationLayer::new(config.max_system_load);
            tonic::transport::Server::builder()
                .layer(tonic::service::interceptor(validation))
                .add_service(server)
                .add_service(health)
                .serve(addr)
                .await?;
        }
        Transport::Unix => {
            let path = &config.listen_addr;
            let _ = std::fs::remove_file(path);
            let listener = tokio::net::UnixListener::bind(path)?;
            tracing::info!("Starting gRPC server (UDS) on {}", path);
            let incoming = tokio_stream::wrappers::UnixListenerStream::new(listener);
            // 身份层（fail-closed）→ 内容层（metadata 校验 / 日志 / 负载）
            let auth = crate::middleware::PeerCredAuth::new(config.trusted_uids.clone());
            let validation =
                crate::middleware::ValidationLayer::new(config.max_system_load);
            tonic::transport::Server::builder()
                .layer(tonic::service::interceptor(auth))
                .layer(tonic::service::interceptor(validation))
                .add_service(server)
                .add_service(health)
                .serve_with_incoming(incoming)
                .await?;
        }
    }
    Ok(())
}

#[tonic::async_trait]
impl crate::proto::helix_mind_server::HelixMind for HelixMindServiceImpl {
    async fn query(&self, request: Request<QueryRequest>) -> Result<Response<QueryResponse>, Status> {
        if !self.config.api.layer1_enabled {
            return Err(Status::unavailable("Layer 1 API is disabled"));
        }
        super::layer1::handle_query(self, request).await
    }
    async fn remember(&self, request: Request<RememberRequest>) -> Result<Response<RememberResponse>, Status> {
        if !self.config.api.layer1_enabled {
            return Err(Status::unavailable("Layer 1 API is disabled"));
        }
        super::layer1::handle_remember(self, request).await
    }
    async fn forget(&self, request: Request<ForgetRequest>) -> Result<Response<ForgetResponse>, Status> {
        if !self.config.api.layer1_enabled {
            return Err(Status::unavailable("Layer 1 API is disabled"));
        }
        super::layer1::handle_forget(self, request).await
    }
    async fn advanced_query(&self, request: Request<AdvancedQueryRequest>) -> Result<Response<QueryResponse>, Status> {
        if !self.config.api.layer2_enabled {
            return Err(Status::unavailable("Layer 2 API is disabled"));
        }
        super::layer2::handle_advanced_query(self, request).await
    }
    async fn helix_query(&self, request: Request<HelixQueryRequest>) -> Result<Response<HelixQueryResult>, Status> {
        super::layer3::handle_helix_query(self, request).await
    }
    async fn query_keywords(&self, request: Request<QueryKeywordsRequest>) -> Result<Response<QueryKeywordsResponse>, Status> {
        let req = request.into_inner();
        Ok(Response::new(QueryKeywordsResponse { keywords: self.retrieval.keywords_for_query(&req.query) }))
    }
    async fn helix_consolidate(&self, request: Request<HelixConsolidateRequest>) -> Result<Response<HelixConsolidateResult>, Status> {
        super::layer3::handle_helix_consolidate(self, request).await
    }
    async fn helix_craft(&self, request: Request<HelixCraftRequest>) -> Result<Response<HelixCraftResult>, Status> {
        super::layer3::handle_helix_craft(self, request).await
    }

    async fn ana_wakeup(&self, request: Request<AnaWakeupRequest>) -> Result<Response<AnaWakeupResult>, Status> {
        super::layer3::handle_ana_wakeup(self, request).await
    }

    async fn ana_wakeup_ack(&self, request: Request<AnaWakeupAckRequest>) -> Result<Response<AnaWakeupAckResult>, Status> {
        super::layer3::handle_ana_wakeup_ack(self, request).await
    }
    async fn federated_dag_share(&self, request: Request<FederatedDagShareRequest>) -> Result<Response<FederatedDagShareResponse>, Status> {
        super::layer3::handle_federated_share(self, request).await
    }
    async fn trigger_reincarnation(&self, request: Request<TriggerReincarnationRequest>) -> Result<Response<TriggerReincarnationResponse>, Status> {
        super::layer3::handle_reincarnation(self, request).await
    }
    async fn reload_gene_lock(&self, request: Request<ReloadGeneLockRequest>) -> Result<Response<ReloadGeneLockResponse>, Status> {
        super::layer3::handle_reload_gene_lock(self, request).await
    }
    async fn sync_human_view(&self, request: Request<SyncHumanViewRequest>) -> Result<Response<SyncHumanViewResponse>, Status> {
        super::layer3::handle_sync_human_view(self, request).await
    }
    async fn assemble_context(&self, request: Request<AssembleContextRequest>) -> Result<Response<AssembleContextResult>, Status> {
        super::layer3::handle_assemble_context(self, request).await
    }
    async fn need_arbitration(&self, request: Request<ArbitrationRequest>) -> Result<Response<ArbitrationResult>, Status> {
        super::layer3::handle_need_arbitration(self, request).await
    }
    async fn lodestone_list(&self, request: Request<LodestoneListRequest>) -> Result<Response<LodestoneListResult>, Status> {
        super::lodestone_api::handle_list(self, request).await
    }
    async fn lodestone_read(&self, request: Request<LodestoneReadRequest>) -> Result<Response<LodestoneReadResult>, Status> {
        super::lodestone_api::handle_read(self, request).await
    }
    async fn lodestone_apply(&self, request: Request<LodestoneApplyRequest>) -> Result<Response<LodestoneApplyResult>, Status> {
        super::lodestone_api::handle_apply(self, request).await
    }
    async fn conversation_append(&self, request: Request<ConversationAppendRequest>) -> Result<Response<ConversationAppendResult>, Status> {
        super::conversation_api::handle_append(self, request).await
    }
    async fn conversation_tail(&self, request: Request<ConversationTailRequest>) -> Result<Response<ConversationTailResult>, Status> {
        super::conversation_api::handle_tail(self, request).await
    }
    async fn conversation_card(&self, request: Request<ConversationCardRequest>) -> Result<Response<ConversationCardResult>, Status> {
        super::conversation_api::handle_card(self, request).await
    }
    async fn l2_claim_list(&self, request: Request<L2ClaimListRequest>) -> Result<Response<L2ClaimListResult>, Status> {
        super::claim_api::handle_list(self, request).await
    }
    async fn l2_claim_get(&self, request: Request<L2ClaimGetRequest>) -> Result<Response<L2ClaimGetResult>, Status> {
        super::claim_api::handle_get(self, request).await
    }
    async fn l2_verify_derivation(&self, request: Request<L2VerifyDerivationRequest>) -> Result<Response<L2VerifyDerivationResult>, Status> {
        super::claim_api::handle_verify_derivation(self, request).await
    }
    async fn l2_admit_derivation(&self, request: Request<L2AdmitDerivationRequest>) -> Result<Response<L2AdmitDerivationResult>, Status> {
        super::claim_api::handle_admit_derivation(self, request).await
    }
    async fn l2_propose_observation(&self, request: Request<L2ProposeObservationRequest>) -> Result<Response<L2ProposeObservationResult>, Status> {
        super::claim_api::handle_propose_observation(self, request).await
    }
    async fn l2_list_observation_proposals(&self, request: Request<L2ListObservationProposalsRequest>) -> Result<Response<L2ListObservationProposalsResult>, Status> {
        super::claim_api::handle_list_observation_proposals(self, request).await
    }
}
