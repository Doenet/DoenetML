// Builds the 0.7 viewer's embed (index.tsx) into dist/, with the JavaScript
// core's worker beside it.
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { viteStaticCopy } from "vite-plugin-static-copy";
import {
    forceEsbuildMinifyPlugin,
    prefigureDynamicImportIgnorePlugin,
} from "../../../../scripts/vite-plugins";
import { legacyWorkerTargets } from "../../../../scripts/worker-files";

export default defineConfig({
    root: __dirname,
    base: "./",
    plugins: [
        react(),
        viteStaticCopy({ targets: legacyWorkerTargets("doenetml-worker/") }),
        prefigureDynamicImportIgnorePlugin(),
        forceEsbuildMinifyPlugin(),
    ],
    define: {
        "process.env.NODE_ENV": '"production"',
        // English alone, as the page serves no other catalogs.
        __DOENET_CODE_SPLIT_CATALOGS__: "false",
    },
    build: {
        outDir: "dist",
        emptyOutDir: true,
        minify: false,
        assetsInlineLimit: 0,
        lib: {
            entry: { "doenet-standalone": "./index.tsx" },
            cssFileName: "style",
            formats: ["es"],
        },
        rollupOptions: { output: { chunkFileNames: "[name]-[hash].js" } },
    },
});
