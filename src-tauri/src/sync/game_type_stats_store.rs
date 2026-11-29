use rusqlite::Connection;

use crate::business::game_type_stats as game_type_stats_table;
use crate::domain::GameType;
use crate::error::AppError;
use crate::models::game_type_stats::GameTypeStatsInput;
use crate::sync::game_store::{ColorTotals, color_totals};

/// Stored in `white_acc` / `black_acc` (NOT NULL columns) when no game of that color has an accuracy.
pub const NO_ACCURACY: f64 = 0.0;

fn input_from(game_type: GameType, white: ColorTotals, black: ColorTotals) -> GameTypeStatsInput {
    GameTypeStatsInput {
        game_type: game_type.value(),
        white_win: white.wins,
        white_acc: white.average_accuracy.unwrap_or(NO_ACCURACY),
        black_win: black.wins,
        black_acc: black.average_accuracy.unwrap_or(NO_ACCURACY),
        total_game: white.games + black.games,
        white_game: white.games,
        black_game: black.games,
    }
}

/// Recomputes, for each saved game type, from `game_history`, the wins, games and average accuracy by color
/// and saves them in its `game_type_stats` row (created the first time).
pub fn refresh_game_type_stats(connection: &mut Connection) -> Result<(), AppError> {
    let saved_rows = game_type_stats_table::list(connection)?;
    for game_type in GameType::ALL {
        if !game_type.is_saved() {
            continue;
        }
        let white = color_totals(connection, &[game_type], true)?;
        let black = color_totals(connection, &[game_type], false)?;
        let input = input_from(game_type, white, black);
        match saved_rows
            .iter()
            .find(|row| row.game_type == game_type.value())
        {
            Some(saved_row) => game_type_stats_table::update(connection, saved_row.id, &input)?,
            None => game_type_stats_table::create(connection, &input)?,
        };
    }
    Ok(())
}
