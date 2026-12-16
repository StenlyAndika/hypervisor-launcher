// Library entry point; the binary just calls run().
mod commands;
mod config;
mod icon;
mod kvc;

use std::sync::Mutex;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let cfg = config::Config::load();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            cfg: Mutex::new(cfg),
            busy: Mutex::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_apps,
            commands::running_states,
            commands::system_state,
            commands::get_settings,
            commands::save_settings,
            commands::save_app,
            commands::delete_app,
            commands::restore_dse,
            commands::launch_app,
            commands::stop_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Hypervisor Launcher");
}
