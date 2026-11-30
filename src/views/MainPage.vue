<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useAppStore } from "../stores/app";
import { useOpeningsStore } from "../stores/openings";
import { usePeriodGamesStore } from "../stores/periodGames";
import type { GameType, StatsPeriod, StatsTab } from "../types/chess";
import { buildPeriodResults } from "../helpers/periodResults";
import { overallWinRate, summaryOf } from "../helpers/gameTypeStats";
import { OPENING_TAB } from "../helpers/chessFormat";
import { ALL_GAME_TYPES, colorStatsOf } from "../helpers/colorStats";
import OverallStatsPanel from "../components/OverallStatsPanel.vue";
import GameTypeStatsCard from "../components/GameTypeStatsCard.vue";
import UserMenu from "../components/UserMenu.vue";
import ResultsChart from "../components/ResultsChart.vue";
import PeriodGamesDialog from "../components/PeriodGamesDialog.vue";
import OpeningsTable from "../components/OpeningsTable.vue";

const app = useAppStore();
const openings = useOpeningsStore();
const periodGames = usePeriodGamesStore();

const selectedTab = ref<StatsTab>("Rapid");
// Last game type picked: the Opening tab keeps it, so coming back to a game type needs no reload.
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

watch(selectedTab, (tab) => {
  if (tab !== OPENING_TAB) selectedGameType.value = tab;
});

watch(selectedGameType, (gameType) => app.loadDailyResults(gameType));

// Local color stats first (instant), then again once the new games are synced. Switching tab only picks
// another entry of the already loaded stats, so nothing is fetched and the layout stays still.
onMounted(async () => {
  await app.loadColorStats();
  await openings.loadOpenings();
  await app.loadDailyResults(selectedGameType.value);
  await app.loadPlayerStats();
  await app.syncGames();
  await app.loadColorStats();
  await openings.loadOpenings();
  await app.loadDailyResults(selectedGameType.value);
});
</script>

<template>
  <v-main class="main-page">
    <div class="avatar-menu">
      <UserMenu :username="app.username" @refresh-openings="openings.refreshOpenings" />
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
        :preferred-opening="openings.preferredOpening"
        :color-stats="colorStatsOfAllGameTypes"
      />

      <GameTypeStatsCard
        v-model:game-type="selectedTab"
        v-model:period="selectedPeriod"
        :stats="selectedStats"
        :color-stats="colorStatsOfSelectedGameType"
      />

      <OpeningsTable v-if="selectedTab === OPENING_TAB" :openings="openings.openingCounts" />

      <ResultsChart
        v-else
        v-model:show-whole-month="showWholeMonth"
        :results="periodResults"
        :period="selectedPeriod"
        :loading="app.loading"
        :error-message="null"
        @select-period="(bar) => periodGames.openPeriod(selectedGameType, bar.periodKey, bar.periodLabel)"
      />
    </v-container>

    <PeriodGamesDialog
      v-model="periodGames.isOpen"
      :title="periodGames.periodLabel"
      :games="periodGames.games"
      :loading="periodGames.loading"
      :error-message="periodGames.errorMessage"
    />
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
