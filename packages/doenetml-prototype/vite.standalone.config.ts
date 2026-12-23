import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import * as path from "node:path";
import { createRequire } from "node:module";
import postcssConfig from "./postcss.config.js";
import { scopeToContainer } from "./standalone/scope-to-container";
import { modernFonts } from "./standalone/modern-fonts";
import { version } from "./package.json";
import {
    cellsWasmNotInlinedPlugin,
    forceEsbuildMinifyPlugin,
    suppressLogPlugin,
} from "../../scripts/vite-plugins";

const require = createRequire(import.meta.url);

// Build the prototype for a host page (standalone/index.tsx) into
// dist-standalone/: an ES module with React in it, and the editor in a
// chunk beside it, loaded when an editor is drawn; its stylesheet scoped to
// its containers, and the cells core's worker and WebAssembly beside it in
// doenetml-worker/, where the script starts the worker from.
export default defineConfig({
    base: "./",
    plugins: [
        react(),
        cellsWasmNotInlinedPlugin(),
        viteStaticCopy({
            targets: [
                {
                    src: path.join(
                        require.resolve("@doenet/doenetml-worker/dist-cells/cells-worker.js"),
                        "../{cells-worker.js,cells-worker.js.map,cells_wasm_bg.wasm}",
                    ),
                    dest: "doenetml-worker/",
                },
            ],
        }),
        suppressLogPlugin(),
        // Vite does not minify a library build; esbuild does, and writes
        // the script in ASCII, so it parses whatever charset it is served
        // with (as @doenet/standalone's).
        forceEsbuildMinifyPlugin(),
    ],
    css: {
        postcss: {
            plugins: [
                ...postcssConfig.plugins,
                modernFonts(),
                scopeToContainer(),
            ],
        },
    },
    define: {
        DOENETML_VERSION: JSON.stringify(version),
        "process.env.NODE_ENV": JSON.stringify("production"),
    },
    build: {
        outDir: "dist-standalone",
        minify: true,
        sourcemap: true,
        lib: {
            entry: "./standalone/index.tsx",
            name: "DoenetPrototypeStandalone",
            // An ES module, which the iframe wrapper loads it as (a
            // `<script type="module">`), as `@doenet/standalone`'s: an IIFE
            // can't split off the editor's chunk (`standalone/editor.tsx`),
            // which a page that only shows documents never loads.
            formats: ["es"],
            fileName: () => "doenet-standalone.js",
            cssFileName: "style",
        },
    },
});
