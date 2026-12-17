import { defineConfig } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import {
    cellsWasmNotInlinedPlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";
import { version as standaloneVersion } from "../standalone/package.json";

// Build the cells core's own worker (cells-worker.js) and its WASM into
// dist-cells/, not dist/ (ADR 0020 in packages/cells-core). Packages that
// publish the worker copy all of dist/, and nothing they ship runs a cells
// core. Pages that do (the prototype's, the benchmarks') serve dist-cells/
// at the same URL as dist/, so the worker fetches its WASM from beside it,
// as the other worker does (src/wasmLoading.ts).
export default defineConfig({
    plugins: [
        suppressLogPlugin(),
        cellsWasmNotInlinedPlugin(),
        viteStaticCopy({
            targets: [
                {
                    src: "../cells-core/pkg/cells_wasm_bg.wasm",
                    dest: "./",
                },
            ],
        }),
    ],
    base: "./",
    define: {
        // As in the IIFE build: the last-resort WASM URL (unused for the
        // cells core's, which only its own directory serves).
        __DOENET_STANDALONE_VERSION__: JSON.stringify(standaloneVersion),
    },
    build: {
        outDir: "dist-cells",
        minify: true,
        sourcemap: true,
        lib: {
            entry: "../doenetml-core/src/cells/worker.ts",
            fileName: () => "cells-worker.js",
            formats: ["iife"],
            name: "doenetmlCellsWorker",
        },
    },
    esbuild: { legalComments: "none" },
});
