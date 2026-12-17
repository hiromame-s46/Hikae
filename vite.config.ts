import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// https://v2.tauri.app/start/frontend/vite/
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    // macOS 12+ の WKWebView (Safari 15) と WebView2 (Chromium) が対象
    target: ["es2022", "safari15", "chrome105"],
    sourcemap: false,
  },
});
