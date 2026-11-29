use tauri::State;

use crate::error::AppError;
use crate::updater::pending_update::PendingUpdate;

/// Stops the update download in progress; the app stays on its current version.
#[tauri::command]
pub fn cancel_update_download(pending_update: State<'_, PendingUpdate>) -> Result<(), AppError> {
    pending_update.cancel_download()
}
