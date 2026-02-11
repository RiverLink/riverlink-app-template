import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import path from "path";

// https://v2.tauri.app/start/frontend/vite/
export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
  // Tauri v2: dev server は localhost:1420
  server: {
    port: 1420,
    strictPort: true,
  },
  // Tauri v2: env prefix
  envPrefix: ["VITE_", "TAURI_"],
  build: {
    // Tauri v2: Rust側のWebView用
    target: "esnext",
    outDir: "dist",
  },
});
