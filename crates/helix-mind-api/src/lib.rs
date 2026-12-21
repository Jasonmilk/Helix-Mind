pub mod layer1;
pub mod layer2;
pub mod layer3;
pub mod server;
pub mod sleep_review;
pub mod alarm;
pub mod health;
pub mod middleware;
pub mod lodestone_api;
pub mod conversation_api;
pub mod claim_api;

// Generated proto code — exposed as crate::proto
pub mod proto {
    tonic::include_proto!("helix_mind");
}

pub use server::HelixMindServiceImpl;
pub use server::serve;
