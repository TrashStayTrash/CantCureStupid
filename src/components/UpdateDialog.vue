<script setup lang="ts">
import type { UpdateStatus } from "../types/update";

defineProps<{ status: UpdateStatus; percent: number | null; version: string; errorMessage: string }>();
defineEmits<{ install: []; skip: [] }>();
</script>

<template>
  <v-dialog :model-value="status !== 'idle'" persistent no-click-animation max-width="400">
    <v-card class="pa-6 text-center">
      <template v-if="status === 'available'">
        <v-card-title>Update available</v-card-title>
        <v-card-text>Version {{ version }} can be downloaded and installed now.</v-card-text>
        <div class="d-flex justify-center ga-3">
          <v-btn variant="text" @click="$emit('skip')">Skip it for now</v-btn>
          <v-btn color="primary" variant="flat" @click="$emit('install')">Download and install</v-btn>
        </div>
      </template>
      <template v-else-if="status === 'downloading'">
        <v-card-title>Downloading update</v-card-title>
        <v-progress-linear :model-value="percent ?? 0" :indeterminate="percent === null" color="primary" rounded />
        <v-card-text v-if="percent !== null">{{ percent }}%</v-card-text>
        <v-btn variant="text" class="mt-4" @click="$emit('skip')">Skip it for now</v-btn>
      </template>
      <template v-else-if="status === 'installing'">
        <v-card-title>Installing update</v-card-title>
        <v-progress-linear indeterminate color="primary" rounded />
        <v-card-text>The app restarts when the installation is done.</v-card-text>
      </template>
      <template v-else>
        <v-card-title>Update failed</v-card-title>
        <v-alert type="error" class="text-left">{{ errorMessage }}</v-alert>
        <v-card-text>The app keeps running the current version until its next restart.</v-card-text>
        <v-btn color="primary" variant="flat" @click="$emit('skip')">Continue</v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>
