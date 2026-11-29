<script setup lang="ts">
import type { ColorStats, PlayerSummary, PreferredOpening, WinRate } from "../types/chess";
import { winPercentageOf } from "../helpers/colorStats";
import WinRateRow from "./WinRateRow.vue";
import PieceStatTile from "./PieceStatTile.vue";
import PlayerSummaryCard from "./PlayerSummaryCard.vue";

defineProps<{
  username: string;
  winRate: WinRate;
  summary: PlayerSummary;
  preferredOpening: PreferredOpening | null;
  colorStats: ColorStats;
}>();
</script>

<template>
  <section class="d-flex flex-column align-center ga-2">
    <h2 class="text-subtitle-1 font-weight-bold">Overral stats</h2>
    <!-- The pieces flank the card, vertically centered on it. -->
    <div class="d-flex align-center justify-center ga-4">
      <PieceStatTile
        piece-color="white"
        :win-percentage="winPercentageOf(colorStats.white)"
        :game-count="colorStats.white.games"
        :accuracy="colorStats.white.accuracy"
      />
      <v-card class="panel d-flex align-center justify-center ga-4 pa-4">
        <!-- Username centered over the Win / Null / Lost tiles. -->
        <div class="d-flex flex-column align-center ga-2">
          <span class="font-weight-bold text-center">{{ username }}</span>
          <WinRateRow :win-rate="winRate" />
        </div>
        <PlayerSummaryCard :summary="summary" :preferred-opening="preferredOpening" />
      </v-card>
      <PieceStatTile
        piece-color="black"
        :win-percentage="winPercentageOf(colorStats.black)"
        :game-count="colorStats.black.games"
        :accuracy="colorStats.black.accuracy"
      />
    </div>
  </section>
</template>

<style scoped>
.panel {
  background-color: transparent;
  color: rgb(var(--v-theme-on-background));
}
</style>
