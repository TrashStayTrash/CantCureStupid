<script setup lang="ts">
import { computed } from "vue";
import type { OpeningCount } from "../types/chess";
import { openingNameOf } from "../helpers/chessFormat";

const props = defineProps<{
  openings: OpeningCount[];
}>();

const headers = [
  { title: "Opening", key: "name", sortable: true },
  { title: "Games", key: "games", sortable: true, align: "start" as const },
  { title: "Win", key: "wins", sortable: true, align: "start" as const },
  { title: "Lost", key: "losses", sortable: true, align: "start" as const },
];

const rows = computed(() =>
  props.openings.map((opening) => ({ name: openingNameOf(opening.slug), games: opening.games, wins: opening.wins, losses: opening.losses })),
);
</script>

<template>
  <v-card class="openings-table mx-auto">
    <v-data-table
      :headers="headers"
      :items="rows"
      :sort-by="[{ key: 'games', order: 'desc' }]"
      items-per-page="25"
      no-data-text="No opening yet"
    />
  </v-card>
</template>

<style scoped>
.openings-table {
  width: 100%;
  max-width: 560px;
}
</style>
