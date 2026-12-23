import { PluginOption, defineConfig } from "vite";
import dts from "vite-plugin-dts";
import { visualizer } from "rollup-plugin-visualizer";
import { cellsWasmNotInlinedPlugin } from "../../scripts/vite-plugins";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [
        dts({ rollupTypes: true }),
        visualizer() as PluginOption,
        // The cells core's WebAssembly is the host's to serve
        // (`initializationOptions.cellsWasmUrl`), never inlined here.
        cellsWasmNotInlinedPlugin(),
    ],
    build: {
        minify: true,
        sourcemap: true,
        lib: {
            entry: "./src/index.ts",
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
