<script setup lang="ts">
import type { PeriodGame } from "../types/chess";
import { formatText, openingNameOf } from "../helpers/chessFormat";

defineProps<{
  title: string;
  games: PeriodGame[];
  loading: boolean;
  errorMessage: string | null;
}>();

const isOpen = defineModel<boolean>({ default: false });

const headers = [
  { title: "Date", key: "date" },
  { title: "Color", key: "white" },
  { title: "Opening", key: "openingSlug" },
  { title: "Result", key: "win", align: "center" as const },
];
</script>

<template>
  <v-dialog v-model="isOpen" max-width="640">
    <v-card class="pa-4">
      <v-card-title class="d-flex align-center">
        Games of {{ title }}
        <v-spacer />
        <v-btn icon="mdi-close" variant="text" @click="isOpen = false" />
      </v-card-title>
      <v-alert v-if="errorMessage" type="error">{{ errorMessage }}</v-alert>
      <v-data-table
        v-else
        :headers="headers"
        :items="games"
        :loading="loading"
        items-per-page="10"
        no-data-text="No games"
      >
        <template #item.white="{ item }">{{ item.white ? "White" : "Black" }}</template>
        <template #item.openingSlug="{ item }">
          {{ formatText(item.openingSlug && openingNameOf(item.openingSlug)) }}
        </template>
        <template #item.win="{ item }">
          <v-chip :color="item.win ? 'success' : 'error'" size="small">{{ item.win ? "W" : "L" }}</v-chip>
        </template>
      </v-data-table>
    </v-card>
  </v-dialog>
</template>
