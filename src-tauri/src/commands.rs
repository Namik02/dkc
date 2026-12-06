//! Tauri IPC command surface — the only functions the frontend can call.
//! Kept intentionally small in Phase 1: only what the current (mostly
//! placeholder) UI needs. Every command checks simulation mode before
//! doing anything that would otherwise touch a real vehicle.

use crate::compatibility::{self, CompatibilityResult};
use crate::connection::{self, ConnectionMethod, ConnectionStatus};
use crate::core::AppState;
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct AppSettingsDto {
    pub simulation_mode: bool,
    pub esys_install_path: Option<String>,
}

#[tauri::command]
pub fn get_app_settings(state: State<AppState>) -> AppSettingsDto {
    AppSettingsDto {
        simulation_mode: state.is_simulation(),
        esys_install_path: state.esys_install_path.read().unwrap().clone(),
    }
}

#[tauri::command]
pub fn set_simulation_mode(state: State<AppState>, enabled: bool) {
    *state.simulation_mode.write().unwrap() = enabled;
    tracing::info!(enabled, "simulation mode changed");
}

#[tauri::command]
pub fn bmw_check_compatibility(
    infotainment_generation: Option<String>,
    bdc_variant: Option<String>,
) -> CompatibilityResult {
    compatibility::check_bmw_compatibility(
        infotainment_generation.as_deref(),
        bdc_variant.as_deref(),
    )
}

#[tauri::command]
pub fn bmw_detect_connection(state: State<AppState>) -> ConnectionStatus {
    let detector = connection::bmw::EnetConnection;
    detector.detect(state.is_simulation())
}
