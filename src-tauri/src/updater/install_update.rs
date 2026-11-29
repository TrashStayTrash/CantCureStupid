use tauri::{AppHandle, State};

use crate::error::AppError;
use crate::updater::pending_update::PendingUpdate;

/// Installs the downloaded update then restarts the app.
/// On Windows the installer closes the app itself and starts the new version.
#[tauri::command]
pub fn install_update_and_restart(
    app: AppHandle,
    pending_update: State<'_, PendingUpdate>,
) -> Result<(), AppError> {
    let Some((update, installer_bytes)) = pending_update.take()? else {
        return Err(AppError::Other("no downloaded update to install".to_string()));
    };
    update
        .install(installer_bytes)
        .map_err(|err| AppError::Other(err.to_string()))?;
    app.restart()
}
