//! Update Manager (section 6, module 10).
//!
//! No implementation in Phase 1 — section 3's Settings page lists
//! "Software updates architecture" as a placeholder, and this module
//! reflects that literally: it's here so other modules and the Settings
//! page have something real to reference, but it does nothing yet.

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateCheckResult {
    pub checked: bool,
    pub message: String,
}

pub fn check_for_updates() -> UpdateCheckResult {
    UpdateCheckResult {
        checked: false,
        message: "Update architecture is not implemented yet".into(),
    }
}
