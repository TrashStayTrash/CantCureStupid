/** Mirrors `UpdateProgress` in src-tauri/src/updater/update_progress.rs. */
export interface UpdateProgress {
  downloadedBytes: number;
  totalBytes: number | null;
}

/**
 * `idle`: nothing to show. `available`: card asking to download and install or to skip.
 * `downloading`: progress card, cancellable. `installing`: card shown until the app restarts.
 * `error`: card with the failure; the app keeps its current version.
 */
export type UpdateStatus = "idle" | "available" | "downloading" | "installing" | "error";
