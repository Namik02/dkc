// DyNamik desktop backend entry point.
//
// Phase 1 scope: wires up the module skeleton, logging, and the Tauri
// command surface needed for the current (placeholder-heavy) frontend.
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
mod tool_integration;
mod update_manager;
mod vehicle_detection;

fn main() {
    let _log_guard = logging::init();
    tracing::info!("DyNamik starting");

    let app_state = core::AppState::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::get_app_settings,
            commands::set_simulation_mode,
            commands::bmw_check_compatibility,
            commands::bmw_detect_connection,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DyNamik");
}
