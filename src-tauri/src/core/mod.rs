//! Application Core (section 6, module 1).
//!
//! Owns top-level app state and the module registry. Other modules read
//! `AppState` (notably `simulation_mode`) rather than keeping their own
//! copy, so there is exactly one place that decides whether a real
//! vehicle-facing operation is allowed to run.

use std::sync::RwLock;

/// The OS application-data root DyNamik writes logs, backups and other
/// local state under. Minimal stand-in for a full `dirs`-crate
/// dependency — revisit if more OS-path logic is needed later.
pub fn app_data_dir() -> std::path::PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        std::path::PathBuf::from(appdata)
    } else {
        std::env::temp_dir()
    }
}

pub struct AppState {
    pub simulation_mode: RwLock<bool>,
    pub esys_install_path: RwLock<Option<String>>,
}

impl AppState {
    pub fn new() -> Self {
        // Ships with simulation mode ON. This is a deliberate default per
        // section 10 — the app must be safe to launch with no vehicle
        // connected, and must not default into a state that is willing to
        // run real hardware operations.
        Self {
            simulation_mode: RwLock::new(true),
            esys_install_path: RwLock::new(None),
        }
    }

    pub fn is_simulation(&self) -> bool {
        *self.simulation_mode.read().expect("state lock poisoned")
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
