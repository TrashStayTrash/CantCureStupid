use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::Update;

use crate::error::AppError;
use crate::updater::pending_update::PendingUpdate;
use crate::updater::update_progress::{UPDATE_PROGRESS_EVENT, UpdateProgress};

/// Downloads the release found by `check_for_update` without installing it (emits `update-progress`).
/// The download runs in its own task so `cancel_update_download` can stop it at any moment.
/// Returns `true` once downloaded, `false` when it was cancelled.
#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    pending_update: State<'_, PendingUpdate>,
) -> Result<bool, AppError> {
    let Some(update) = pending_update.found()? else {
        return Err(AppError::Other("no update found to download".to_string()));
    };

    let (outcome_sender, mut outcome_receiver) = tauri::async_runtime::channel(1);
    let download_task = tauri::async_runtime::spawn(async move {
        let download_result = download_installer(&app, &update).await;
        let outcome = download_result.map(|installer_bytes| (update, installer_bytes));
        let _ = outcome_sender.send(outcome).await;
    });
    pending_update.set_download_task(download_task)?;

    // A cancelled task drops the sender without sending anything: `recv` then gives `None`.
    let outcome = outcome_receiver.recv().await;
    pending_update.forget_download_task()?;
    match outcome {
        None => Ok(false),
        Some(Err(message)) => Err(AppError::Other(message)),
        Some(Ok((update, installer_bytes))) => {
            pending_update.store(update, installer_bytes)?;
            Ok(true)
        }
    }
}

async fn download_installer(app: &AppHandle, update: &Update) -> Result<Vec<u8>, String> {
    let mut downloaded_bytes: u64 = 0;
    update
        .download(
            |chunk_length, total_bytes| {
                downloaded_bytes += chunk_length as u64;
                let progress = UpdateProgress { downloaded_bytes, total_bytes };
                let _ = app.emit(UPDATE_PROGRESS_EVENT, progress);
            },
            || {},
        )
        .await
        .map_err(|err| err.to_string())
}
