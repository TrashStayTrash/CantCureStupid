import { defineStore } from "pinia";
import { ref } from "vue";
import {
  cancelUpdateDownload,
  checkForUpdate as fetchAvailableVersion,
  downloadUpdate,
  installUpdateAndRestart,
  listenToUpdateProgress,
} from "../api/update";
import { progressPercent } from "../helpers/updateProgress";
import type { UpdateStatus } from "../types/update";

/** Auto-update state: the user chooses to download and install, or to skip until the next launch. */
export const useUpdateStore = defineStore("update", () => {
  const status = ref<UpdateStatus>("idle");
  /** Download progress in percent; null while the total size is unknown. */
  const percent = ref<number | null>(null);
  /** Version of the release found at launch. */
  const availableVersion = ref("");
  /** Why the download or the install failed, shown in the card. */
  const errorMessage = ref("");

  /**
   * Looks for a newer release at launch and offers it; nothing is downloaded before the user accepts.
   * A failed check (offline, no release yet) is ignored on purpose: the app stays usable and the check runs
   * again at the next launch.
   */
  async function checkForUpdate() {
    try {
      const version = await fetchAvailableVersion();
      if (!version) return;
      availableVersion.value = version;
      status.value = "available";
    } catch {
      status.value = "idle";
    }
  }

  /** Downloads then installs the release; the app restarts, so this only comes back on a cancel or a failure. */
  async function downloadAndInstall() {
    percent.value = null;
    status.value = "downloading";
    const stopListening = await listenToUpdateProgress((progress) => {
      percent.value = progressPercent(progress);
    });
    try {
      const downloaded = await downloadUpdate();
      if (!downloaded || status.value !== "downloading") return;
      status.value = "installing";
      await installUpdateAndRestart();
    } catch (e) {
      errorMessage.value = e instanceof Error ? e.message : String(e);
      status.value = "error";
    } finally {
      stopListening();
    }
  }

  /** Closes the card and keeps the current version; a download in progress is cancelled. */
  async function skipUpdate() {
    const wasDownloading = status.value === "downloading";
    status.value = "idle";
    if (wasDownloading) await cancelUpdateDownload();
  }

  return { status, percent, availableVersion, errorMessage, checkForUpdate, downloadAndInstall, skipUpdate };
});
