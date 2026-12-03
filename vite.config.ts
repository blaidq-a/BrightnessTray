import { defineConfig } from "vite";

export default defineConfig({
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: {
    rollupOptions: {
      input: { flyout: "flyout.html", settings: "settings.html", osd: "osd.html" },
    },
  },
});
