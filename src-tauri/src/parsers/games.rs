use serde_json::Value;

use crate::domain::{GameType, Opening};
use crate::helpers::date_helpers::day_text_from_unix_seconds;
use crate::parsers::openings::opening_name_from_eco_url;

/// A game of the main user, ready to be saved in `game_history`.
#[derive(Debug)]
pub struct ParsedGame {
    pub game_type: GameType,
    pub game_id: i64,
    pub played_as_white: bool,
    pub won: bool,
    /// Accuracy of the user's color; `NO_ACCURACY` when Chess.com did not analyse the game.
    pub accuracy: f64,
    pub opening: Opening,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Opening name found in `eco` that is not in the `Opening` enum yet: (name, game url).
    pub unknown_opening: Option<(String, String)>,
    /// `eco` value that gives no opening name (`none` when the field is absent) and the game url.
    pub eco_without_opening: Option<(String, String)>,
}

/// Chess.com `result` values of a drawn game. Draws are not saved: the `win` column is a boolean.
const DRAW_RESULTS: [&str; 6] = [
    "agreed",
    "repetition",
    "stalemate",
    "insufficient",
    "50move",
    "timevsinsufficient",
];

/// Stored in `accuracie` (NOT NULL column) when the game has no accuracy; such games are left out of the averages.
pub const NO_ACCURACY: f64 = 0.0;

/// Rated, non-drawn games of a Chess.com monthly games response played by `username`, with a saved game type for their time class.
pub fn parse_games(games_response: &Value, username: &str) -> Vec<ParsedGame> {
    games_response["games"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|game| parse_game(game, username))
        .collect()
}

fn parse_game(game: &Value, username: &str) -> Option<ParsedGame> {
    if game["rated"].as_bool() != Some(true) {
        return None;
    }
    let game_type = GameType::from_time_class(game["time_class"].as_str()?)?;
    let game_url = game["url"].as_str()?;
    let game_id = game_url.split('/').next_back()?.parse().ok()?;

    let played_as_white = game["white"]["username"]
        .as_str()?
        .eq_ignore_ascii_case(username);
    let played_as_black = game["black"]["username"]
        .as_str()?
        .eq_ignore_ascii_case(username);
    if !played_as_white && !played_as_black {
        return None;
    }
    let color_key = if played_as_white { "white" } else { "black" };
    let result = game[color_key]["result"].as_str()?;
    if DRAW_RESULTS.contains(&result) {
        return None;
    }

    let eco_text = game["eco"].as_str();
    let (opening, unknown_opening, eco_without_opening) =
        match eco_text.and_then(opening_name_from_eco_url) {
            Some(opening_name) => match Opening::from_slug(&opening_name) {
                Some(opening) => (opening, None, None),
                None => (
                    Opening::Undefined,
                    Some((opening_name, game_url.to_string())),
                    None,
                ),
            },
            None => (
                Opening::Undefined,
                None,
                Some((
                    eco_text.unwrap_or("none").to_string(),
                    game_url.to_string(),
                )),
            ),
        };

    Some(ParsedGame {
        game_type,
        game_id,
        played_as_white,
        won: result == "win",
        accuracy: game["accuracies"][color_key]
            .as_f64()
            .unwrap_or(NO_ACCURACY),
        opening,
        date: day_text_from_unix_seconds(game["end_time"].as_i64()?),
        unknown_opening,
        eco_without_opening,
    })
}
