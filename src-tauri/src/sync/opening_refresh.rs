use tauri::State;

use crate::AppState;
use crate::api::chess_api::{build_client, fetch_player_games};
use crate::error::AppError;
use crate::helpers::date_helpers::months_between;
use crate::parsers::games::ParsedGame;
use crate::sync::missing_eco_report::report_games_without_eco;
use crate::sync::opening_store::{apply_found_openings, months_with_undefined_openings};
use crate::sync::settings_store::{lock_database, read_settings};
use crate::sync::unknown_openings_log::log_unknown_openings;

/// Fetches again every month from the oldest to the newest one holding a saved game with an `Undefined` opening (0)
/// and gives those games their opening.
/// Games whose opening Chess.com or the `Opening` enum still does not know stay at 0.
/// Returns how many games received an opening.
#[tauri::command]
pub async fn refresh_undefined_openings(state: State<'_, AppState>) -> Result<u32, AppError> {
    let (username, months_with_undefined) = {
        let connection = lock_database(&state)?;
        (
            read_settings(&connection)?.username,
            months_with_undefined_openings(&connection)?,
        )
    };
    let (Some(&oldest_month), Some(&newest_month)) =
        (months_with_undefined.first(), months_with_undefined.last())
    else {
        return Ok(0);
    };

    let client = build_client()?;
    let mut fetched_games: Vec<ParsedGame> = Vec::new();
    for (year, month) in months_between(oldest_month, newest_month) {
        fetched_games.extend(fetch_player_games(&client, &username, year, month).await?);
    }

    log_unknown_openings(&state.data_dir, &fetched_games)?;
    report_games_without_eco(&fetched_games);

    let mut connection = lock_database(&state)?;
    apply_found_openings(&mut connection, &fetched_games)
}
