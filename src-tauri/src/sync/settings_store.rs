use std::sync::MutexGuard;

use rusqlite::Connection;
use tauri::State;

use crate::AppState;
use crate::api::chess_api::clean_username;
use crate::business::settings as settings_table;
use crate::error::AppError;
use crate::models::settings::{Settings, SettingsInput};
use crate::parsers::player_profile::PlayerProfile;

pub fn lock_database(state: &AppState) -> Result<MutexGuard<'_, Connection>, AppError> {
    state
        .db
        .lock()
        .map_err(|_| AppError::Other("database lock poisoned".into()))
}

/// The settings row of the main user. Errors when no username has been saved yet.
pub fn read_settings(connection: &Connection) -> Result<Settings, AppError> {
    settings_table::list(connection)?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::Validation("no username saved in the settings yet".into()))
}

fn input_from(settings: &Settings) -> SettingsInput {
    SettingsInput {
        username: settings.username.clone(),
        player_id: settings.player_id,
        white_win: settings.white_win,
        white_acc: settings.white_acc,
        black_win: settings.black_win,
        black_acc: settings.black_acc,
        sub_date: settings.sub_date.clone(),
        last_fetch: settings.last_fetch.clone(),
    }
}

/// First launch: saves the username. Other settings hold placeholders (0 / empty) until the profile and the games are fetched.
#[tauri::command]
pub fn save_username(username: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let username = clean_username(&username)?;
    let mut connection = lock_database(&state)?;
    if let Some(saved) = settings_table::list(&connection)?.first() {
        return if saved.username == username {
            Ok(())
        } else {
            Err(AppError::Validation(
                "another username is already saved".into(),
            ))
        };
    }
    let first_settings = SettingsInput {
        username,
        player_id: 0,
        white_win: 0,
        white_acc: 0.0,
        black_win: 0,
        black_acc: 0.0,
        sub_date: String::new(),
        last_fetch: String::new(),
    };
    settings_table::create(&mut connection, &first_settings)?;
    Ok(())
}

pub fn subscription_month_is_missing(state: &AppState) -> Result<bool, AppError> {
    let connection = lock_database(state)?;
    Ok(read_settings(&connection)?.sub_date.is_empty())
}

/// Saves the player id and the subscription month (`YYYY-MM`) of the profile.
pub fn save_profile(state: &AppState, profile: &PlayerProfile) -> Result<(), AppError> {
    let mut connection = lock_database(state)?;
    let settings = read_settings(&connection)?;
    let mut input = input_from(&settings);
    input.player_id = profile.player_id;
    input.sub_date = profile.subscription_month.clone();
    settings_table::update(&mut connection, settings.id, &input)?;
    Ok(())
}

/// What a games fetch changes in the settings.
pub struct SyncedTotals {
    pub new_white_wins: i64,
    pub new_black_wins: i64,
    /// Average accuracy by color over every game type; `None` when no game has an accuracy.
    pub white_accuracy: Option<f64>,
    pub black_accuracy: Option<f64>,
    /// `YYYY-MM-DD` of the app opening.
    pub fetch_day: String,
}

/// Adds the new wins to the running totals, refreshes the average accuracies and the last fetch day.
pub fn save_synced_totals(
    connection: &mut Connection,
    totals: &SyncedTotals,
) -> Result<(), AppError> {
    let settings = read_settings(connection)?;
    let mut input = input_from(&settings);
    input.white_win += totals.new_white_wins;
    input.black_win += totals.new_black_wins;
    if let Some(accuracy) = totals.white_accuracy {
        input.white_acc = accuracy;
    }
    if let Some(accuracy) = totals.black_accuracy {
        input.black_acc = accuracy;
    }
    input.last_fetch = totals.fetch_day.clone();
    settings_table::update(connection, settings.id, &input)?;
    Ok(())
}
