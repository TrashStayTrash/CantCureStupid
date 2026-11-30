<script setup lang="ts">
import type { StatsPeriod, StatsTab } from "../types/chess";
import { GAME_TYPES, OPENING_TAB, STATS_PERIODS, formatNumber } from "../helpers/chessFormat";

defineProps<{
  gameType: StatsTab;
  period: StatsPeriod;
  bestMmr: number | null;
  currentMmr: number | null;
}>();

defineEmits<{
  "update:gameType": [value: StatsTab];
  "update:period": [value: StatsPeriod];
}>();
</script>

<template>
  <div class="d-flex flex-column ga-4">
    <v-tabs
      :model-value="gameType"
      color="on-background"
      @update:model-value="$emit('update:gameType', $event as StatsTab)"
    >
      <v-tab v-for="type in GAME_TYPES" :key="type" :value="type">{{ type }}</v-tab>
      <v-tab :value="OPENING_TAB">{{ OPENING_TAB }}</v-tab>
    </v-tabs>

    <v-select v-if="gameType !== OPENING_TAB"
      :model-value="period"
      :items="STATS_PERIODS"
      variant="outlined"
      class="period-select"
      @update:model-value="$emit('update:period', $event as StatsPeriod)"
    />

    <div v-if="gameType !== OPENING_TAB" class="d-flex ga-6">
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
