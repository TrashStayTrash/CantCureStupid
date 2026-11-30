<script setup lang="ts">
import { computed } from "vue";
import type { ColorStats, GameTypeStats, StatsPeriod, StatsTab } from "../types/chess";
import { winPercentageOf } from "../helpers/colorStats";
import { winRateOf } from "../helpers/gameTypeStats";
import { OPENING_TAB } from "../helpers/chessFormat";
import GameTypeFilters from "./GameTypeFilters.vue";
import WinRateRow from "./WinRateRow.vue";
import PieceStatTile from "./PieceStatTile.vue";

const props = defineProps<{
  gameType: StatsTab;
  period: StatsPeriod;
  stats: GameTypeStats | null;
  colorStats: ColorStats;
}>();

defineEmits<{
  "update:gameType": [value: StatsTab];
  "update:period": [value: StatsPeriod];
}>();

const winRate = computed(() => winRateOf(props.stats));
</script>

<template>
  <v-card class="game-type-card d-flex flex-wrap justify-center ga-6 pa-4 align-center">
    <GameTypeFilters
      class="filters"
      :game-type="gameType"
      :period="period"
      :best-mmr="stats?.bestRating ?? null"
      :current-mmr="stats?.currentRating ?? null"
      @update:game-type="$emit('update:gameType', $event)"
      @update:period="$emit('update:period', $event)"
    />
    <!-- Win, Null, Lost, white and black stay in one row and shrink with the window. -->
    <div v-if="gameType !== OPENING_TAB" class="d-flex flex-nowrap align-center justify-center ga-3 flex-grow-1">
      <WinRateRow :win-rate="winRate" />
      <div class="d-flex flex-nowrap justify-center ga-3">
        <PieceStatTile
          piece-color="white"
          :win-percentage="winPercentageOf(colorStats.white)"
          :game-count="colorStats.white.games"
          :accuracy="colorStats.white.accuracy"
        />
        <PieceStatTile
          piece-color="black"
          :win-percentage="winPercentageOf(colorStats.black)"
          :game-count="colorStats.black.games"
          :accuracy="colorStats.black.accuracy"
        />
      </div>
    </div>
  </v-card>
</template>

<style scoped>
.filters {
  flex: 1 1 280px;
  min-width: 0;
}

.game-type-card {
  background-color: transparent;
  color: rgb(var(--v-theme-on-background));
}
</style>
