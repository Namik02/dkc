// DyNamik desktop backend entry point.
//
// Wires up the module skeleton, logging, and the Tauri command surface.
// See docs/PROJECT_STATUS.md for exactly what each module does and does
// not do yet.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod commands;
mod compatibility;
mod connection;
mod core;
mod db;
mod installation;
mod logging;
mod ssh_manager;
mod testing;
mod tool_integration;
mod update_manager;
mod vehicle_detection;

fn main() {
    let _log_guard = logging::init();
    tracing::info!("DyNamik starting");

    let app_state = core::AppState::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::get_app_settings,
            commands::set_simulation_mode,
            commands::bmw_check_compatibility,
            commands::bmw_detect_connection,
            commands::bmw_scan_vehicle,
            commands::bmw_model_reference,
            commands::set_esys_install_path,
            commands::esys_detect,
            commands::esys_launch,
            commands::backup_register_artefact,
            commands::backup_get_manifest,
            commands::backup_get_summary,
            commands::set_ssh_root_tool_path,
            commands::ssh_root_detect,
            commands::ssh_root_status,
            commands::ssh_root_enable,
            commands::ssh_root_persist,
            commands::ssh_root_close,
            commands::ssh_root_disable,
            commands::ssh_root_flash,
            commands::ssh_key_import,
            commands::ssh_key_status,
            commands::ssh_key_forget,
            commands::ssh_validate_connectivity,
            commands::set_mgu_store_installer_path,
            commands::mgu_store_detect,
            commands::mgu_store_check_preconditions,
            commands::mgu_store_install,
            commands::workflow_current_stage,
            commands::workflow_is_failed,
            commands::workflow_advance,
            commands::workflow_mark_failed,
            commands::workflow_reset,
            commands::esys_guard_restore,
            commands::esys_restore_guidance,
            commands::set_testing_mode,
            commands::set_testing_target_ip,
            commands::testing_start_sim_vehicle,
            commands::testing_stop_sim_vehicle,
            commands::testing_sim_vehicle_status,
            commands::enet_diagnostic_scan,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DyNamik");
}
