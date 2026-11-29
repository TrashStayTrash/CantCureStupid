<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useAppStore } from "../stores/app";
import type { GameType, StatsPeriod } from "../types/chess";
import { buildPeriodResults } from "../helpers/periodResults";
import { overallWinRate, summaryOf } from "../helpers/gameTypeStats";
import { ALL_GAME_TYPES, colorStatsOf } from "../helpers/colorStats";
import OverallStatsPanel from "../components/OverallStatsPanel.vue";
import GameTypeStatsCard from "../components/GameTypeStatsCard.vue";
import UserMenu from "../components/UserMenu.vue";
import ResultsChart from "../components/ResultsChart.vue";

const app = useAppStore();

const selectedGameType = ref<GameType>("Rapid");
const selectedPeriod = ref<StatsPeriod>("Week");

const selectedStats = computed(
  () => app.gameTypeStats.find((stats) => stats.gameType === selectedGameType.value) ?? null,
);
const colorStatsOfSelectedGameType = computed(() => colorStatsOf(app.colorStats, selectedGameType.value));
const colorStatsOfAllGameTypes = computed(() => colorStatsOf(app.colorStats, ALL_GAME_TYPES));
const winRateOfAllGameTypes = computed(() => overallWinRate(app.gameTypeStats));
const summaryOfAllGameTypes = computed(() => summaryOf(app.gameTypeStats));

const showWholeMonth = ref(false);
const periodResults = computed(() =>
  buildPeriodResults(app.dailyResults, selectedPeriod.value, showWholeMonth.value),
);

watch(selectedGameType, (gameType) => app.loadDailyResults(gameType));

// Local color stats first (instant), then again once the new games are synced. Switching tab only picks
// another entry of the already loaded stats, so nothing is fetched and the layout stays still.
onMounted(async () => {
  await app.loadColorStats();
  await app.loadPreferredOpening();
  await app.loadDailyResults(selectedGameType.value);
  await app.loadPlayerStats();
  await app.syncGames();
  await app.loadColorStats();
  await app.loadPreferredOpening();
  await app.loadDailyResults(selectedGameType.value);
});
</script>

<template>
  <v-main class="main-page">
    <div class="avatar-menu">
      <UserMenu :username="app.username" @refresh-openings="app.refreshOpenings" />
    </div>

    <v-container fluid class="main-content d-flex flex-column ga-6">
      <v-alert v-if="app.error" type="error">{{ app.error }}</v-alert>
      <!-- Fixed-height slot: the bar appearing never pushes the cards down. -->
      <div class="loading-slot">
        <v-progress-linear v-if="app.loading" indeterminate color="primary" />
      </div>

      <OverallStatsPanel
        :username="app.username"
        :win-rate="winRateOfAllGameTypes"
        :summary="summaryOfAllGameTypes"
        :preferred-opening="app.preferredOpening"
        :color-stats="colorStatsOfAllGameTypes"
      />

      <GameTypeStatsCard
        v-model:game-type="selectedGameType"
        v-model:period="selectedPeriod"
        :stats="selectedStats"
        :color-stats="colorStatsOfSelectedGameType"
      />

      <ResultsChart
        v-model:show-whole-month="showWholeMonth"
        :results="periodResults"
        :period="selectedPeriod"
        :loading="app.loading"
        :error-message="null"
      />
    </v-container>
  </v-main>
</template>

<style scoped>
.main-page {
  position: relative;
}

.avatar-menu {
  position: absolute;
  top: 16px;
  right: 16px;
  z-index: 1;
}

.loading-slot {
  height: 4px;
}

.main-content {
  min-height: 100vh;
}
</style>
