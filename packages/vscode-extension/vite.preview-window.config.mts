import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
import { ignoreWireitCachesPlugin } from "../../scripts/vite-plugins";
import { noJsCorePlugin } from "../../scripts/published-build-guard";
const __dirname = path.dirname(fileURLToPath(import.meta.url));

// https://vitejs.dev/config/
export default defineConfig({
    plugins: [ignoreWireitCachesPlugin(), react(), noJsCorePlugin()],
    root: "./src/preview-window",
    base: "./",
    build: {
        outDir: path.join(__dirname, "extension", "build", "preview-window"),
        // It is outside `root`, so Vite would leave an earlier build's files,
        // which would then be packaged.
        emptyOutDir: true,
        rollupOptions: {
            output: {
                entryFileNames: `assets/[name].js`,
                chunkFileNames: `assets/[name].js`,
                assetFileNames: `assets/[name].[ext]`,
            },
        },
    },
});
