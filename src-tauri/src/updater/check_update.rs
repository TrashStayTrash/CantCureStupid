use tauri::{AppHandle, State};
use tauri_plugin_updater::UpdaterExt;

use crate::error::AppError;
use crate::updater::pending_update::PendingUpdate;

/// Looks for a newer release without downloading it. Returns its version, or `None` when the app is up to date.
/// The release is kept so that `download_update` can fetch it once the user accepts.
#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    pending_update: State<'_, PendingUpdate>,
) -> Result<Option<String>, AppError> {
    let updater = app.updater().map_err(|err| AppError::Other(err.to_string()))?;
    let newer_release = updater
        .check()
        .await
        .map_err(|err| AppError::Other(err.to_string()))?;
    let Some(update) = newer_release else {
        return Ok(None);
    };
    let version = update.version.clone();
    pending_update.store_found(update)?;
    Ok(Some(version))
}
