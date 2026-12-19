mod commands;
mod db;
mod error;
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
            launcher::launch_game,
            launcher::name_from_filename,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
