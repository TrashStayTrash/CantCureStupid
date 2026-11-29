<script setup lang="ts">
import { quitApp } from "../api/appWindow";

defineProps<{ username: string }>();
defineEmits<{ refreshOpenings: [] }>();
</script>

<template>
  <v-menu>
    <template #activator="{ props: activatorProps }">
      <v-btn v-bind="activatorProps" icon="mdi-account" variant="flat" color="tile" />
    </template>
    <v-list>
      <v-list-item class="username-item">
        <v-list-item-title>{{ username }}</v-list-item-title>
      </v-list-item>
      <v-divider />
      <v-list-item prepend-icon="mdi-refresh" title="Refresh openings" @click="$emit('refreshOpenings')" />
      <v-list-item prepend-icon="mdi-logout" title="Quit" @click="quitApp" />
    </v-list>
  </v-menu>
</template>

<style scoped>
/* Lets the username be highlighted and copied. */
.username-item {
  user-select: text;
  cursor: text;
}
</style>
