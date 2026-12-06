//! SSH Manager (section 6, module 7 / section 4.6).
//!
//! Requirements from section 4.6: never display private key contents in
//! the normal interface, never upload keys externally, never include
//! keys in diagnostic logs, store credentials via Windows security
//! facilities. None of the actual key generation/import/storage logic is
//! implemented yet (Phase 4) — this module currently only defines the
//! interface and the redaction helper the logging module uses.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KeyStatus {
    NotProvisioned,
    Provisioned { fingerprint: String },
}

#[derive(Debug, thiserror::Error)]
pub enum SshManagerError {
    #[error("not implemented yet (Phase 4)")]
    NotImplemented,
}

/// PLACEHOLDER — Phase 4. Real implementation stores the key via the
/// Windows Credential Manager (e.g. through the `keyring` crate) rather
/// than a plain file on disk, per section 4.6.
pub fn current_key_status() -> KeyStatus {
    KeyStatus::NotProvisioned
}

pub fn validate_connectivity(_target_ip: &str) -> Result<(), SshManagerError> {
    Err(SshManagerError::NotImplemented)
}

/// Returns true if a path looks like it points at private key material,
/// so the logging module can redact it before writing anything to disk.
/// Intentionally conservative (over-matches rather than under-matches).
pub fn looks_like_private_key_path(path: &str) -> bool {
    let lower = path.to_lowercase();
    lower.ends_with(".pem")
        || lower.ends_with(".ppk")
        || lower.contains("id_rsa")
        || lower.contains("private_key")
        || lower.contains("ssh_root_key")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_common_key_file_patterns() {
        assert!(looks_like_private_key_path(
            "data/enrollments/WBA123/id_rsa"
        ));
        assert!(looks_like_private_key_path("05_SSH_ROOT_KEY.pem"));
        assert!(looks_like_private_key_path("C:\\keys\\car.ppk"));
        assert!(!looks_like_private_key_path("C:\\logs\\session.log"));
    }
}
