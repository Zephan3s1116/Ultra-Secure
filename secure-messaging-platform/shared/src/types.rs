use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserIdentity {
    pub user_id: UserId,
    pub identity_public: Vec<u8>,
    pub signing_public: Vec<u8>,
    pub proof: Vec<u8>,
    pub registered_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub version: u32,
    pub message_id: MessageId,
    pub sender: UserId,
    pub recipient: UserId,
    pub ciphertext: Vec<u8>,
    pub timestamp_bucket: chrono::DateTime<chrono::Utc>,
    pub metadata: MessageMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    pub padding: usize,
    pub mixnet_hops: u8,
}

pub type UserId = Uuid;
pub type MessageId = Uuid;
pub type SessionId = Uuid;