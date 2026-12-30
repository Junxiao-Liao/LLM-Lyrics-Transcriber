use crate::app_paths::{AppPaths, StorageMode};
use crate::encrypted_vault::{
    delete_secret, load_secret, masked_api_key_fingerprint, store_secret,
};
use anyhow::{bail, Context, Result};
use uuid::Uuid;

const SERVICE_NAME: &str = "lyrics-generator";
const SYSTEM_KEYCHAIN_SURVIVES_RESTART: bool = !cfg!(target_os = "linux");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretStorageBackend {
    OsKeychain,
    EncryptedLocalVault,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedApiKeyInfo {
    pub backend: SecretStorageBackend,
    pub masked_fingerprint: String,
}

pub fn profile_key_account(profile_id: Uuid) -> String {
    format!("api-profile:{profile_id}")
}

pub fn store_profile_api_key(
    paths: &AppPaths,
    profile_id: Uuid,
    api_key: &str,
) -> Result<SavedApiKeyInfo> {
    if matches!(paths.storage_mode, StorageMode::Portable) {
        return store_in_encrypted_vault(paths, profile_id, api_key);
    }
    if !SYSTEM_KEYCHAIN_SURVIVES_RESTART {
        let saved = store_in_encrypted_vault(paths, profile_id, api_key)?;
        if load_secret(paths, profile_id)?.as_deref() != Some(api_key) {
            bail!("the saved API key could not be read back");
        }
        if let Ok(entry) = keychain_entry(profile_id) {
            let _ = entry.delete_credential();
        }
        return Ok(saved);
    }
    if let Ok(entry) = keychain_entry(profile_id) {
        let stored = entry.set_password(api_key).is_ok()
            && entry.get_password().ok().as_deref() == Some(api_key);
        if stored {
            let _ = delete_secret(paths, profile_id);
            return Ok(SavedApiKeyInfo {
                backend: SecretStorageBackend::OsKeychain,
                masked_fingerprint: masked_api_key_fingerprint(api_key),
            });
        }
        let _ = entry.delete_credential();
    }
    store_in_encrypted_vault(paths, profile_id, api_key)
}

pub fn load_profile_api_key(
    paths: &AppPaths,
    profile_id: Uuid,
) -> Result<Option<(String, SecretStorageBackend)>> {
    let vault_secret = load_secret(paths, profile_id)
        .map(|secret| secret.map(|secret| (secret, SecretStorageBackend::EncryptedLocalVault)));
    let vault_is_preferred =
        !SYSTEM_KEYCHAIN_SURVIVES_RESTART || matches!(paths.storage_mode, StorageMode::Portable);
    if vault_is_preferred && matches!(vault_secret, Ok(Some(_))) {
        return vault_secret;
    }
    if !matches!(paths.storage_mode, StorageMode::Portable) {
        if let Ok(entry) = keychain_entry(profile_id) {
            match entry.get_password() {
                Ok(secret) if !secret.is_empty() => {
                    let backend = if SYSTEM_KEYCHAIN_SURVIVES_RESTART {
                        SecretStorageBackend::OsKeychain
                    } else {
                        store_profile_api_key(paths, profile_id, &secret)
                            .map(|saved| saved.backend)
                            .unwrap_or(SecretStorageBackend::OsKeychain)
                    };
                    return Ok(Some((secret, backend)));
                }
                Ok(_) => {}
                Err(keyring::Error::NoEntry) => {}
                Err(_) => {}
            }
        }
    }
    vault_secret
}

pub fn delete_profile_api_key(paths: &AppPaths, profile_id: Uuid) -> Result<()> {
    if !matches!(paths.storage_mode, StorageMode::Portable) {
        if let Ok(entry) = keychain_entry(profile_id) {
            let _ = entry.delete_credential();
        }
    }
    delete_secret(paths, profile_id)
}

fn store_in_encrypted_vault(
    paths: &AppPaths,
    profile_id: Uuid,
    api_key: &str,
) -> Result<SavedApiKeyInfo> {
    let masked_fingerprint = store_secret(paths, profile_id, api_key)?;
    Ok(SavedApiKeyInfo {
        backend: SecretStorageBackend::EncryptedLocalVault,
        masked_fingerprint,
    })
}

fn keychain_entry(profile_id: Uuid) -> Result<keyring::Entry> {
    keyring::Entry::new(SERVICE_NAME, &profile_key_account(profile_id))
        .context("failed to open OS keychain entry")
}
