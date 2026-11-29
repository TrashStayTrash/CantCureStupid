import { createApp } from "vue";
import { createVuetify } from 'vuetify'
import * as components from 'vuetify/components'
import * as directives from 'vuetify/directives'
import 'vuetify/styles'
import '@mdi/font/css/materialdesignicons.css'
import App from "./App.vue";
import { createPinia } from 'pinia'

const vuetify = createVuetify({
  components,
  directives,
  // The only place where colors are written: components use these names (`color="tile"`, `rgb(var(--v-theme-ink))`).
  theme: {
    defaultTheme: 'dark',
    themes: {
      dark: {
        colors: {
          background: '#2a3744',
          primary: '#81b64c',
          tile: '#4a5866',
          'chart-panel': '#1f1f1f',
          ink: '#000000',
        },
      },
    },
  },
  // One place for the props that were repeated on every field / card.
  defaults: {
    VCard: { border: true, flat: true },
    VTextField: { density: 'compact', hideDetails: 'auto' },
    VSelect: { density: 'compact', hideDetails: 'auto' },
    VCheckbox: { density: 'compact', hideDetails: true },
    VSwitch: { hideDetails: true },
  },
})

createApp(App).use(createPinia()).use(vuetify).mount("#app");
