import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { UpdateProgress } from "../types/update";

/** Looks for a newer release without downloading it; resolves its version, or null when the app is up to date. */
export function checkForUpdate(): Promise<string | null> {
  return invoke("check_for_update");
}

/** Downloads the release found by the check; resolves false when the download was cancelled. */
export function downloadUpdate(): Promise<boolean> {
  return invoke("download_update");
}

/** Stops the download in progress. */
export function cancelUpdateDownload(): Promise<void> {
  return invoke("cancel_update_download");
}

/** Installs the downloaded update and restarts the app. */
export function installUpdateAndRestart(): Promise<void> {
  return invoke("install_update_and_restart");
}

/** Calls `onProgress` for every downloaded chunk until the returned function is called. */
export function listenToUpdateProgress(onProgress: (progress: UpdateProgress) => void): Promise<UnlistenFn> {
  return listen<UpdateProgress>("update-progress", (event) => onProgress(event.payload));
}
