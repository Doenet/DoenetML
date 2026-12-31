import { PluginOption, defineConfig } from "vite";
import { visualizer } from "rollup-plugin-visualizer";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
import dts from "vite-plugin-dts";
import { noJsCorePlugin } from "../../scripts/published-build-guard";
const __dirname = path.dirname(fileURLToPath(import.meta.url));

// https://vitejs.dev/config/
export default defineConfig({
    plugins: [
        dts({ rollupTypes: true, exclude: ["./src/preview-window/**/*"] }),
        visualizer() as PluginOption,
        noJsCorePlugin(),
    ],
    base: "./",
    build: {
        outDir: path.join(__dirname, "extension", "build", "language-server"),
        minify: true,
        sourcemap: true,
        lib: {
            entry: "./src/language-server/index.ts",
            name: "DoenetLanguageServer",
            formats: ["iife"],
        },
        rollupOptions: {
            output: {
                entryFileNames: `[name].js`,
                chunkFileNames: `[name].js`,
                assetFileNames: `[name].[ext]`,
            },
        },
    },
});
