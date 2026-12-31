import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import * as path from "node:path";
import * as fs from "node:fs";
import { createHash } from "node:crypto";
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

const cellsDist = path.dirname(
    require.resolve("@doenet/doenetml-worker/dist-cells/cells-worker.js"),
);

const editorDist = path.dirname(require.resolve("@doenet/doenetml-editor"));

const CELLS_FILES = ["cells-worker.js", "cells_wasm_bg.wasm"];

/**
 * Eight characters of the hash of the cells worker and its wasm, as Vite
 * names a chunk, for the directory the bundle loads them from, so a host
 * can serve them `immutable`. Their own names in it keep the worker's
 * fallback, the wasm beside itself, the URL the page compiles; `null` when
 * they aren't built.
 */
function cellsHash(): string | null {
    const hash = createHash("sha256");
    for (const name of CELLS_FILES) {
        const file = path.join(cellsDist, name);
        if (!fs.existsSync(file)) return null;
        hash.update(fs.readFileSync(file));
    }
    return hash.digest("base64url").slice(0, 8);
}
const cellsDir = cellsHash();
const cellsWorkerFile = cellsDir
    ? `${cellsDir}/cells-worker.js`
    : "cells-worker.js";
const cellsWasmFile = cellsDir
    ? `${cellsDir}/cells_wasm_bg.wasm`
    : "cells_wasm_bg.wasm";

// Build the prototype for a host page (standalone/index.tsx) into
// dist-standalone/: an ES module with React in it, and the editor in a
// chunk beside it, loaded when an editor is drawn; its stylesheet scoped to
// its containers, and the cells core's worker and WebAssembly beside it in
// doenetml-worker/<hash>/, where the script starts the worker from (a
// directory named by their content, `cellsHash`), and in doenetml-worker/
// as before, for a host that names them.
export default defineConfig({
    base: "./",
    plugins: [
        react(),
        cellsWasmNotInlinedPlugin(),
        viteStaticCopy({
            targets: [
                {
                    src: path.join(
                        cellsDist,
                        "{cells-worker.js,cells-worker.js.map,cells_wasm_bg.wasm}",
                    ),
                    dest: "doenetml-worker/",
                },
                ...(cellsDir
                    ? [
                          {
                              src: path.join(
                                  cellsDist,
                                  "{cells-worker.js,cells-worker.js.map,cells_wasm_bg.wasm}",
                              ),
                              dest: `doenetml-worker/${cellsDir}/`,
                          },
                      ]
                    : []),
                // Open Sans, which `style.css` loads from beside itself.
                {
                    src: path.join(editorDist, "fonts/files/*.woff2"),
                    dest: "fonts/files/",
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
        CELLS_WORKER_FILE: JSON.stringify(cellsWorkerFile),
        CELLS_WASM_FILE: JSON.stringify(cellsWasmFile),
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
