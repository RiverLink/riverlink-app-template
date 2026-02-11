mod commands;
mod error;
mod license;
mod telemetry;

use commands::license::{
    cmd_check_license_exists, cmd_clear_license, cmd_issue_license_ticket, cmd_verify_license,
};
use commands::telemetry::{
    cmd_insert_dummy_telemetry, cmd_get_telemetry_opt_out, cmd_record_feature_event,
    cmd_record_solver_event, cmd_send_telemetry, cmd_set_telemetry_opt_out,
};

/// Tauri IPC コマンド: フロントエンドから invoke("greet", { name: "..." }) で呼び出し
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! This is My App desktop.", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            greet,
            cmd_verify_license,
            cmd_check_license_exists,
            cmd_clear_license,
            cmd_issue_license_ticket,
            cmd_send_telemetry,
            cmd_record_feature_event,
            cmd_record_solver_event,
            cmd_get_telemetry_opt_out,
            cmd_set_telemetry_opt_out,
            cmd_insert_dummy_telemetry,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
