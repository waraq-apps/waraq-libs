//! Where the person's own API key lives: the Windows Credential Manager (protected by their Windows account),
//! never a file, never the repository, never a log. Tests and other platforms use the in-memory store.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::provider::{Key, Provider};

pub trait KeyStore: Send + Sync {
    fn load(&self, provider: Provider) -> Option<Key>;
    fn save(&self, provider: Provider, key: &Key) -> Result<(), String>;
    fn delete(&self, provider: Provider) -> Result<(), String>;
}

/// Keeps keys for this run only.
#[derive(Default)]
pub struct MemoryStore {
    keys: Mutex<HashMap<&'static str, Key>>,
}

impl MemoryStore {
    pub fn new() -> MemoryStore {
        MemoryStore::default()
    }
}

impl KeyStore for MemoryStore {
    fn load(&self, provider: Provider) -> Option<Key> {
        self.keys.lock().ok()?.get(provider.id()).cloned()
    }

    fn save(&self, provider: Provider, key: &Key) -> Result<(), String> {
        self.keys.lock().map_err(|_| "locked".to_string())?.insert(provider.id(), key.clone());
        Ok(())
    }

    fn delete(&self, provider: Provider) -> Result<(), String> {
        self.keys.lock().map_err(|_| "locked".to_string())?.remove(provider.id());
        Ok(())
    }
}

/// Windows Credential Manager, one entry per provider under the service name given by the app.
#[cfg(all(windows, feature = "keystore"))]
pub struct CredentialStore {
    service: String,
}

#[cfg(all(windows, feature = "keystore"))]
impl CredentialStore {
    pub fn new(app: &str) -> CredentialStore {
        CredentialStore { service: format!("Waraq AI - {app}") }
    }

    fn entry(&self, provider: Provider) -> Result<keyring::Entry, String> {
        keyring::Entry::new(&self.service, provider.id()).map_err(|e| e.to_string())
    }
}

#[cfg(all(windows, feature = "keystore"))]
impl KeyStore for CredentialStore {
    fn load(&self, provider: Provider) -> Option<Key> {
        let text = self.entry(provider).ok()?.get_password().ok()?;
        Key::new(&text)
    }

    fn save(&self, provider: Provider, key: &Key) -> Result<(), String> {
        self.entry(provider)?.set_password(key.expose()).map_err(|e| e.to_string())
    }

    fn delete(&self, provider: Provider) -> Result<(), String> {
        match self.entry(provider)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_kept_per_provider_and_can_be_removed() {
        let s = MemoryStore::new();
        assert!(s.load(Provider::Claude).is_none());
        s.save(Provider::Claude, &Key::new("sk-a").unwrap()).unwrap();
        s.save(Provider::Gemini, &Key::new("g-b").unwrap()).unwrap();
        assert_eq!(s.load(Provider::Claude).unwrap().expose(), "sk-a");
        assert_eq!(s.load(Provider::Gemini).unwrap().expose(), "g-b");
        assert!(s.load(Provider::ChatGpt).is_none());
        s.delete(Provider::Claude).unwrap();
        assert!(s.load(Provider::Claude).is_none());
    }

    /// The crate has no way to put a key in a file: no file access anywhere in its source.
    #[test]
    fn no_source_file_touches_the_file_system() {
        let fs = ["std", "::fs"].concat();
        let open = ["File", "::create"].concat();
        for (name, text) in [
            ("sse", include_str!("sse.rs")),
            ("provider", include_str!("provider.rs")),
            ("transport", include_str!("transport.rs")),
            ("chat", include_str!("chat.rs")),
            ("host", include_str!("host.rs")),
        ] {
            assert!(!text.contains(&fs) && !text.contains(&open), "{name} touches files");
        }
    }
}
