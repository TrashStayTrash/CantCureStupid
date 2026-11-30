use serde::Serialize;
use tauri::State;

use crate::AppState;
use crate::domain::GameType;
use crate::error::AppError;
use crate::sync::game_store::game_type_values_sql;
use crate::sync::settings_store::lock_database;

/// Name of the entry that covers every game type.
const ALL_GAME_TYPES: &str = "All";

/// Wins and losses of one day. Mirrors `DailyResult` in `src/types/chess.ts`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyResult {
    /// `YYYY-MM-DD`.
    pub date: String,
    pub wins: i64,
    pub losses: i64,
}

/// Saved game types of a game type name (`Rapid`...) or of every game type (`All`). `Challenge` has none.
pub fn saved_game_types_of_name(game_type_name: &str) -> Result<Vec<GameType>, AppError> {
    if game_type_name == ALL_GAME_TYPES {
        return Ok(GameType::SAVED.to_vec());
    }
    GameType::ALL
        .iter()
        .find(|game_type| game_type.name() == game_type_name)
        .map(|game_type| {
            Some(*game_type)
                .filter(|game_type| game_type.is_saved())
                .into_iter()
                .collect()
        })
        .ok_or_else(|| AppError::Validation(format!("unknown game type: {game_type_name}")))
}

/// Wins and losses of every day with at least one saved game of the game type (or `All`), oldest day first.
#[tauri::command]
pub fn fetch_daily_results(
    game_type: String,
    state: State<'_, AppState>,
) -> Result<Vec<DailyResult>, AppError> {
    let game_types = saved_game_types_of_name(&game_type)?;
    if game_types.is_empty() {
        return Ok(Vec::new());
    }

    let connection = lock_database(&state)?;
    let mut statement = connection.prepare(&format!(
        r#"SELECT "date", COALESCE(SUM("win"), 0), COUNT(*) - COALESCE(SUM("win"), 0)
           FROM "game_history" WHERE "deleted_at" IS NULL AND "game_type" IN ({})
           GROUP BY "date" ORDER BY "date""#,
        game_type_values_sql(&game_types)
    ))?;
    let daily_results = statement
        .query_map([], |row| {
            Ok(DailyResult {
                date: row.get(0)?,
                wins: row.get(1)?,
                losses: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(daily_results)
}
