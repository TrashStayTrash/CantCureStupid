use std::sync::{Mutex, MutexGuard};

use tauri::async_runtime::JoinHandle;
use tauri_plugin_updater::Update;

use crate::error::AppError;

/// The release found by the check and the installer bytes already downloaded.
type DownloadedUpdate = (Update, Vec<u8>);

/// State of the auto-update: the release found at launch, the running download (to cancel it) and the downloaded installer.
#[derive(Default)]
pub struct PendingUpdate {
    found: Mutex<Option<Update>>,
    download_task: Mutex<Option<JoinHandle<()>>>,
    downloaded: Mutex<Option<DownloadedUpdate>>,
}

impl PendingUpdate {
    pub fn store_found(&self, update: Update) -> Result<(), AppError> {
        *lock(&self.found)? = Some(update);
        Ok(())
    }

    pub fn found(&self) -> Result<Option<Update>, AppError> {
        Ok(lock(&self.found)?.clone())
    }

    pub fn set_download_task(&self, download_task: JoinHandle<()>) -> Result<(), AppError> {
        *lock(&self.download_task)? = Some(download_task);
        Ok(())
    }

    /// Stops the running download, if any. The download command then returns `false`.
    pub fn cancel_download(&self) -> Result<(), AppError> {
        if let Some(download_task) = lock(&self.download_task)?.take() {
            download_task.abort();
        }
        Ok(())
    }

    /// The download ended (finished, failed or cancelled): the task is not needed anymore.
    pub fn forget_download_task(&self) -> Result<(), AppError> {
        lock(&self.download_task)?.take();
        Ok(())
    }

    pub fn store(&self, update: Update, installer_bytes: Vec<u8>) -> Result<(), AppError> {
        *lock(&self.downloaded)? = Some((update, installer_bytes));
        Ok(())
    }

    pub fn take(&self) -> Result<Option<DownloadedUpdate>, AppError> {
        Ok(lock(&self.downloaded)?.take())
    }
}

fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, AppError> {
    mutex
        .lock()
        .map_err(|_| AppError::Other("pending update lock poisoned".to_string()))
}
