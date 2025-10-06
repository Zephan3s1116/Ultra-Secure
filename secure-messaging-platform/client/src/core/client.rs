use secure_messaging_crypto::CryptoEngine;
use secure_messaging_shared::types::{UserIdentity, UserId};
use crate::crypto::key_store::KeyStore;
use crate::network::relay_client::RelayClient;

pub struct SecureClient {
    crypto_engine: CryptoEngine,
    key_store: KeyStore,
    relay_client: RelayClient,
    identity: Option<UserIdentity>,
}

impl SecureClient {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let crypto_engine = CryptoEngine::new()?;
        let key_store = KeyStore::new().await?;
        let relay_client = RelayClient::new().await?;

        Ok(SecureClient {
            crypto_engine,
            key_store,
            relay_client,
            identity: None,
        })
    }

    pub async fn register_identity(&mut self, username: &str) -> Result<UserIdentity, Box<dyn std::error::Error>> {
        // Generate identity keys using crypto crate
        let (signing_public, signing_private) = self.crypto_engine.generate_ed25519_keypair();
        let (identity_public, identity_private) = self.crypto_engine.generate_x25519_keypair();

        // Store keys using key_store
        self.key_store.store_signing_key(&signing_private).await?;
        self.key_store.store_identity_key(&identity_private).await?;

        // Create identity and register with server
        let identity = UserIdentity {
            user_id: UserId::new_v4(),
            identity_public: identity_public.as_bytes().to_vec(),
            signing_public: signing_public.as_ref().to_vec(),
            proof: vec![], // Would generate actual proof
            registered_at: chrono::Utc::now(),
        };

        self.relay_client.register_identity(&identity).await?;
        self.identity = Some(identity.clone());

        Ok(identity)
    }
}