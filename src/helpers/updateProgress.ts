import type { UpdateProgress } from "../types/update";

/** Download progress in percent, or null while the total size is unknown (indeterminate bar). */
export function progressPercent(progress: UpdateProgress): number | null {
  if (!progress.totalBytes) return null;
  return Math.min(100, Math.round((progress.downloadedBytes / progress.totalBytes) * 100));
}
