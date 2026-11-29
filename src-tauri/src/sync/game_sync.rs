use tauri::State;

use crate::AppState;
use crate::api::chess_api::{build_client, fetch_player_games};
use crate::error::AppError;
use crate::helpers::date_helpers::{
    civil_date_from_unix_seconds, current_unix_seconds, day_text_from_unix_seconds, months_between,
    year_month_from_text,
};
use crate::parsers::games::ParsedGame;
use crate::sync::game_store::{average_accuracy, insert_new_games};
use crate::sync::game_type_stats_store::refresh_game_type_stats;
use crate::sync::settings_store::{SyncedTotals, lock_database, read_settings, save_synced_totals};
use crate::sync::unknown_openings_log::log_unknown_openings;

/// Fetches the games of the main user and saves the new ones in the table of their game type.
/// First time: every month since the subscription (`sub_date`); then: since the month of `last_fetch`.
/// With `full_history`, every month since `sub_date` is fetched again: saved games get their accuracy refreshed.
/// Returns how many new games were saved.
#[tauri::command]
pub async fn sync_player_games(
    full_history: Option<bool>,
    state: State<'_, AppState>,
) -> Result<u32, AppError> {
    let (username, first_month) = {
        let connection = lock_database(&state)?;
        let settings = read_settings(&connection)?;
        let use_sub_date = full_history.unwrap_or(false) || settings.last_fetch.is_empty();
        let first_fetch_text = if use_sub_date {
            &settings.sub_date
        } else {
            &settings.last_fetch
        };
        let first_month = year_month_from_text(first_fetch_text)
            .ok_or_else(|| AppError::Validation("subscription date not known yet".into()))?;
        (settings.username, first_month)
    };

    let now_unix_seconds = current_unix_seconds();
    let (current_year, current_month, _) = civil_date_from_unix_seconds(now_unix_seconds);

    let client = build_client()?;
    let mut fetched_games: Vec<ParsedGame> = Vec::new();
    for (year, month) in months_between(first_month, (current_year, current_month)) {
        fetched_games.extend(fetch_player_games(&client, &username, year, month).await?);
    }

    log_unknown_openings(&state.data_dir, &fetched_games)?;

    let mut connection = lock_database(&state)?;
    let inserted = insert_new_games(&mut connection, &fetched_games)?;
    let totals = SyncedTotals {
        new_white_wins: inserted.white_wins,
        new_black_wins: inserted.black_wins,
        white_accuracy: average_accuracy(&connection, true)?,
        black_accuracy: average_accuracy(&connection, false)?,
        fetch_day: day_text_from_unix_seconds(now_unix_seconds),
    };
    save_synced_totals(&mut connection, &totals)?;
    refresh_game_type_stats(&mut connection)?;
    Ok(inserted.total)
}
