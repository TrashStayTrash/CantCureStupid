// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod api;
mod business;
mod commands;
mod db;
mod domain;
mod enums;
mod error;
mod helpers;
mod models;
mod parsers;
mod schema;
mod state;
mod stats;
mod sync;
mod updater;
pub use state::AppState;
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .manage(updater::pending_update::PendingUpdate::default())
        .setup(|app| state::setup(app))
        .invoke_handler(tauri::generate_handler![
            // sqlite-forge:begin
            commands::generated::game_history::game_history_get,
            commands::generated::game_history::game_history_list,
            commands::generated::game_history::game_history_get_dto,
            commands::generated::game_history::game_history_list_dtos,
            commands::generated::game_history::game_history_search,
            commands::generated::game_history::game_history_create,
            commands::generated::game_history::game_history_update,
            commands::generated::game_history::game_history_delete,
            commands::generated::game_history::game_history_get_by_game_type_and_game_id,
            commands::generated::game_type_stats::game_type_stats_get,
            commands::generated::game_type_stats::game_type_stats_list,
            commands::generated::game_type_stats::game_type_stats_get_dto,
            commands::generated::game_type_stats::game_type_stats_list_dtos,
            commands::generated::game_type_stats::game_type_stats_search,
            commands::generated::game_type_stats::game_type_stats_create,
            commands::generated::game_type_stats::game_type_stats_update,
            commands::generated::game_type_stats::game_type_stats_delete,
            commands::generated::settings::settings_get,
            commands::generated::settings::settings_list,
            commands::generated::settings::settings_get_dto,
            commands::generated::settings::settings_list_dtos,
            commands::generated::settings::settings_search,
            commands::generated::settings::settings_create,
            commands::generated::settings::settings_update,
            commands::generated::settings::settings_delete,
            // sqlite-forge:end
            api::chess_api::fetch_player_stats,
            sync::settings_store::save_username,
            sync::game_sync::sync_player_games,
            sync::opening_refresh::refresh_undefined_openings,
            sync::color_stats::fetch_color_stats,
            sync::daily_results::fetch_daily_results,
            sync::preferred_opening::fetch_preferred_opening,
            stats::opening_counts::fetch_opening_counts,
            stats::period_games::fetch_period_games,
            updater::check_update::check_for_update,
            updater::download_update::download_update,
            updater::cancel_update_download::cancel_update_download,
            updater::install_update::install_update_and_restart
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
