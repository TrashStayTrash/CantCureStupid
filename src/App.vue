<script setup lang="ts">
import { onMounted } from "vue";
import { useAppStore } from "./stores/app";
import StartPage from "./views/StartPage.vue";
import MainPage from "./views/MainPage.vue";

const app = useAppStore();

onMounted(() => app.loadSettings());
</script>

<template>
  <v-app>
    <MainPage v-if="app.username" />
    <StartPage v-else-if="app.settingsLoaded" />
  </v-app>
</template>
