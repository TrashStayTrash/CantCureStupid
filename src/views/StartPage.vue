<script setup lang="ts">
import { ref } from "vue";
import { useAppStore } from "../stores/app";

const app = useAppStore();
const username = ref("");

/** Saves the username in the settings; App.vue then switches to the main page. */
function start() {
  const trimmedUsername = username.value.trim();
  if (!trimmedUsername) return;
  app.registerUsername(trimmedUsername);
}
</script>

<template>
  <v-main class="start-page">
    <v-card color="tile" class="start-card d-flex flex-column align-center justify-center pa-6 ga-4">
      <v-icon class="logo" icon="mdi-chess-pawn" color="primary" />

      <p class="text-center text-body-1 start-text">Veuillez indiquer votre nom d'utilisateur Chess.com</p>

      <v-form class="w-100 d-flex flex-column ga-4" @submit.prevent="start">
        <v-text-field
          v-model="username"
          placeholder="Username"
          variant="outlined"
          :disabled="app.loading"
          :error-messages="app.error ?? undefined"
          autofocus
        />
        <v-btn
          type="submit"
          class="start-btn"
          color="primary"
          block
          :loading="app.loading"
          :disabled="!username.trim()"
        >
          Start
        </v-btn>
      </v-form>

    </v-card>
  </v-main>
</template>

<style scoped>
.start-page {
  --page-bg: rgb(var(--v-theme-background));
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 100vh;
}

.start-card {
  position: relative;
  overflow: hidden;
  width: 320px;
  min-height: 420px;
}

/* Logo fills the card and sits behind the other elements, semi-transparent. */
.logo {
  position: absolute;
  top: calc(50% - 40px);
  left: 50%;
  transform: translate(-50%, -50%);
  /* Square box sized to the card width so the glyph can't overflow or clip. */
  width: 320px;
  height: 320px;
  display: flex;
  align-items: center;
  justify-content: center;
  line-height: 1;
  font-size: 320px;
  opacity: 0.3;
  pointer-events: none;
}

.start-card > :not(.logo) {
  position: relative;
}

.start-text {
  color: rgb(var(--v-theme-ink));
  font-weight: 700;
  opacity: 1;
}

.start-btn {
  color: var(--page-bg);
}

.start-card :deep(.v-field--focused .v-field__outline) {
  color: var(--page-bg);
  --v-field-border-opacity: 1;
}

.start-card :deep(.v-field input) {
  color: rgb(var(--v-theme-ink));
  caret-color: rgb(var(--v-theme-ink));
  text-align: center;
}
</style>
