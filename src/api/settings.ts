import { invoke } from "@tauri-apps/api/core";
import { settingsApi } from "../types/generated/settings.api";

/** Username saved in the settings table, or null on the very first launch. */
export async function loadSavedUsername(): Promise<string | null> {
  const savedSettings = await settingsApi.list();
  return savedSettings[0]?.username ?? null;
}

/** Saves the username in the settings table (first launch). */
export function saveUsername(username: string): Promise<void> {
  return invoke("save_username", { username });
}
