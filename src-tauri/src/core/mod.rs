//! Application Core (section 6, module 1).
//!
//! Owns top-level app state and the module registry. Other modules read
//! `AppState` (notably `simulation_mode`) rather than keeping their own
//! copy, so there is exactly one place that decides whether a real
//! vehicle-facing operation is allowed to run.

use crate::installation::WorkflowSession;
use crate::testing::sim_vehicle::SimVehicleHandle;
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
    /// Testing Mode (Phase 8) — distinct from `simulation_mode` above.
    /// See `testing` module docs. Mutually exclusive with
    /// `simulation_mode` in the UI; enforced in `commands::set_testing_mode`
    /// / `commands::set_simulation_mode`, not here, so this struct stays a
    /// plain state container.
    pub testing_mode: RwLock<bool>,
    pub testing_target_ip: RwLock<Option<String>>,
    /// The running simulated vehicle, if Testing Mode's simulator has
    /// been started. `None` when stopped or never started.
    pub sim_vehicle: Mutex<Option<SimVehicleHandle>>,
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
            testing_mode: RwLock::new(false),
            testing_target_ip: RwLock::new(None),
            sim_vehicle: Mutex::new(None),
        }
    }

    pub fn is_simulation(&self) -> bool {
        *self.simulation_mode.read().expect("state lock poisoned")
    }

    pub fn is_testing_mode(&self) -> bool {
        *self.testing_mode.read().expect("state lock poisoned")
    }

    /// The host Testing Mode's real detection calls should target, when
    /// Testing Mode is on. Defaults to "127.0.0.1" (the simulated
    /// vehicle's own default bind address) rather than requiring the
    /// user to type that in before Testing Mode does anything useful.
    pub fn testing_target(&self) -> Option<String> {
        if !self.is_testing_mode() {
            return None;
        }
        Some(
            self.testing_target_ip
                .read()
                .expect("state lock poisoned")
                .clone()
                .unwrap_or_else(|| "127.0.0.1".to_string()),
        )
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
