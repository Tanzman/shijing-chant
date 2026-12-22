import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const projectRoot = fileURLToPath(new URL(".", import.meta.url));
const officialRoot = process.env.CHIMERA_OFFICIAL
  ? resolve(process.env.CHIMERA_OFFICIAL)
  : resolve(projectRoot, "../chimera-vocal-synth-main");
const officialSrc = resolve(officialRoot, "src");

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      "@chimera": officialSrc,
    },
    dedupe: ["react", "react-dom", "zustand", "three"],
  },
  server: {
    host: "127.0.0.1",
    port: 5317,
    strictPort: true,
    fs: {
      allow: [projectRoot, officialRoot],
    },
  },
  preview: {
    host: "127.0.0.1",
    port: 5318,
    strictPort: true,
  },
  build: {
    target: "es2022",
    sourcemap: true,
    rollupOptions: {
      input: resolve(projectRoot, "chant.html"),
    },
  },
});
