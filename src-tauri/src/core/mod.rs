//! Application Core (section 6, module 1).
//!
//! Owns top-level app state and the module registry. Other modules read
//! `AppState` (notably `simulation_mode`) rather than keeping their own
//! copy, so there is exactly one place that decides whether a real
//! vehicle-facing operation is allowed to run.

use crate::installation::WorkflowSession;
use crate::tool_integration::ssh_root::SshRootSession;
use std::sync::{Mutex, RwLock};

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
    pub ssh_root_tool_path: RwLock<Option<String>>,
    pub mgu_store_installer_path: RwLock<Option<String>>,
    /// One flash-guard session for the app's lifetime. A `Mutex` because
    /// `SshRootSession::flash` needs `&mut self` — this is a low-frequency,
    /// user-initiated operation, not a hot path, so a simple lock is fine.
    pub ssh_root_session: Mutex<SshRootSession>,
    /// The single guided-workflow session for the app's lifetime (section
    /// 5 / section 6 module 8). Reset explicitly on a new vehicle scan or
    /// after a failure — never silently restarted mid-flow.
    pub workflow_session: Mutex<WorkflowSession>,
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
            ssh_root_tool_path: RwLock::new(None),
            mgu_store_installer_path: RwLock::new(None),
            ssh_root_session: Mutex::new(SshRootSession::default()),
            workflow_session: Mutex::new(WorkflowSession::default()),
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
