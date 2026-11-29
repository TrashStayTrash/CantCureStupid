use serde::Serialize;

/// The game types shown as tabs in the app. Serialized by variant name (`"Rapid"`...):
/// mirrors `GameType` in `src/types/chess.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum GameType {
    Rapid,
    Blitz,
    Delayed,
    Challenge,
}

impl GameType {
    pub const ALL: [GameType; 4] = [
        GameType::Rapid,
        GameType::Blitz,
        GameType::Delayed,
        GameType::Challenge,
    ];

    /// Name shown in the app tabs.
    pub fn name(self) -> &'static str {
        match self {
            GameType::Rapid => "Rapid",
            GameType::Blitz => "Blitz",
            GameType::Delayed => "Delayed",
            GameType::Challenge => "Challenge",
        }
    }

    /// Number stored in the `game_type` column of `game_history` and `game_type_stats`. Never renumber: saved rows use it.
    pub fn value(self) -> i64 {
        match self {
            GameType::Rapid => 1,
            GameType::Blitz => 2,
            GameType::Delayed => 3,
            GameType::Challenge => 4,
        }
    }

    /// Key of the game type in the Chess.com stats endpoint.
    pub fn stats_key(self) -> &'static str {
        match self {
            GameType::Rapid => "chess_rapid",
            GameType::Blitz => "chess_blitz",
            GameType::Delayed => "chess_daily",
            GameType::Challenge => "puzzle_rush",
        }
    }

    /// Game types whose games are saved in `game_history`.
    pub const SAVED: [GameType; 3] = [GameType::Rapid, GameType::Blitz, GameType::Delayed];

    /// `Challenge` games are not saved.
    pub fn is_saved(self) -> bool {
        Self::SAVED.contains(&self)
    }

    /// Game type of a Chess.com `time_class`. Other classes (bullet...) are not saved.
    pub fn from_time_class(time_class: &str) -> Option<Self> {
        match time_class {
            "rapid" => Some(GameType::Rapid),
            "blitz" => Some(GameType::Blitz),
            "daily" => Some(GameType::Delayed),
            _ => None,
        }
    }
}
