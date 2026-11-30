import { defineStore } from "pinia";
import { ref } from "vue";
import { fetchPeriodGames } from "../api/chess";
import type { PeriodGame } from "../types/chess";

/** Games of the chart bar clicked by the user, shown in a dialog. */
export const usePeriodGamesStore = defineStore("periodGames", () => {
  const isOpen = ref(false);
  const periodLabel = ref("");
  const games = ref<PeriodGame[]>([]);
  const loading = ref(false);
  const errorMessage = ref<string | null>(null);

  /** Opens the dialog and reads the games of the period (day, month or year) of a game type. */
  async function openPeriod(gameType: string, periodKey: string, label: string) {
    isOpen.value = true;
    periodLabel.value = label;
    games.value = [];
    errorMessage.value = null;
    loading.value = true;
    try {
      games.value = await fetchPeriodGames(gameType, periodKey);
    } catch (e) {
      errorMessage.value = e instanceof Error ? e.message : String(e);
    } finally {
      loading.value = false;
    }
  }

  return { isOpen, periodLabel, games, loading, errorMessage, openPeriod };
});
