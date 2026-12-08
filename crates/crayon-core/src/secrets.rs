use std::collections::HashMap;
use std::fmt;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use chrono::{DateTime, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::error::{CrayonError, CrayonResult};

/// Non-sensitive reference to an encrypted secret stored in `SecretVault`.
/// Never contains plaintext secret material.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretRef {
    pub id: String,
    pub name: String,
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub key_id: String,
    pub key_version: u32,
    pub created_at: DateTime<Utc>,
    pub rotated_at: Option<DateTime<Utc>>,
}

impl fmt::Debug for SecretRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SecretRef")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("organization_id", &self.organization_id)
            .field("workspace_id", &self.workspace_id)
            .field("key_id", &self.key_id)
            .field("key_version", &self.key_version)
            .finish()
    }
}

impl fmt::Display for SecretRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "secret://{}/{}:{} (key={}, v{})",
            self.organization_id, self.name, self.id, self.key_id, self.key_version
        )
    }
}

/// Zeroizing wrapper for plaintext secret values.
/// `Debug` and `Display` always emit `[REDACTED]`. Does not implement `Serialize`.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SecretValue {
    inner: String,
}

impl SecretValue {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            inner: value.into(),
        }
    }

    pub fn expose_secret(&self) -> &str {
        &self.inner
    }
}

impl fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

impl fmt::Display for SecretValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

#[derive(Clone, Zeroize, ZeroizeOnDrop)]
struct VaultKey {
    #[zeroize(skip)]
    version: u32,
    bytes: [u8; 32],
}

#[derive(Clone)]
struct EncryptedSecretRecord {
    secret_ref: SecretRef,
    nonce_b64: String,
    ciphertext_b64: String,
}

/// In-memory AES-256-GCM secret vault with key-ID tracking and key rotation.
pub struct SecretVault {
    active_key_id: String,
    keys: HashMap<String, VaultKey>,
    records: HashMap<String, EncryptedSecretRecord>,
}

impl fmt::Debug for SecretVault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SecretVault")
            .field("active_key_id", &self.active_key_id)
            .field("key_count", &self.keys.len())
            .field("secret_count", &self.records.len())
            .finish()
    }
}

impl SecretVault {
    pub fn new_with_random_key(key_id: impl Into<String>) -> Self {
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        let vault = Self::new_with_key(key_id, bytes);
        bytes.zeroize();
        vault
    }

    pub fn new_with_key(key_id: impl Into<String>, key_bytes: [u8; 32]) -> Self {
        let key_id = key_id.into();
        let mut keys = HashMap::new();
        keys.insert(
            key_id.clone(),
            VaultKey {
                version: 1,
                bytes: key_bytes,
            },
        );
        Self {
            active_key_id: key_id,
            keys,
            records: HashMap::new(),
        }
    }

    pub fn register_key(
        &mut self,
        key_id: impl Into<String>,
        key_bytes: [u8; 32],
        version: u32,
    ) -> CrayonResult<()> {
        let key_id = key_id.into();
        if key_id.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "key_id",
                "key_id must not be empty",
            ));
        }
        self.keys.insert(
            key_id,
            VaultKey {
                version,
                bytes: key_bytes,
            },
        );
        Ok(())
    }

    pub fn set_active_key(&mut self, key_id: &str) -> CrayonResult<()> {
        if !self.keys.contains_key(key_id) {
            return Err(CrayonError::not_found("vault_key", key_id));
        }
        self.active_key_id = key_id.to_string();
        Ok(())
    }

    fn build_aad(
        org_id: &str,
        ws_id: Option<&str>,
        secret_id: &str,
        name: &str,
        key_id: &str,
    ) -> Vec<u8> {
        format!(
            "{org_id}|{}|{secret_id}|{name}|{key_id}",
            ws_id.unwrap_or("_org_")
        )
        .into_bytes()
    }

    fn encrypt_with_key(
        key: &VaultKey,
        plaintext: &[u8],
        aad: &[u8],
    ) -> CrayonResult<(String, String)> {
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key.bytes));
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, Payload { msg: plaintext, aad })
            .map_err(|_| CrayonError::permanent_internal("AES-256-GCM encryption failed"))?;
        Ok((B64.encode(nonce_bytes), B64.encode(ciphertext)))
    }

    fn decrypt_with_key(
        key: &VaultKey,
        nonce_b64: &str,
        ciphertext_b64: &str,
        aad: &[u8],
    ) -> CrayonResult<SecretValue> {
        let nonce_raw = B64
            .decode(nonce_b64)
            .map_err(|_| CrayonError::data_integrity("invalid secret nonce encoding"))?;
        if nonce_raw.len() != 12 {
            return Err(CrayonError::data_integrity("invalid secret nonce length"));
        }
        let ciphertext_raw = B64
            .decode(ciphertext_b64)
            .map_err(|_| CrayonError::data_integrity("invalid secret ciphertext encoding"))?;
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key.bytes));
        let nonce = Nonce::from_slice(&nonce_raw);
        let mut pt = cipher
            .decrypt(
                nonce,
                Payload {
                    msg: &ciphertext_raw,
                    aad,
                },
            )
            .map_err(|_| CrayonError::data_integrity("secret decryption/authentication failed"))?;
        let text = String::from_utf8(pt.clone())
            .map_err(|_| CrayonError::data_integrity("secret plaintext is not valid UTF-8"))?;
        pt.zeroize();
        Ok(SecretValue::new(text))
    }

    pub fn put_secret(
        &mut self,
        organization_id: impl Into<String>,
        workspace_id: Option<String>,
        name: impl Into<String>,
        plaintext: &str,
        now: DateTime<Utc>,
    ) -> CrayonResult<SecretRef> {
        let organization_id = organization_id.into();
        let name = name.into();
        if name.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "name",
                "secret name must not be empty",
            ));
        }
        if plaintext.is_empty() {
            return Err(CrayonError::validation_field(
                "plaintext",
                "secret value must not be empty",
            ));
        }

        let active_key_id = self.active_key_id.clone();
        let key = self
            .keys
            .get(&active_key_id)
            .ok_or_else(|| CrayonError::permanent_internal("active vault key missing"))?;

        let secret_id = format!("sec_{}", Uuid::new_v4().simple());
        let aad = Self::build_aad(
            &organization_id,
            workspace_id.as_deref(),
            &secret_id,
            &name,
            &active_key_id,
        );
        let (nonce_b64, ciphertext_b64) =
            Self::encrypt_with_key(key, plaintext.as_bytes(), &aad)?;

        let secret_ref = SecretRef {
            id: secret_id.clone(),
            name,
            organization_id,
            workspace_id,
            key_id: active_key_id,
            key_version: key.version,
            created_at: now,
            rotated_at: None,
        };

        self.records.insert(
            secret_id,
            EncryptedSecretRecord {
                secret_ref: secret_ref.clone(),
                nonce_b64,
                ciphertext_b64,
            },
        );
        Ok(secret_ref)
    }

    pub fn get_secret(
        &self,
        secret_id: &str,
        organization_id: &str,
        workspace_id: Option<&str>,
    ) -> CrayonResult<SecretValue> {
        let record = self
            .records
            .get(secret_id)
            .ok_or_else(|| CrayonError::not_found("secret", secret_id))?;

        if record.secret_ref.organization_id != organization_id
            || record.secret_ref.workspace_id.as_deref() != workspace_id
        {
            return Err(CrayonError::authorization(
                "cross-tenant secret access denied",
            ));
        }

        let key = self
            .keys
            .get(&record.secret_ref.key_id)
            .ok_or_else(|| CrayonError::data_integrity("secret encryption key unavailable"))?;

        let aad = Self::build_aad(
            &record.secret_ref.organization_id,
            record.secret_ref.workspace_id.as_deref(),
            &record.secret_ref.id,
            &record.secret_ref.name,
            &record.secret_ref.key_id,
        );

        Self::decrypt_with_key(key, &record.nonce_b64, &record.ciphertext_b64, &aad)
    }

    pub fn rotate_secret_key(
        &mut self,
        secret_id: &str,
        organization_id: &str,
        workspace_id: Option<&str>,
        now: DateTime<Utc>,
    ) -> CrayonResult<SecretRef> {
        let plaintext = self.get_secret(secret_id, organization_id, workspace_id)?;
        let active_key_id = self.active_key_id.clone();
        let active_key = self
            .keys
            .get(&active_key_id)
            .ok_or_else(|| CrayonError::permanent_internal("active vault key missing"))?;

        let record = self
            .records
            .get(secret_id)
            .ok_or_else(|| CrayonError::not_found("secret", secret_id))?;

        let aad = Self::build_aad(
            &record.secret_ref.organization_id,
            record.secret_ref.workspace_id.as_deref(),
            &record.secret_ref.id,
            &record.secret_ref.name,
            &active_key_id,
        );
        let (nonce_b64, ciphertext_b64) =
            Self::encrypt_with_key(active_key, plaintext.expose_secret().as_bytes(), &aad)?;

        let record_mut = self
            .records
            .get_mut(secret_id)
            .ok_or_else(|| CrayonError::not_found("secret", secret_id))?;
        record_mut.nonce_b64 = nonce_b64;
        record_mut.ciphertext_b64 = ciphertext_b64;
        record_mut.secret_ref.key_id = active_key_id;
        record_mut.secret_ref.key_version = active_key.version;
        record_mut.secret_ref.rotated_at = Some(now);
        Ok(record_mut.secret_ref.clone())
    }

    pub fn delete_secret(
        &mut self,
        secret_id: &str,
        organization_id: &str,
        workspace_id: Option<&str>,
    ) -> CrayonResult<()> {
        let record = self
            .records
            .get(secret_id)
            .ok_or_else(|| CrayonError::not_found("secret", secret_id))?;
        if record.secret_ref.organization_id != organization_id
            || record.secret_ref.workspace_id.as_deref() != workspace_id
        {
            return Err(CrayonError::authorization(
                "cross-tenant secret deletion denied",
            ));
        }
        self.records.remove(secret_id);
        Ok(())
    }

    pub fn get_ref(&self, secret_id: &str) -> Option<&SecretRef> {
        self.records.get(secret_id).map(|r| &r.secret_ref)
    }
}
