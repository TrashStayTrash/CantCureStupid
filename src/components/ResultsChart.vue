<script setup lang="ts">
import { computed } from "vue";
import VChart from "vue-echarts";
import "../helpers/chartSetup";
import { resultsChartOption } from "../helpers/resultsChartOption";
import type { PeriodResult, StatsPeriod } from "../types/chess";

const props = defineProps<{
  results: PeriodResult[];
  period: StatsPeriod;
  loading: boolean;
  errorMessage: string | null;
}>();

/** Week only: show every day of the current month instead of the current week. */
defineEmits<{ selectPeriod: [result: PeriodResult] }>();

const showWholeMonth = defineModel<boolean>("showWholeMonth", { default: false });

const chartOption = computed(() => resultsChartOption(props.results));
</script>

<template>
  <section class="chart-section d-flex flex-column ga-2">
    <div class="d-flex align-center justify-center ga-4">
      <h3 class="text-body-2 font-weight-bold">
        Win / Loss on all games of the {{ period.toLowerCase() }}
      </h3>
      <v-checkbox v-if="period === 'Week'" v-model="showWholeMonth" label="Whole month" class="flex-grow-0" />
    </div>
    <v-card color="chart-panel" class="chart-body d-flex pa-3">
      <v-progress-circular v-if="loading" indeterminate class="ma-auto" />
      <v-alert v-else-if="errorMessage" type="error" class="ma-auto">{{ errorMessage }}</v-alert>
      <span v-else-if="results.length === 0" class="ma-auto">No games to display</span>
      <v-chart
        v-else
        class="chart-canvas"
        :option="chartOption"
        autoresize
        @click="(bar: { dataIndex: number }) => $emit('selectPeriod', results[bar.dataIndex])"
      />
    </v-card>
  </section>
</template>

<style scoped>
/* Grows with the window: fills the space left in the page, never below 260px. */
.chart-section {
  flex: 1 1 auto;
  min-height: 0;
}

.chart-body {
  position: relative;
  flex: 1 1 auto;
  min-height: 260px;
  width: 100%;
}

.chart-canvas {
  cursor: pointer;
  /* Fills the card (which sets the size: grows with the window, min 260px) whatever its own content size. */
  position: absolute;
  inset: 12px;
  width: auto;
  height: auto;
}
</style>
