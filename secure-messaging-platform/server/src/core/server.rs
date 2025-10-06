use secure_messaging_shared::types::{UserIdentity, Message};
use crate::storage::key_directory::KeyDirectory;
use crate::storage::message_store::MessageStore;

pub struct RelayServer {
    key_directory: KeyDirectory,
    message_store: MessageStore,
}

impl RelayServer {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let key_directory = KeyDirectory::new().await?;
        let message_store = MessageStore::new().await?;

        Ok(RelayServer {
            key_directory,
            message_store,
        })
    }

    pub async fn register_user(&mut self, identity: UserIdentity) -> Result<(), Box<dyn std::error::Error>> {
        self.key_directory.add_identity(identity).await?;
        Ok(())
    }

    pub async fn store_message(&mut self, message: Message) -> Result<(), Box<dyn std::error::Error>> {
        self.message_store.store(message).await?;
        Ok(())
    }
}