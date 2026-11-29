use crate::parsers::games::ParsedGame;

/// Prints in the terminal each game whose Chess.com `eco` gives no opening name: the `eco` value found, the game id and url.
/// Those games cannot get an opening, so they stay `Undefined` (0).
pub fn report_games_without_eco(games: &[ParsedGame]) {
    for game in games {
        if let Some((eco_text, game_url)) = &game.eco_without_opening {
            println!(
                "[chess.com] no opening name in eco ({eco_text}): game {} {game_url}",
                game.game_id
            );
        }
    }
}
