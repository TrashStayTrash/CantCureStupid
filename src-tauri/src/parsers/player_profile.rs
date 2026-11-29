use serde_json::Value;

use crate::error::AppError;
use crate::helpers::date_helpers::month_text_from_unix_seconds;

/// What the app keeps from the Chess.com profile endpoint.
#[derive(Debug)]
pub struct PlayerProfile {
    pub player_id: i64,
    /// Month the player subscribed, `YYYY-MM`, from the `joined` unix timestamp.
    pub subscription_month: String,
}

pub fn parse_player_profile(profile_response: &Value) -> Result<PlayerProfile, AppError> {
    let player_id = profile_response["player_id"]
        .as_i64()
        .ok_or_else(|| AppError::Other("no `player_id` in the Chess.com profile".into()))?;
    let joined_unix_seconds = profile_response["joined"]
        .as_i64()
        .ok_or_else(|| AppError::Other("no `joined` date in the Chess.com profile".into()))?;
    Ok(PlayerProfile {
        player_id,
        subscription_month: month_text_from_unix_seconds(joined_unix_seconds),
    })
}
