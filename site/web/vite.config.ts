import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  plugins: [vue()],
  // Served from https://<user>.github.io/tux-pdf/
  base: "/tux-pdf/",
  server: {
    // Example sources are imported from ../wasm with ?raw.
    fs: { allow: [".."] },
  },
});
