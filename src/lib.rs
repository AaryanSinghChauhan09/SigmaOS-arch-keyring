// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-arch-keyring: Arch Linux keyring management
//!
//! GPG key management for Arch Linux package signing.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum KeyStatus {
    Unknown,
    Revoked,
    Expired,
    Valid,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GpgKey {
    pub id: String,
    pub fingerprint: String,
    pub name: String,
    pub email: String,
    pub status: KeyStatus,
    pub created: u64,
    pub expires: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyringError {
    EmptyKeyId,
    EmptyFingerprint,
    DuplicateKey(String),
    KeyNotFound(String),
}

impl fmt::Display for KeyringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKeyId => write!(f, "key ID must not be empty"),
            Self::EmptyFingerprint => write!(f, "fingerprint must not be empty"),
            Self::DuplicateKey(id) => write!(f, "duplicate key {id}"),
            Self::KeyNotFound(id) => write!(f, "key not found {id}"),
        }
    }
}

impl std::error::Error for KeyringError {}

pub struct Keyring {
    keys: BTreeMap<String, GpgKey>,
}

impl Keyring {
    pub fn new() -> Self {
        Self {
            keys: BTreeMap::new(),
        }
    }

    pub fn add_key(&mut self, key: GpgKey) -> Result<(), KeyringError> {
        if key.id.trim().is_empty() {
            return Err(KeyringError::EmptyKeyId);
        }
        if key.fingerprint.trim().is_empty() {
            return Err(KeyringError::EmptyFingerprint);
        }
        let id = key.id.clone();
        if self.keys.contains_key(&id) {
            return Err(KeyringError::DuplicateKey(id.clone()));
        }
        self.keys.insert(id, key);
        Ok(())
    }

    pub fn remove_key(&mut self, id: &str) -> Result<(), KeyringError> {
        if !self.keys.contains_key(id) {
            return Err(KeyringError::KeyNotFound(id.into()));
        }
        self.keys.remove(id);
        Ok(())
    }

    pub fn get_key(&self, id: &str) -> Option<&GpgKey> {
        self.keys.get(id)
    }

    pub fn list_keys(&self) -> impl Iterator<Item = &GpgKey> {
        self.keys.values()
    }

    pub fn key_count(&self) -> usize {
        self.keys.len()
    }

    pub fn list_valid_keys(&self) -> impl Iterator<Item = &GpgKey> {
        self.keys.values().filter(|k| k.status == KeyStatus::Valid)
    }

    pub fn list_revoked_keys(&self) -> impl Iterator<Item = &GpgKey> {
        self.keys
            .values()
            .filter(|k| k.status == KeyStatus::Revoked)
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_ARCH_KEYRING_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/arch-keyring.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        let j = serde_json::to_string_pretty(&self.keys).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write via sibling temp file + rename; owner-only mode —
        // keyring state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let keys: BTreeMap<String, GpgKey> =
            serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self { keys })
    }
}

impl Default for Keyring {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let k = Keyring::new();
        assert_eq!(k.key_count(), 0);
    }

    #[test]
    fn test_add_key() {
        let mut k = Keyring::new();
        let key = GpgKey {
            id: "12345678".into(),
            fingerprint: "ABCD1234EFGH5678".into(),
            name: "SigmaOS Developer".into(),
            email: "dev@sigmaos.org".into(),
            status: KeyStatus::Valid,
            created: 1,
            expires: None,
        };
        k.add_key(key).unwrap();
        assert_eq!(k.key_count(), 1);
    }

    #[test]
    fn test_empty_id_rejected() {
        let mut k = Keyring::new();
        let key = GpgKey {
            id: "".into(),
            fingerprint: "ABCD1234EFGH5678".into(),
            name: "SigmaOS Developer".into(),
            email: "dev@sigmaos.org".into(),
            status: KeyStatus::Valid,
            created: 1,
            expires: None,
        };
        assert!(k.add_key(key).is_err());
    }

    #[test]
    fn test_list_valid_keys() {
        let mut k = Keyring::new();
        k.add_key(GpgKey {
            id: "1".into(),
            fingerprint: "ABC".into(),
            name: "Valid".into(),
            email: "valid@sigmaos.org".into(),
            status: KeyStatus::Valid,
            created: 1,
            expires: None,
        })
        .unwrap();
        k.add_key(GpgKey {
            id: "2".into(),
            fingerprint: "DEF".into(),
            name: "Revoked".into(),
            email: "revoked@sigmaos.org".into(),
            status: KeyStatus::Revoked,
            created: 1,
            expires: None,
        })
        .unwrap();
        assert_eq!(k.list_valid_keys().count(), 1);
        assert_eq!(k.list_revoked_keys().count(), 1);
    }

    #[test]
    fn test_persistence() {
        let mut k = Keyring::new();
        k.add_key(GpgKey {
            id: "1".into(),
            fingerprint: "ABC".into(),
            name: "Test".into(),
            email: "test@sigmaos.org".into(),
            status: KeyStatus::Valid,
            created: 1,
            expires: None,
        })
        .unwrap();
        let path = PathBuf::from("/tmp/test-keyring.json");
        k.save_to(&path).unwrap();
        let k2 = Keyring::load_from(&path).unwrap();
        assert_eq!(k2.key_count(), 1);
        std::fs::remove_file(path).ok();
    }
}
