//! Tauri IPC command surface — the only functions the frontend can call.
//! Every command checks simulation mode before doing anything that would
//! otherwise touch a real vehicle.

use crate::backup::{self, ArtefactStatus, BackupArtefactKind, BackupManifest};
use crate::compatibility::{self, CompatibilityResult};
use crate::connection::{self, ConnectionMethod, ConnectionStatus};
use crate::core::AppState;
use crate::tool_integration::esys::{self, EsysDetectionResult};
use crate::vehicle_detection::{bmw::BmwScanner, bmw_reference, ScanResult, VehicleScanner};
use serde::Serialize;
use std::path::PathBuf;
use tauri::State;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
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

#[tauri::command]
pub fn bmw_scan_vehicle(state: State<AppState>) -> ScanResult {
    let scanner = BmwScanner;
    scanner.scan(state.is_simulation())
}

#[tauri::command]
pub fn bmw_model_reference() -> Vec<bmw_reference::ModelReferenceEntry> {
    bmw_reference::bmw_model_reference()
}

#[tauri::command]
pub fn set_esys_install_path(state: State<AppState>, path: Option<String>) {
    *state.esys_install_path.write().unwrap() = path;
}

#[tauri::command]
pub fn esys_detect(state: State<AppState>) -> EsysDetectionResult {
    let path = state.esys_install_path.read().unwrap().clone();
    esys::detect(path.as_deref())
}

#[tauri::command]
pub fn esys_launch(state: State<AppState>) -> Result<(), String> {
    if state.is_simulation() {
        return Err("Simulation Mode is on — turn it off to launch a real E-Sys instance.".into());
    }
    let path = state.esys_install_path.read().unwrap().clone();
    esys::launch(path.as_deref())
        .map(|_child| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn backup_register_artefact(
    vin: String,
    kind: BackupArtefactKind,
    source_path: String,
) -> Result<ArtefactStatus, String> {
    backup::register_artefact(&vin, kind, &PathBuf::from(source_path)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn backup_get_manifest(vin: String) -> BackupManifest {
    backup::load_manifest(&vin)
}

#[tauri::command]
pub fn backup_get_summary(vin: String) -> String {
    backup::generate_summary(&backup::load_manifest(&vin))
}
