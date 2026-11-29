<script setup lang="ts">
import type { UpdateStatus } from "../types/update";

defineProps<{ status: UpdateStatus; percent: number | null }>();
defineEmits<{ restart: [] }>();
</script>

<template>
  <v-dialog :model-value="status !== 'idle'" persistent no-click-animation max-width="360">
    <v-card class="pa-6 text-center">
      <template v-if="status === 'downloading'">
        <v-card-title>Downloading update</v-card-title>
        <v-progress-linear :model-value="percent ?? 0" :indeterminate="percent === null" color="primary" rounded />
        <v-card-text v-if="percent !== null">{{ percent }}%</v-card-text>
      </template>
      <template v-else>
        <v-card-title>Update ready</v-card-title>
        <v-card-text>Restart the app to finish the update.</v-card-text>
        <v-btn color="primary" variant="flat" @click="$emit('restart')">Restart now</v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>
