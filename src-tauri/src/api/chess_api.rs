use serde_json::Value;
use tauri::State;

use crate::AppState;
use crate::error::AppError;
use crate::parsers::games::{ParsedGame, parse_games};
use crate::parsers::player_profile::{PlayerProfile, parse_player_profile};
use crate::parsers::player_stats::{GameTypeStats, parse_game_type_stats};
use crate::sync::settings_store;

const BASE_URL: &str = "https://api.chess.com/pub/player";

async fn get_json(client: &reqwest::Client, url: &str) -> Result<Value, AppError> {
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| AppError::Other(format!("request to {url} failed: {e}")))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(AppError::Other(format!("{url} returned HTTP {status}")));
    }
    resp.json()
        .await
        .map_err(|e| AppError::Other(format!("invalid JSON from {url}: {e}")))
}

pub fn build_client() -> Result<reqwest::Client, AppError> {
    // Chess.com asks API clients to send a User-Agent.
    reqwest::Client::builder()
        .user_agent("statsfromchessscrub/0.1")
        .build()
        .map_err(|e| AppError::Other(e.to_string()))
}

pub fn clean_username(username: &str) -> Result<String, AppError> {
    let username = username.trim().to_lowercase();
    if username.is_empty() {
        return Err(AppError::Validation("username is required".into()));
    }
    Ok(username)
}

/// Profile of the player: player id and subscription date.
pub async fn fetch_player_profile(
    client: &reqwest::Client,
    username: &str,
) -> Result<PlayerProfile, AppError> {
    let profile_response = get_json(client, &format!("{BASE_URL}/{username}")).await?;
    parse_player_profile(&profile_response)
}

/// Games of the player for one month, as the rated games of the user that belong to a game type table.
pub async fn fetch_player_games(
    client: &reqwest::Client,
    username: &str,
    year: i32,
    month: u32,
) -> Result<Vec<ParsedGame>, AppError> {
    let games_response = get_json(
        client,
        &format!("{BASE_URL}/{username}/games/{year}/{month:02}"),
    )
    .await?;
    Ok(parse_games(&games_response, username))
}

/// Calls the Chess.com stats endpoint and returns the stats of each game type.
/// The first time, also saves the player id and the subscription month (`joined`) in the settings.
#[tauri::command]
pub async fn fetch_player_stats(
    username: String,
    state: State<'_, AppState>,
) -> Result<Vec<GameTypeStats>, AppError> {
    let username = clean_username(&username)?;
    let client = build_client()?;

    let stats_response = get_json(&client, &format!("{BASE_URL}/{username}/stats")).await?;

    if settings_store::subscription_month_is_missing(&state)? {
        let profile = fetch_player_profile(&client, &username).await?;
        settings_store::save_profile(&state, &profile)?;
    }
    Ok(parse_game_type_stats(&stats_response))
}
