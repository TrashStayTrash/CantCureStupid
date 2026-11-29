use rusqlite::{Connection, params};

use crate::db::with_transaction;
use crate::domain::Opening;
use crate::error::AppError;
use crate::helpers::date_helpers::year_month_from_text;
use crate::parsers::games::ParsedGame;

/// Every (year, month) holding at least one saved game whose opening is still `Undefined`, oldest first.
pub fn months_with_undefined_openings(connection: &Connection) -> Result<Vec<(i32, u32)>, AppError> {
    let mut statement = connection.prepare(
        r#"SELECT DISTINCT substr("date", 1, 7) FROM "game_history"
           WHERE "deleted_at" IS NULL AND "opening" = ?1
           ORDER BY 1"#,
    )?;
    let month_texts = statement.query_map(params![Opening::Undefined.value()], |row| row.get::<_, String>(0))?;
    let mut months = Vec::new();
    for month_text in month_texts {
        if let Some(year_month) = year_month_from_text(&month_text?) {
            months.push(year_month);
        }
    }
    Ok(months)
}

/// Gives their opening to the saved games still `Undefined` that the fetched games now identify.
/// A fetched game whose opening is still `Undefined` is skipped. Returns how many saved games were updated.
pub fn apply_found_openings(connection: &mut Connection, fetched_games: &[ParsedGame]) -> Result<u32, AppError> {
    with_transaction(connection, |transaction| {
        let mut updated_games = 0;
        for game in fetched_games.iter().filter(|game| game.opening != Opening::Undefined) {
            let changed_rows = transaction.execute(
                r#"UPDATE "game_history" SET "opening" = ?1, "updated_at" = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                   WHERE "game_type" = ?2 AND "game_id" = ?3 AND "opening" = ?4"#,
                params![game.opening.value(), game.game_type.value(), game.game_id, Opening::Undefined.value()],
            )?;
            updated_games += changed_rows as u32;
        }
        Ok(updated_games)
    })
}
