import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { UpdateProgress } from "../types/update";

/** Downloads the newer release if there is one; resolves false when the app is up to date. */
export function downloadUpdate(): Promise<boolean> {
  return invoke("download_update");
}

/** Installs the downloaded update and restarts the app. */
export function installUpdateAndRestart(): Promise<void> {
  return invoke("install_update_and_restart");
}

/** Calls `onProgress` for every downloaded chunk until the returned function is called. */
export function listenToUpdateProgress(onProgress: (progress: UpdateProgress) => void): Promise<UnlistenFn> {
  return listen<UpdateProgress>("update-progress", (event) => onProgress(event.payload));
}
