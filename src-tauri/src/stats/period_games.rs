use serde::Serialize;
use tauri::State;

use crate::AppState;
use crate::domain::Opening;
use crate::error::AppError;
use crate::sync::daily_results::saved_game_types_of_name;
use crate::sync::game_store::game_type_values_sql;
use crate::sync::settings_store::lock_database;

/// One saved game of a chart bar. Mirrors `PeriodGame` in `src/types/chess.ts`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodGame {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// True when the main user played white.
    pub white: bool,
    pub win: bool,
    /// Slug of the opening (`Vienna-Game`); `None` while the opening is unknown.
    pub opening_slug: Option<String>,
}

/// Saved games of a game type (or `All`) played during a period: `period_key` is a day (`YYYY-MM-DD`),
/// a month (`YYYY-MM`) or a year (`YYYY`). Oldest first.
#[tauri::command]
pub fn fetch_period_games(
    game_type: String,
    period_key: String,
    state: State<'_, AppState>,
) -> Result<Vec<PeriodGame>, AppError> {
    if period_key.is_empty()
        || !period_key
            .chars()
            .all(|character| character.is_ascii_digit() || character == '-')
    {
        return Err(AppError::Validation(format!(
            "invalid period: {period_key}"
        )));
    }
    let game_types = saved_game_types_of_name(&game_type)?;
    if game_types.is_empty() {
        return Ok(Vec::new());
    }

    let connection = lock_database(&state)?;
    let mut statement = connection.prepare(&format!(
        r#"SELECT "date", "white", "win", "opening" FROM "game_history"
           WHERE "deleted_at" IS NULL AND "game_type" IN ({}) AND "date" LIKE ?1 || '%'
           ORDER BY "date", "id""#,
        game_type_values_sql(&game_types)
    ))?;
    let games = statement
        .query_map([&period_key], |row| {
            let opening =
                Opening::from_value(row.get(3)?).filter(|opening| *opening != Opening::Undefined);
            Ok(PeriodGame {
                date: row.get(0)?,
                white: row.get(1)?,
                win: row.get(2)?,
                opening_slug: opening.map(|opening| opening.slug().to_string()),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(games)
}
