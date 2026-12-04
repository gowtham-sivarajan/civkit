import { defineConfig } from "vite";

export default defineConfig({
  clearScreen: false,
  server: {
    host: "127.0.0.1",
    port: 1420,
    strictPort: true,
  },
  build: {
    rollupOptions: { input: { main: "index.html", widget: "widget.html" } },
    target: "es2022",
    outDir: "dist",
    emptyOutDir: true,
  },
});
