<script setup lang="ts">
import { formatAccuracy, formatNumber, formatPercentage } from "../helpers/chessFormat";

/** A white or black pawn with the win percentage on top, then the game count and the average accuracy. */
defineProps<{
  pieceColor: "white" | "black";
  winPercentage: number | null;
  gameCount: number | null;
  accuracy: number | null;
}>();
</script>

<template>
  <v-card color="tile" class="piece-tile d-flex flex-column align-center justify-center ga-1">
    <span class="text-h6 font-weight-bold">{{ formatPercentage(winPercentage) }}</span>
    <v-icon icon="mdi-chess-pawn" :color="pieceColor === 'white' ? 'on-background' : 'ink'" size="40" />
    <span class="text-caption">{{ formatNumber(gameCount) }} games</span>
    <span class="text-caption">{{ formatAccuracy(accuracy) }} accuracy</span>
  </v-card>
</template>

<style scoped>
/* Square tile that scales with the window width; its content never changes size, so values appearing cause no shift. */
.piece-tile {
  flex: 0 1 clamp(110px, 13vw, 170px);
  width: clamp(110px, 13vw, 170px);
  min-width: 0;
  aspect-ratio: 1;
}
</style>
