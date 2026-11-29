use rusqlite::{Connection, params};

use crate::db::with_transaction;
use crate::domain::GameType;
use crate::error::AppError;
use crate::parsers::games::ParsedGame;

/// Sync status `Local` of the generated `SyncStatus` enum.
const LOCAL_SYNC_STATUS: i64 = 1;

/// Games really saved by an insert (already known game ids are skipped).
#[derive(Debug, Default)]
pub struct InsertedGames {
    pub total: u32,
    pub white_wins: i64,
    pub black_wins: i64,
}

/// Saves the games in `game_history`. A game id already saved is not saved again.
pub fn insert_new_games(
    connection: &mut Connection,
    games: &[ParsedGame],
) -> Result<InsertedGames, AppError> {
    with_transaction(connection, |transaction| {
        let mut inserted = InsertedGames::default();
        for game in games {
            let changed_rows = transaction.execute(
                r#"INSERT OR IGNORE INTO "game_history" ("game_type", "white", "win", "accuracie", "date", "opening", "game_id", "sync_status")
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"#,
                params![
                    game.game_type.value(),
                    game.played_as_white,
                    game.won,
                    game.accuracy,
                    game.date,
                    game.opening,
                    game.game_id,
                    LOCAL_SYNC_STATUS
                ],
            )?;
            if changed_rows == 0 {
                refresh_accuracy(transaction, game)?;
                continue;
            }
            inserted.total += 1;
            if game.won && game.played_as_white {
                inserted.white_wins += 1;
            } else if game.won {
                inserted.black_wins += 1;
            }
        }
        Ok(inserted)
    })
}

/// A game already saved (possibly with accuracy 0 from an older fetch) gets the accuracy Chess.com gives for the user's color.
fn refresh_accuracy(connection: &Connection, game: &ParsedGame) -> Result<(), AppError> {
    if game.accuracy <= 0.0 {
        return Ok(());
    }
    connection.execute(
        r#"UPDATE "game_history" SET "accuracie" = ?1, "updated_at" = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
           WHERE "game_type" = ?2 AND "game_id" = ?3 AND "accuracie" <> ?1"#,
        params![game.accuracy, game.game_type.value(), game.game_id],
    )?;
    Ok(())
}

/// Game type numbers as an SQL list (`1, 2`) for `"game_type" IN (...)`. Numbers only, so safe to put in SQL.
pub fn game_type_values_sql(game_types: &[GameType]) -> String {
    game_types
        .iter()
        .map(|game_type| game_type.value().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Games, wins and average accuracy of one color over the given game types.
#[derive(Debug)]
pub struct ColorTotals {
    pub games: i64,
    pub wins: i64,
    /// `None` when no game of that color has an accuracy. Games without accuracy (stored as 0) are left out.
    pub average_accuracy: Option<f64>,
}

pub fn color_totals(
    connection: &Connection,
    game_types: &[GameType],
    played_as_white: bool,
) -> Result<ColorTotals, AppError> {
    let totals = connection.query_row(
        &format!(
            r#"SELECT COUNT(*), COALESCE(SUM("win"), 0), AVG(CASE WHEN "accuracie" > 0 THEN "accuracie" END)
               FROM "game_history"
               WHERE "deleted_at" IS NULL AND "game_type" IN ({}) AND "white" = ?1"#,
            game_type_values_sql(game_types)
        ),
        params![played_as_white],
        |row| Ok(ColorTotals { games: row.get(0)?, wins: row.get(1)?, average_accuracy: row.get(2)? }),
    )?;
    Ok(totals)
}

/// Average accuracy of the games played with a color, over every saved game type.
pub fn average_accuracy(
    connection: &Connection,
    played_as_white: bool,
) -> Result<Option<f64>, AppError> {
    Ok(color_totals(connection, &GameType::SAVED, played_as_white)?.average_accuracy)
}
