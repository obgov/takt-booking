import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import tailwind from "@tailwindcss/vite";
export default defineConfig({
  plugins: [vue(), tailwind()],
  publicDir: false,
  build: {
    outDir: "public/build",
    rollupOptions: {
      input: "resources/js/app.ts",
      output: { entryFileNames: "app.js", assetFileNames: "style.[ext]" },
    },
  },
});
