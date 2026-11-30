use std::collections::HashMap;

use serde::Serialize;
use tauri::State;

use crate::AppState;
use crate::domain::Opening;
use crate::error::AppError;
use crate::sync::settings_store::lock_database;

/// An opening and how many saved games used it. Mirrors `OpeningCount` in `src/types/chess.ts`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningCount {
    /// Slug of the opening (`Vienna-Game`).
    pub slug: String,
    pub games: i64,
}

/// Every known opening with the number of saved games that used it (0 when never played), every game type together.
#[tauri::command]
pub fn fetch_opening_counts(state: State<'_, AppState>) -> Result<Vec<OpeningCount>, AppError> {
    let connection = lock_database(&state)?;
    let mut statement = connection.prepare(
        r#"SELECT "opening", COUNT(*) FROM "game_history"
           WHERE "deleted_at" IS NULL GROUP BY "opening""#,
    )?;
    let games_by_opening_value: HashMap<i64, i64> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok(Opening::ALL
        .iter()
        .filter(|opening| **opening != Opening::Undefined)
        .map(|opening| OpeningCount {
            slug: opening.slug().to_string(),
            games: games_by_opening_value
                .get(&opening.value())
                .copied()
                .unwrap_or(0),
        })
        .collect())
}
