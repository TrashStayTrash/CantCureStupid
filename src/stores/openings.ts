import { defineStore } from "pinia";
import { ref } from "vue";
import { fetchOpeningCounts, fetchPreferredOpening, refreshUndefinedOpenings } from "../api/chess";
import type { OpeningCount, PreferredOpening } from "../types/chess";
import { useAppStore } from "./app";

/** Openings read from the local games: the most used one and the game count of every opening. */
export const useOpeningsStore = defineStore("openings", () => {
  const app = useAppStore();

  /** Opening used in the most saved games, with its game count; null until known. */
  const preferredOpening = ref<PreferredOpening | null>(null);
  /** Every opening with its game count, shown in the Opening tab. */
  const openingCounts = ref<OpeningCount[]>([]);

  /** Reads the most used opening from the local games, without the global loading state. */
  async function loadPreferredOpening() {
    try {
      preferredOpening.value = await fetchPreferredOpening();
    } catch (e) {
      app.error = e instanceof Error ? e.message : String(e);
    }
  }

  /** Reads the game count of every opening from the local games, without the global loading state. */
  async function loadOpeningCounts() {
    try {
      openingCounts.value = await fetchOpeningCounts();
    } catch (e) {
      app.error = e instanceof Error ? e.message : String(e);
    }
  }

  /** Reloads both openings views from the local games. */
  async function loadOpenings() {
    await loadPreferredOpening();
    await loadOpeningCounts();
  }

  /** Gives an opening to the saved games without one, then reloads the openings. */
  async function refreshOpenings() {
    await app.run(refreshUndefinedOpenings);
    await loadOpenings();
  }

  return { preferredOpening, openingCounts, loadOpenings, refreshOpenings };
});
