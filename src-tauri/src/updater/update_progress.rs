use serde::Serialize;

/// Event name the frontend listens to while the update downloads.
pub const UPDATE_PROGRESS_EVENT: &str = "update-progress";

/// Bytes received so far; `total_bytes` is `None` when the server does not announce the size.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
}
