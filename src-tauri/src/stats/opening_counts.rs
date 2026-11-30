use std::collections::HashMap;

use serde::Serialize;
use tauri::State;

use crate::AppState;
use crate::domain::Opening;
use crate::error::AppError;
use crate::sync::settings_store::lock_database;

/// An opening, how many saved games used it and how many of them were won or lost. Mirrors `OpeningCount` in `src/types/chess.ts`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningCount {
    /// Slug of the opening (`Vienna-Game`).
    pub slug: String,
    pub games: i64,
    pub wins: i64,
    /// Games not won (losses and draws), like the daily results.
    pub losses: i64,
}

/// Every known opening with the number of saved games that used it (0 when never played), every game type together.
#[tauri::command]
pub fn fetch_opening_counts(state: State<'_, AppState>) -> Result<Vec<OpeningCount>, AppError> {
    let connection = lock_database(&state)?;
    let mut statement = connection.prepare(
        r#"SELECT "opening", COUNT(*), COALESCE(SUM("win"), 0) FROM "game_history"
           WHERE "deleted_at" IS NULL GROUP BY "opening""#,
    )?;
    let games_by_opening_value: HashMap<i64, (i64, i64)> = statement
        .query_map([], |row| Ok((row.get(0)?, (row.get(1)?, row.get(2)?))))?
        .collect::<Result<_, _>>()?;
    Ok(Opening::ALL
        .iter()
        .filter(|opening| **opening != Opening::Undefined)
        .map(|opening| {
            let (games, wins) = games_by_opening_value
                .get(&opening.value())
                .copied()
                .unwrap_or((0, 0));
            OpeningCount {
                slug: opening.slug().to_string(),
                games,
                wins,
                losses: games - wins,
            }
        })
        .collect())
}
