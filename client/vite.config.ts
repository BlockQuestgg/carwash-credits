import { defineConfig } from "vite";
import { nodePolyfills } from "vite-plugin-node-polyfills";
import wasm from "vite-plugin-wasm";
import topLevelAwait from "vite-plugin-top-level-await";
import tailwindcss from "@tailwindcss/vite";

export default defineConfig({
  plugins: [
    nodePolyfills({ globals: { Buffer: true, global: true, process: true } }),
    wasm(),
    topLevelAwait(),
    tailwindcss(),
  ],
  build: {
    target: "esnext",
  },
  optimizeDeps: {
    exclude: ["carwash-client"],
  },
});
