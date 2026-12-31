/**
 * Copy the cells core's WebAssembly into the extension, at
 * `extension/build/doenetml-worker/cells_wasm_bg.wasm`.
 *
 * The extension hands it to the language server as a `data:` URL
 * (`initializationOptions.cellsWasmUrl`), because fetching is blocked inside
 * VS Code's web extension host. The server resolves names and reports
 * diagnostics on that core, through the core API, in its own thread.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const packageRoot = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "..",
);
const outDir = path.join(packageRoot, "extension/build/doenetml-worker");

// Emptied first: the whole folder is packaged, and an earlier build may have
// left the JavaScript core's worker in it.
fs.rmSync(outDir, { recursive: true, force: true });
fs.mkdirSync(outDir, { recursive: true });
fs.copyFileSync(
    path.resolve(
        packageRoot,
        "../doenetml-worker/dist-cells/cells_wasm_bg.wasm",
    ),
    path.join(outDir, "cells_wasm_bg.wasm"),
);
