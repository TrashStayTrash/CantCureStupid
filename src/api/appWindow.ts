import { getCurrentWindow } from "@tauri-apps/api/window";

/** Closes the main window, which exits the app. */
export function quitApp(): Promise<void> {
  return getCurrentWindow().close();
}
