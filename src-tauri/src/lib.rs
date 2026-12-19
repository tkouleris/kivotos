mod commands;
mod db;
mod error;
mod gamepad;
mod media;
mod models;
mod paths;

use commands::{games, groups, launcher};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            let conn = db::open(&paths::db_path())?;
            app.manage(db::Db::new(conn));
            app.manage(launcher::Running::default());
            app.manage(gamepad::Connected::default());
            gamepad::spawn(app.handle().clone());
            // Let the webview load copied images, and nothing else from disk.
            let media = paths::media_dir();
            std::fs::create_dir_all(&media)?;
            app.asset_protocol_scope().allow_directory(&media, true)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            groups::list_groups,
            groups::create_group,
            groups::update_group,
            groups::delete_group,
            groups::reorder_groups,
            games::list_games,
            games::search_games,
            games::create_game,
            games::update_game,
            games::delete_game,
            games::open_manual,
            launcher::launch_game,
            launcher::name_from_filename,
            gamepad::gamepad_count,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
