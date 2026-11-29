use std::sync::Mutex;

use tauri_plugin_updater::Update;

use crate::error::AppError;

/// The release found by the check and the installer bytes already downloaded.
type DownloadedUpdate = (Update, Vec<u8>);

/// An update downloaded but not installed yet: it waits for the user to press "Restart now".
#[derive(Default)]
pub struct PendingUpdate {
    downloaded: Mutex<Option<DownloadedUpdate>>,
}

impl PendingUpdate {
    pub fn store(&self, update: Update, installer_bytes: Vec<u8>) -> Result<(), AppError> {
        *self.lock()? = Some((update, installer_bytes));
        Ok(())
    }

    pub fn take(&self) -> Result<Option<DownloadedUpdate>, AppError> {
        Ok(self.lock()?.take())
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Option<DownloadedUpdate>>, AppError> {
        self.downloaded
            .lock()
            .map_err(|_| AppError::Other("pending update lock poisoned".to_string()))
    }
}
