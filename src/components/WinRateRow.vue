<script setup lang="ts">
import type { WinRate } from "../types/chess";
import WinRateTile from "./WinRateTile.vue";

/** The Win, Null and Lost tiles side by side. */
defineProps<{ winRate: WinRate }>();
</script>

<template>
  <div class="d-flex flex-nowrap justify-center ga-3">
    <WinRateTile label="Win" :percentage="winRate.winPercentage" />
    <WinRateTile label="Null" :percentage="winRate.drawPercentage" />
    <WinRateTile label="Lost" :percentage="winRate.lossPercentage" />
  </div>
</template>
