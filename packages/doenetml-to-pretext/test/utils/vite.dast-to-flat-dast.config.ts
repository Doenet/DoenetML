import { defineConfig } from "vite";
import { cellsWasmNotInlinedPlugin } from "../../../../scripts/vite-plugins";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    // The converter inlines the cells WASM itself (`src/cells-core.ts`); the
    // glue's own default URL would inline it a second time.
    plugins: [cellsWasmNotInlinedPlugin()],
    define: {
        // 2025-07-11: Needed to prevent React import errors for some reason...
        "process.env": "{}",
    },
    build: {
        outDir: "./dist/dast-to-flat-dast/",
        minify: false,
        sourcemap: true,
        lib: {
            entry: {
                index: "./dast-to-flat-dast.ts",
            },
            formats: ["es"],
        },
        rollupOptions: {
            // If we do `external: ["yargs"]` then we do not produce a portable JS file,
            // so only exclude node built-in modules
            external: ["fs", "path", "node:fs"],
        },
    },
});
