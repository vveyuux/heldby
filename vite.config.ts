import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  // macOS 14.5, the oldest one: older targets turn light-dark() into something that ignores a theme set by hand.
  build: { cssTarget: 'safari17.5' },
  server: { port: 1420, strictPort: true, watch: { ignored: ['**/src-tauri/**'] } },
})
