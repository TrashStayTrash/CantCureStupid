import { defineStore } from "pinia";
import { ref } from "vue";
import { downloadUpdate, installUpdateAndRestart, listenToUpdateProgress } from "../api/update";
import { progressPercent } from "../helpers/updateProgress";
import type { UpdateStatus } from "../types/update";
import { useAppStore } from "./app";

/** Auto-update state: the backend downloads the release, the user must then restart to install it. */
export const useUpdateStore = defineStore("update", () => {
  const status = ref<UpdateStatus>("idle");
  /** Download progress in percent; null while the total size is unknown. */
  const percent = ref<number | null>(null);

  /**
   * Looks for a newer release at launch and downloads it. A failure (offline, no release yet) is ignored on
   * purpose: the app stays usable and the check runs again at the next launch.
   */
  async function checkForUpdate() {
    const stopListening = await listenToUpdateProgress((progress) => {
      status.value = "downloading";
      percent.value = progressPercent(progress);
    });
    try {
      const updateDownloaded = await downloadUpdate();
      status.value = updateDownloaded ? "ready" : "idle";
    } catch {
      status.value = "idle";
    } finally {
      stopListening();
    }
  }

  /** Installs the downloaded update; the app restarts, so this only returns on failure (shown as global error). */
  async function restartToUpdate() {
    await useAppStore().run(installUpdateAndRestart);
  }

  return { status, percent, checkForUpdate, restartToUpdate };
});
