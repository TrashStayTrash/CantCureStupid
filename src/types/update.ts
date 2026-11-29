/** Mirrors `UpdateProgress` in src-tauri/src/updater/update_progress.rs. */
export interface UpdateProgress {
  downloadedBytes: number;
  totalBytes: number | null;
}

/** `idle`: nothing to show. `downloading`: loading overlay. `ready`: blocking "Restart now" card. */
export type UpdateStatus = "idle" | "downloading" | "ready";
