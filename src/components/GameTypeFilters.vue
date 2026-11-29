<script setup lang="ts">
import type { GameType, StatsPeriod } from "../types/chess";
import { GAME_TYPES, STATS_PERIODS, formatNumber } from "../helpers/chessFormat";

defineProps<{
  gameType: GameType;
  period: StatsPeriod;
  bestMmr: number | null;
  currentMmr: number | null;
}>();

defineEmits<{
  "update:gameType": [value: GameType];
  "update:period": [value: StatsPeriod];
}>();
</script>

<template>
  <div class="d-flex flex-column ga-4">
    <v-tabs
      :model-value="gameType"
      color="on-background"
      @update:model-value="$emit('update:gameType', $event as GameType)"
    >
      <v-tab v-for="type in GAME_TYPES" :key="type" :value="type">{{ type }}</v-tab>
    </v-tabs>

    <v-select
      :model-value="period"
      :items="STATS_PERIODS"
      variant="outlined"
      class="period-select"
      @update:model-value="$emit('update:period', $event as StatsPeriod)"
    />

    <div class="d-flex ga-6">
      <div class="d-flex flex-column align-center">
        <span>Best MMR</span>
        <span class="font-weight-bold">{{ formatNumber(bestMmr) }}</span>
      </div>
      <div class="d-flex flex-column align-center">
        <span>Current MMR</span>
        <span class="font-weight-bold">{{ formatNumber(currentMmr) }}</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.period-select {
  max-width: 160px;
}

.period-select :deep(.v-select__selection) {
  margin-inline: auto;
}

.period-select :deep(.v-field__input) {
  justify-content: center;
}
</style>
