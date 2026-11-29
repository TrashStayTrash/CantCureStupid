use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::UpdaterExt;

use crate::error::AppError;
use crate::updater::pending_update::PendingUpdate;
use crate::updater::update_progress::{UPDATE_PROGRESS_EVENT, UpdateProgress};

/// Looks for a newer release and downloads it without installing (emits `update-progress`).
/// Returns `false` when the app is already up to date.
#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    pending_update: State<'_, PendingUpdate>,
) -> Result<bool, AppError> {
    let updater = app.updater().map_err(|err| AppError::Other(err.to_string()))?;
    let newer_release = updater
        .check()
        .await
        .map_err(|err| AppError::Other(err.to_string()))?;
    let Some(update) = newer_release else {
        return Ok(false);
    };

    let mut downloaded_bytes: u64 = 0;
    let installer_bytes = update
        .download(
            |chunk_length, total_bytes| {
                downloaded_bytes += chunk_length as u64;
                let progress = UpdateProgress { downloaded_bytes, total_bytes };
                let _ = app.emit(UPDATE_PROGRESS_EVENT, progress);
            },
            || {},
        )
        .await
        .map_err(|err| AppError::Other(err.to_string()))?;

    pending_update.store(update, installer_bytes)?;
    Ok(true)
}
