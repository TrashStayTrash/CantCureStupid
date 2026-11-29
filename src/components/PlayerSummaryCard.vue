<script setup lang="ts">
import type { PlayerSummary, PreferredOpening } from "../types/chess";
import { formatNumber, formatOpeningWithCount, formatText } from "../helpers/chessFormat";

defineProps<{
  summary: PlayerSummary;
  preferredOpening: PreferredOpening | null;
}>();
</script>

<template>
  <v-card class="summary-body d-flex flex-column justify-space-around text-center pa-3 ga-3">
    <div class="d-flex flex-column">
      <span>Total games from every game type</span>
      <span class="font-weight-bold">{{ formatNumber(summary.totalGames) }}</span>
    </div>
    <div class="d-flex flex-column">
      <span>Preferred game type</span>
      <span class="font-weight-bold">{{ formatText(summary.preferredGameType) }}</span>
    </div>
    <div class="d-flex flex-column">
      <span>Preferred opening</span>
      <span class="font-weight-bold">{{ formatOpeningWithCount(preferredOpening) }}</span>
    </div>
    <div class="d-flex flex-column">
      <span>Best ranking (MMR)</span>
      <span class="font-weight-bold">{{ formatNumber(summary.bestRanking) }}</span>
    </div>
  </v-card>
</template>

<style scoped>
.summary-body {
  min-width: 160px;
  background-color: transparent;
  color: rgb(var(--v-theme-on-background));
}
</style>
