use serde::Serialize;
use tauri::State;

use crate::AppState;
use crate::business::game_type_stats as game_type_stats_table;
use crate::domain::GameType;
use crate::error::AppError;
use crate::models::game_type_stats::GameTypeStats;
use crate::sync::game_store::{ColorTotals, color_totals};
use crate::sync::game_type_stats_store::{NO_ACCURACY, refresh_game_type_stats};
use crate::sync::settings_store::lock_database;

/// Name of the entry that covers every game type (the overall card).
const ALL_GAME_TYPES: &str = "All";

/// Games, wins and average accuracy of one color. Mirrors `PieceStats` in `src/types/chess.ts`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PieceStats {
    pub games: i64,
    pub wins: i64,
    pub accuracy: Option<f64>,
}

impl From<ColorTotals> for PieceStats {
    fn from(totals: ColorTotals) -> Self {
        PieceStats {
            games: totals.games,
            wins: totals.wins,
            accuracy: totals.average_accuracy,
        }
    }
}

/// Stats of both colors for a game type. Mirrors `ColorStats` in `src/types/chess.ts`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorStats {
    pub game_type: String,
    pub white: PieceStats,
    pub black: PieceStats,
}

fn accuracy_of(saved_accuracy: f64) -> Option<f64> {
    (saved_accuracy > NO_ACCURACY).then_some(saved_accuracy)
}

/// The stats of a game type as saved in its `game_type_stats` row.
fn color_stats_of_row(game_type: GameType, row: &GameTypeStats) -> ColorStats {
    ColorStats {
        game_type: game_type.name().to_string(),
        white: PieceStats {
            games: row.white_game,
            wins: row.white_win,
            accuracy: accuracy_of(row.white_acc),
        },
        black: PieceStats {
            games: row.black_game,
            wins: row.black_win,
            accuracy: accuracy_of(row.black_acc),
        },
    }
}

/// Color stats of every game type with a table, read from the `game_type_stats` table, plus an `All` entry
/// computed over every games table, so switching tab in the UI needs no new call.
/// The `game_type_stats` rows are created from the games tables when there are none yet.
#[tauri::command]
pub fn fetch_color_stats(state: State<'_, AppState>) -> Result<Vec<ColorStats>, AppError> {
    let mut connection = lock_database(&state)?;
    if game_type_stats_table::list(&connection)?.is_empty() {
        refresh_game_type_stats(&mut connection)?;
    }
    let saved_rows = game_type_stats_table::list(&connection)?;

    let mut every_game_type = Vec::new();
    for game_type in GameType::ALL {
        if !game_type.is_saved() {
            continue;
        }
        if let Some(row) = saved_rows
            .iter()
            .find(|row| row.game_type == game_type.value())
        {
            every_game_type.push(color_stats_of_row(game_type, row));
        }
    }
    every_game_type.push(ColorStats {
        game_type: ALL_GAME_TYPES.to_string(),
        white: color_totals(&connection, &GameType::SAVED, true)?.into(),
        black: color_totals(&connection, &GameType::SAVED, false)?.into(),
    });
    Ok(every_game_type)
}
