export * from "./index";
import {
    doenetGlobalConfig,
    hostProvidedCellsWorkerUrl,
    recordCellsWasmUrl,
} from "./global-config";
// The cells core's worker, which runs the documents. It locates its WASM at run
// time, but a worker booted from a blob URL has no URL to locate anything
// against, so this single-file entry supplies it up front via
// `self.__doenetCellsWasmUrl` (see the loading ladder in
// @doenet/doenetml-worker's src/wasmLoading.ts). The `?url&inline` query makes
// Vite hand the asset over as a `data:` URL on a dev server as well as in the
// library build (`?url` routes a `.wasm` file through the asset pipeline,
// `&inline` forces inlining), so every worker booted from this entry decodes the
// bytes in place and never fetches. The language server runs the same WASM
// (`doenetGlobalConfig.doenetCellsWasmUrl`).
// @ts-ignore
import cellsWorkerSource from "@doenet/doenetml-worker/dist-cells/cells-worker.js?raw";
// @ts-ignore
import cellsWasmUrl from "@doenet/doenetml-worker/dist-cells/cells_wasm_bg.wasm?url&inline";

// A host that chose a cells worker before this module evaluated keeps it
// (`hostProvidedCellsWorkerUrl`), as the code-split entry does.
if (!hostProvidedCellsWorkerUrl) {
    const cellsWorkerUrl = URL.createObjectURL(
        new Blob(
            [
                `self.__doenetCellsWasmUrl = ${JSON.stringify(cellsWasmUrl)};\n`,
                cellsWorkerSource,
            ],
            { type: "application/javascript" },
        ),
    );
    doenetGlobalConfig.doenetCellsWorkerUrl = cellsWorkerUrl;
    // The page compiles the inline wasm once for every document's worker.
    recordCellsWasmUrl(cellsWorkerUrl, cellsWasmUrl);
}
