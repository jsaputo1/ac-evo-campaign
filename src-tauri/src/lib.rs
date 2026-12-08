mod ace;
mod ace_content;
mod catalog;
mod commands;
mod db;
mod gameui;
mod gamemode;
mod models;

use db::{open_db, DbState};
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let conn = open_db().expect("failed to open SQLite database");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(DbState {
            conn: Mutex::new(conn),
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_cars,
            commands::list_tracks,
            commands::list_campaigns,
            commands::get_campaign,
            commands::create_campaign,
            commands::update_campaign,
            commands::set_campaign_favourite,
            commands::start_campaign,
            commands::end_campaign,
            commands::delete_campaign,
            commands::list_rounds,
            commands::get_round_detail,
            commands::randomize_rounds,
            commands::save_manual_result,
            commands::force_unlock_round,
            commands::set_round_unlock,
            commands::load_race,
            commands::launch_game,
            commands::import_ace_results,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
