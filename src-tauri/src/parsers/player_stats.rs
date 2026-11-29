use serde::Serialize;
use serde_json::Value;

use crate::domain::GameType;

/// Statistics of one game type. Mirrors `GameTypeStats` in `src/types/chess.ts`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameTypeStats {
    pub game_type: GameType,
    pub total_games: u32,
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
    pub best_rating: Option<u32>,
    /// From the `lowest` object of the game type, when Chess.com provides it.
    pub worst_rating: Option<u32>,
    pub current_rating: Option<u32>,
    /// To be filled later from the games archive.
    pub white_wins: Option<u32>,
    /// To be filled later from the games archive.
    pub black_wins: Option<u32>,
}

pub fn parse_game_type_stats(stats_response: &Value) -> Vec<GameTypeStats> {
    GameType::ALL
        .into_iter()
        .map(|game_type| {
            build_game_type_stats(game_type, stats_response.get(game_type.stats_key()))
        })
        .collect()
}

fn build_game_type_stats(game_type: GameType, source: Option<&Value>) -> GameTypeStats {
    let record = source.and_then(|value| value.get("record"));
    let wins = read_count(record, "win");
    let losses = read_count(record, "loss");
    let draws = read_count(record, "draw");

    GameTypeStats {
        game_type,
        total_games: wins + losses + draws,
        wins,
        losses,
        draws,
        best_rating: read_rating(source, "best"),
        worst_rating: read_rating(source, "lowest"),
        current_rating: read_rating(source, "last"),
        white_wins: None,
        black_wins: None,
    }
}

fn read_count(record: Option<&Value>, key: &str) -> u32 {
    record
        .and_then(|value| value.get(key))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32
}

fn read_rating(source: Option<&Value>, section: &str) -> Option<u32> {
    source?
        .get(section)?
        .get("rating")?
        .as_u64()
        .map(|rating| rating as u32)
}
