use secure_messaging_shared::error::CryptoError;
use sodiumoxide::crypto::{box_, sign};
use zeroize::Zeroize;

pub struct CryptoEngine;

impl CryptoEngine {
    pub fn new() -> Result<Self, CryptoError> {
        sodiumoxide::init().map_err(|e| CryptoError::InitializationFailed(e.to_string()))?;
        Ok(CryptoEngine)
    }

    pub fn generate_x25519_keypair(&self) -> (x25519_dalek::PublicKey, x25519_dalek::StaticSecret) {
        let secret = x25519_dalek::StaticSecret::new(rand_core::OsRng);
        let public = x25519_dalek::PublicKey::from(&secret);
        (public, secret)
    }

    pub fn generate_ed25519_keypair(&self) -> (sign::PublicKey, sign::SecretKey) {
        sign::gen_keypair()
    }
}
use crate::types::{CryptoError, KeyPair, PublicKey, SecretKey};
use zeroize::Zeroize;

pub struct CryptoEngine;

impl CryptoEngine {
    pub fn new() -> Result<Self, CryptoError> {
        sodiumoxide::init().map_err(|e| CryptoError::InitializationFailed(e.to_string()))?;
        Ok(CryptoEngine)
    }

    pub fn generate_x25519_keypair(&self) -> KeyPair {
        let (pk, sk) = sodiumoxide::crypto::box_::gen_keypair();
        KeyPair {
            public: PublicKey(pk.as_ref().to_vec()),
            secret: SecretKey(sk.as_ref().to_vec()),
        }
    }

    pub fn generate_ed25519_keypair(&self) -> KeyPair {
        let (pk, sk) = sodiumoxide::crypto::sign::gen_keypair();
        KeyPair {
            public: PublicKey(pk.as_ref().to_vec()),
            secret: SecretKey(sk.as_ref().to_vec()),
        }
    }

    pub fn encrypt_message(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>, CryptoError> {
        use sodiumoxide::crypto::secretbox;
        
        let nonce = secretbox::gen_nonce();
        let key = secretbox::Key::from_slice(key)
            .ok_or_else(|| CryptoError::EncryptionFailed("Invalid key length".to_string()))?;
        
        let ciphertext = secretbox::seal(plaintext, &nonce, &key);
        let mut result = nonce.as_ref().to_vec();
        result.extend_from_slice(&ciphertext);
        
        Ok(result)
    }

    pub fn decrypt_message(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>, CryptoError> {
        use sodiumoxide::crypto::secretbox;
        
        if ciphertext.len() < secretbox::NONCEBYTES {
            return Err(CryptoError::DecryptionFailed("Ciphertext too short".to_string()));
        }
        
        let nonce = secretbox::Nonce::from_slice(&ciphertext[..secretbox::NONCEBYTES])
            .ok_or_else(|| CryptoError::DecryptionFailed("Invalid nonce".to_string()))?;
        let key = secretbox::Key::from_slice(key)
            .ok_or_else(|| CryptoError::DecryptionFailed("Invalid key length".to_string()))?;
        
        secretbox::open(&ciphertext[secretbox::NONCEBYTES..], &nonce, &key)
            .map_err(|_| CryptoError::DecryptionFailed("Decryption failed".to_string()))
    }
}