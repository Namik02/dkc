//! Tauri IPC command surface — the only functions the frontend can call.
//! Every command checks simulation mode before doing anything that would
//! otherwise touch a real vehicle.

use crate::backup::{self, ArtefactStatus, BackupArtefactKind, BackupManifest};
use crate::compatibility::{self, BmwArchitecture, CompatibilityResult, CompatibilityStatus};
use crate::connection::{self, ConnectionMethod, ConnectionStatus};
use crate::core::AppState;
use crate::installation::Stage;
use crate::ssh_manager::{self, KeyStatus, OsKeyringStore};
use crate::tool_integration::esys::{self, EsysDetectionResult};
use crate::tool_integration::mgu_store::{self, MguStoreDetectionResult, MguStorePrecondition};
use crate::tool_integration::ssh_root::{self, SshRootDetectionResult, SshRootExecutionResult};
use crate::tool_integration::ToolExecutionResult;
use crate::vehicle_detection::{bmw::BmwScanner, bmw_reference, ScanResult, VehicleScanner};
use serde::Serialize;
use std::path::PathBuf;
use std::time::Duration;
use tauri::State;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsDto {
    pub simulation_mode: bool,
    pub testing_mode: bool,
    pub testing_target_ip: Option<String>,
    pub esys_install_path: Option<String>,
    pub ssh_root_tool_path: Option<String>,
    pub mgu_store_installer_path: Option<String>,
}

#[tauri::command]
pub fn get_app_settings(state: State<AppState>) -> AppSettingsDto {
    AppSettingsDto {
        simulation_mode: state.is_simulation(),
        testing_mode: state.is_testing_mode(),
        testing_target_ip: state.testing_target_ip.read().unwrap().clone(),
        esys_install_path: state.esys_install_path.read().unwrap().clone(),
        ssh_root_tool_path: state.ssh_root_tool_path.read().unwrap().clone(),
        mgu_store_installer_path: state.mgu_store_installer_path.read().unwrap().clone(),
    }
}

#[tauri::command]
pub fn set_simulation_mode(state: State<AppState>, enabled: bool) {
    *state.simulation_mode.write().unwrap() = enabled;
    if enabled {
        // Mutually exclusive with Testing Mode (see `testing` module
        // docs) — Simulation Mode's canned data would just mask whatever
        // Testing Mode is trying to exercise for real.
        *state.testing_mode.write().unwrap() = false;
    }
    tracing::info!(enabled, "simulation mode changed");
}

/// Testing Mode (Phase 8) — see `testing` module docs. Turning this on
/// turns Simulation Mode off, for the same reason the reverse holds in
/// `set_simulation_mode`.
#[tauri::command]
pub fn set_testing_mode(state: State<AppState>, enabled: bool) {
    *state.testing_mode.write().unwrap() = enabled;
    if enabled {
        *state.simulation_mode.write().unwrap() = false;
    }
    tracing::info!(enabled, "testing mode changed");
}

#[tauri::command]
pub fn set_testing_target_ip(state: State<AppState>, ip: Option<String>) {
    *state.testing_target_ip.write().unwrap() = ip;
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
    if let Some(target) = state.testing_target() {
        return connection::bmw::detect_test_target(
            &target,
            connection::doip::DOIP_PORT,
            Duration::from_millis(1500),
        );
    }
    let detector = connection::bmw::EnetConnection;
    detector.detect(state.is_simulation())
}

#[tauri::command]
pub fn bmw_scan_vehicle(state: State<AppState>) -> ScanResult {
    if let Some(target) = state.testing_target() {
        let status = connection::bmw::detect_test_target(
            &target,
            connection::doip::DOIP_PORT,
            Duration::from_millis(1500),
        );
        return BmwScanner::identity_from_connection(status);
    }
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

// --- SSH Root (idrive7-8-ssh-root wrapper, section 4.5) ---

#[tauri::command]
pub fn set_ssh_root_tool_path(state: State<AppState>, path: Option<String>) {
    *state.ssh_root_tool_path.write().unwrap() = path;
}

#[tauri::command]
pub fn ssh_root_detect(state: State<AppState>) -> SshRootDetectionResult {
    let path = state.ssh_root_tool_path.read().unwrap().clone();
    ssh_root::detect(path.as_deref())
}

fn refuse_in_simulation(state: &State<AppState>) -> Result<(), String> {
    if state.is_simulation() {
        return Err("Simulation Mode is on — turn it off to run a real SSH-root operation.".into());
    }
    Ok(())
}

/// Read-only. Raw tool output is returned as-is and NOT parsed for
/// structured fields (e.g. infotainment architecture) — the upstream
/// README doesn't document a stable format to parse. The user reads it
/// and confirms the architecture themselves via `bmw_check_compatibility`.
#[tauri::command]
pub fn ssh_root_status(state: State<AppState>) -> Result<SshRootExecutionResult, String> {
    refuse_in_simulation(&state)?;
    let path = state.ssh_root_tool_path.read().unwrap().clone();
    let detected = ssh_root::detect(path.as_deref());
    ssh_root::execute(&detected, ssh_root::SshRootCommand::Status).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn ssh_root_enable(state: State<AppState>) -> Result<SshRootExecutionResult, String> {
    refuse_in_simulation(&state)?;
    let path = state.ssh_root_tool_path.read().unwrap().clone();
    let detected = ssh_root::detect(path.as_deref());
    ssh_root::execute(&detected, ssh_root::SshRootCommand::Enable).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn ssh_root_persist(state: State<AppState>) -> Result<SshRootExecutionResult, String> {
    refuse_in_simulation(&state)?;
    let path = state.ssh_root_tool_path.read().unwrap().clone();
    let detected = ssh_root::detect(path.as_deref());
    ssh_root::execute(&detected, ssh_root::SshRootCommand::Persist).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn ssh_root_close(state: State<AppState>) -> Result<SshRootExecutionResult, String> {
    refuse_in_simulation(&state)?;
    let path = state.ssh_root_tool_path.read().unwrap().clone();
    let detected = ssh_root::detect(path.as_deref());
    ssh_root::execute(&detected, ssh_root::SshRootCommand::Close).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn ssh_root_disable(state: State<AppState>) -> Result<SshRootExecutionResult, String> {
    refuse_in_simulation(&state)?;
    let path = state.ssh_root_tool_path.read().unwrap().clone();
    let detected = ssh_root::detect(path.as_deref());
    ssh_root::execute(&detected, ssh_root::SshRootCommand::Disable).map_err(|e| e.to_string())
}

/// The one command that can reprogram the unit. Goes through
/// `SshRootSession::flash`'s guard (confirmed compatibility + verified
/// backup + not-already-attempted-this-session) before anything is
/// executed — this is enforced here, in addition to the UI disabling the
/// button, per section 4.5.
#[tauri::command]
pub fn ssh_root_flash(
    state: State<AppState>,
    vin: String,
    architecture: BmwArchitecture,
    compatibility_status: CompatibilityStatus,
    backup_verified: bool,
) -> Result<SshRootExecutionResult, String> {
    refuse_in_simulation(&state)?;
    let path = state.ssh_root_tool_path.read().unwrap().clone();
    let detected = ssh_root::detect(path.as_deref());
    let mut session = state.ssh_root_session.lock().unwrap();
    session
        .flash(
            &detected,
            &compatibility_status,
            backup_verified,
            vin,
            architecture,
        )
        .map_err(|e| e.to_string())
}

// --- SSH Manager (credential storage + connectivity, section 4.6) ---

#[tauri::command]
pub fn ssh_key_import(vin: String, key_path: String) -> Result<KeyStatus, String> {
    ssh_manager::import_key_from_file(&OsKeyringStore, &vin, std::path::Path::new(&key_path))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn ssh_key_status(vin: String) -> KeyStatus {
    ssh_manager::current_key_status(&OsKeyringStore, &vin)
}

#[tauri::command]
pub fn ssh_key_forget(vin: String) -> Result<(), String> {
    ssh_manager::forget_key(&OsKeyringStore, &vin).map_err(|e| e.to_string())
}

/// Plain TCP reachability check against the head unit's SSH port — not
/// an auth check. 1500ms timeout, matching the DoIP discovery timeout
/// used elsewhere for a "real but doesn't hang the UI" feel.
#[tauri::command]
pub fn ssh_validate_connectivity(target_ip: String, port: u16) -> Result<(), String> {
    ssh_manager::validate_connectivity(&target_ip, port, Duration::from_millis(1500))
        .map_err(|e| e.to_string())
}

// --- mgu-store (installer wrapper, section 4.7) ---

#[tauri::command]
pub fn set_mgu_store_installer_path(state: State<AppState>, path: Option<String>) {
    *state.mgu_store_installer_path.write().unwrap() = path;
}

#[tauri::command]
pub fn mgu_store_detect(state: State<AppState>) -> MguStoreDetectionResult {
    let path = state.mgu_store_installer_path.read().unwrap().clone();
    mgu_store::detect(path.as_deref())
}

/// Real as of Phase 5: confirmed compatibility, a provisioned SSH key
/// for this VIN, and a live TCP reachability check against the head
/// unit — checked in that order.
#[tauri::command]
pub fn mgu_store_check_preconditions(
    vin: String,
    compatibility_status: CompatibilityStatus,
    head_unit_ip: String,
    head_unit_port: u16,
) -> MguStorePrecondition {
    let key_status = ssh_manager::current_key_status(&OsKeyringStore, &vin);
    mgu_store::check_preconditions(
        &compatibility_status,
        &key_status,
        &head_unit_ip,
        head_unit_port,
    )
}

/// Runs the real mgu-store installer. Re-checks preconditions itself
/// (not trusted from stale frontend state) before writing the stored key
/// to a short-lived temp file and invoking the installer; the temp file
/// is always deleted afterwards regardless of outcome.
#[tauri::command]
pub fn mgu_store_install(
    state: State<AppState>,
    vin: String,
    compatibility_status: CompatibilityStatus,
    head_unit_ip: String,
    head_unit_port: u16,
) -> Result<ToolExecutionResult, String> {
    refuse_in_simulation(&state)?;
    let path = state.mgu_store_installer_path.read().unwrap().clone();
    let detected = mgu_store::detect(path.as_deref());
    mgu_store::install(
        &detected,
        &OsKeyringStore,
        &vin,
        &compatibility_status,
        &head_unit_ip,
        head_unit_port,
    )
    .map_err(|e| e.to_string())
}

// --- Installation Manager (guided workflow, section 5 / 6-module-8) ---
//
// The state machine itself (`installation::WorkflowSession`) enforces
// "no skipping stages" and "no advancing past a failure" — these
// commands are a thin IPC surface over it, not a second copy of the
// rules.

#[tauri::command]
pub fn workflow_current_stage(state: State<AppState>) -> Stage {
    state.workflow_session.lock().unwrap().current_stage()
}

#[tauri::command]
pub fn workflow_is_failed(state: State<AppState>) -> bool {
    state.workflow_session.lock().unwrap().is_failed()
}

/// Advances to the next stage. Each stage's *real* completion condition
/// (a verified backup, a successful flash, a successful install, etc.)
/// is checked by the calling UI before this is invoked — this command
/// only enforces that the advance itself is in-order and not past a
/// failure, via the same `WorkflowSession` guard every other caller
/// shares.
#[tauri::command]
pub fn workflow_advance(state: State<AppState>) -> Result<Stage, String> {
    let mut session = state.workflow_session.lock().unwrap();
    session
        .complete_current_and_advance()
        .map_err(|e| e.to_string())?;
    Ok(session.current_stage())
}

#[tauri::command]
pub fn workflow_mark_failed(state: State<AppState>) {
    state.workflow_session.lock().unwrap().mark_failed();
}

/// Starts a fresh guided session — used when a new vehicle is scanned,
/// or deliberately by the user after a failure (never automatically:
/// "never reflash as troubleshooting" means a failed session doesn't
/// quietly reset itself).
#[tauri::command]
pub fn workflow_reset(state: State<AppState>) -> Stage {
    let mut session = state.workflow_session.lock().unwrap();
    session.reset();
    session.current_stage()
}

// --- E-Sys restoration guard (section 4.3/4.4, Stage 5) ---

/// Real gating logic for the Restore Coding stage — requires a verified
/// backup, a matching VIN between that backup and the connected
/// vehicle, and explicit user confirmation before DyNamik will consider
/// a coding-restore step allowed to proceed. The actual write happens
/// inside E-Sys itself, performed by the customer — see
/// `tool_integration::esys::RESTORE_GUIDANCE`.
/// Static guidance text, kept in one place (`esys::RESTORE_GUIDANCE`) so
/// the frontend doesn't carry its own copy that can drift out of sync.
#[tauri::command]
pub fn esys_restore_guidance() -> &'static str {
    esys::RESTORE_GUIDANCE
}

#[tauri::command]
pub fn esys_guard_restore(
    backup_verified: bool,
    backup_vin: String,
    connected_vin: String,
    user_confirmed: bool,
) -> Result<(), String> {
    esys::guard_restore(backup_verified, &backup_vin, &connected_vin, user_confirmed)
        .map_err(|e| e.to_string())
}

// --- Testing Mode: simulated vehicle (Phase 8) ---
//
// See `testing` module docs for what Testing Mode is and, importantly,
// is not. These commands start/stop/query DyNamik's own local simulated
// vehicle; they do not touch `simulation_mode` or the real
// ssh_root/mgu_store subprocess-invocation commands at all.

#[tauri::command]
pub fn testing_start_sim_vehicle(
    state: State<AppState>,
    vin: Option<String>,
    ssh_port: Option<u16>,
    doip_port: Option<u16>,
) -> Result<crate::testing::sim_vehicle::SimVehicleStatus, String> {
    let mut slot = state.sim_vehicle.lock().unwrap();
    if slot.is_some() {
        return Err("The simulated vehicle is already running — stop it first.".to_string());
    }

    let mut config = crate::testing::sim_vehicle::SimVehicleConfig::default();
    if let Some(vin) = vin {
        config.vin = vin;
    }
    if let Some(ssh_port) = ssh_port {
        config.ssh_port = ssh_port;
    }
    if let Some(doip_port) = doip_port {
        config.doip_port = doip_port;
    }

    let handle = crate::testing::sim_vehicle::start(config).map_err(|e| e.to_string())?;
    let status = handle.status();
    *slot = Some(handle);
    tracing::info!("Testing Mode simulated vehicle started");
    Ok(status)
}

#[tauri::command]
pub fn testing_stop_sim_vehicle(
    state: State<AppState>,
) -> crate::testing::sim_vehicle::SimVehicleStatus {
    let mut slot = state.sim_vehicle.lock().unwrap();
    if let Some(handle) = slot.take() {
        handle.stop();
        tracing::info!("Testing Mode simulated vehicle stopped");
    }
    crate::testing::sim_vehicle::not_running_status()
}

#[tauri::command]
pub fn testing_sim_vehicle_status(
    state: State<AppState>,
) -> crate::testing::sim_vehicle::SimVehicleStatus {
    let slot = state.sim_vehicle.lock().unwrap();
    match slot.as_ref() {
        Some(handle) => handle.status(),
        None => crate::testing::sim_vehicle::not_running_status(),
    }
}

// --- Manual ENET cable diagnostic (Phase 8) ---
//
// For testing against a real BMW with a real ENET cable — unlike every
// other command in this file, this one deliberately ignores both
// Simulation Mode and Testing Mode and always runs the real adapter
// enumeration + DoIP broadcast, with much more verbose output than
// `bmw_detect_connection` returns, so the user can see exactly what
// happened when they plug the cable into their actual car.

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnetDiagnosticResult {
    /// Every network adapter found carrying a 169.254.x.x link-local
    /// address — not just the first one `bmw_detect_connection` would
    /// use, so a stray unrelated link-local adapter doesn't silently
    /// hide the real ENET one.
    pub link_local_adapters: Vec<String>,
    pub doip_request_sent: bool,
    /// Every well-formed Vehicle Announcement received within the
    /// timeout — normally zero or one, but shown as a list rather than
    /// just the first so a second/unexpected response is visible rather
    /// than silently discarded.
    pub announcements_received: Vec<connection::doip::VehicleAnnouncement>,
    pub error: Option<String>,
}

#[tauri::command]
pub fn enet_diagnostic_scan() -> EnetDiagnosticResult {
    let link_local_adapters = connection::find_link_local_adapters();
    // A longer timeout than production's 1.5s: this is a deliberate,
    // user-initiated diagnostic action (not part of an automatic scan
    // flow), so it's worth giving real automotive network hardware more
    // time to respond.
    match connection::doip::discover_vehicles("0.0.0.0", Duration::from_millis(3000)) {
        Ok(announcements) => EnetDiagnosticResult {
            link_local_adapters,
            doip_request_sent: true,
            announcements_received: announcements,
            error: None,
        },
        Err(e) => EnetDiagnosticResult {
            link_local_adapters,
            doip_request_sent: false,
            announcements_received: Vec::new(),
            error: Some(e.to_string()),
        },
    }
}
