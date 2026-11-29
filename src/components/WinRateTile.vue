<script setup lang="ts">
import { formatPercentage } from "../helpers/chessFormat";

defineProps<{
  label: string;
  percentage: number | null;
}>();
</script>

<template>
  <v-card color="tile" class="tile-body d-flex flex-column align-center justify-center ga-1">
    <span class="font-weight-bold">{{ label }}</span>
    <span>{{ formatPercentage(percentage) }}</span>
  </v-card>
</template>

<style scoped>
/* Square tile that scales with the window width. */
.tile-body {
  flex: 0 1 clamp(64px, 9vw, 120px);
  width: clamp(64px, 9vw, 120px);
  min-width: 0;
  aspect-ratio: 1;
}
</style>
