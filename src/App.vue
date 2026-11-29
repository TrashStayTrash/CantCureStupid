<script setup lang="ts">
import { onMounted } from "vue";
import { useAppStore } from "./stores/app";
import { useUpdateStore } from "./stores/update";
import StartPage from "./views/StartPage.vue";
import MainPage from "./views/MainPage.vue";
import UpdateDialog from "./components/UpdateDialog.vue";

const app = useAppStore();
const update = useUpdateStore();

onMounted(() => {
  app.loadSettings();
  update.checkForUpdate();
});
</script>

<template>
  <v-app>
    <MainPage v-if="app.username" />
    <StartPage v-else-if="app.settingsLoaded" />
    <UpdateDialog
      :status="update.status"
      :percent="update.percent"
      :version="update.availableVersion"
      :error-message="update.errorMessage"
      @install="update.downloadAndInstall"
      @skip="update.skipUpdate"
    />
  </v-app>
</template>
