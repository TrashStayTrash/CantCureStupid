use rusqlite::OptionalExtension;
use serde::Serialize;
use tauri::State;

use crate::AppState;
use crate::domain::Opening;
use crate::error::AppError;
use crate::sync::settings_store::lock_database;

/// The most used opening and how many saved games used it. Mirrors `PreferredOpening` in `src/types/chess.ts`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreferredOpening {
    /// Slug of the opening (`Vienna-Game`).
    pub slug: String,
    pub games: i64,
}

/// The opening used in the most saved games, every game type together.
/// Games without a known opening (`Undefined`) are not counted. `None` while no game with an opening is saved.
#[tauri::command]
pub fn fetch_preferred_opening(
    state: State<'_, AppState>,
) -> Result<Option<PreferredOpening>, AppError> {
    let connection = lock_database(&state)?;
    let most_used_opening: Option<(i64, i64)> = connection
        .query_row(
            r#"SELECT "opening", COUNT(*) FROM "game_history"
               WHERE "deleted_at" IS NULL AND "opening" <> ?1
               GROUP BY "opening" ORDER BY COUNT(*) DESC LIMIT 1"#,
            [Opening::Undefined.value()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(most_used_opening.and_then(|(opening_value, games)| {
        Opening::from_value(opening_value).map(|opening| PreferredOpening {
            slug: opening.slug().to_string(),
            games,
        })
    }))
}
