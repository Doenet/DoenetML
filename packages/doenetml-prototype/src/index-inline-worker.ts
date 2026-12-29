export * from "./index";
import {
    doenetGlobalConfig,
    hostProvidedCellsWorkerUrl,
    recordCellsWasmUrl,
} from "./global-config";
// @ts-ignore
import workerSource from "@doenet/doenetml-worker/index.js?raw";
// The worker locates its WASM at run time, but a worker booted from a blob
// URL has no URL to locate anything against — so this single-file entry
// supplies it up front via `self.__doenetWorkerWasmUrl` (see the loading
// ladder in @doenet/doenetml-worker's src/wasmLoading.ts). The `?url&inline`
// query makes Vite hand the asset over as a `data:` URL on a dev server as
// well as in the library build (`?url` routes a `.wasm` file through the
// asset pipeline, `&inline` forces inlining), so every worker booted from
// this entry decodes the bytes in place and never fetches.
// @ts-ignore
import wasmUrl from "@doenet/doenetml-worker/lib_doenetml_worker_bg.wasm?url&inline";
// The cells core's worker, which runs the documents, and its WASM, inlined
// the same way. Its WASM goes in `self.__doenetCellsWasmUrl`, the cells
// file's step 1 of the same ladder.
// @ts-ignore
import cellsWorkerSource from "@doenet/doenetml-worker/dist-cells/cells-worker.js?raw";
// @ts-ignore
import cellsWasmUrl from "@doenet/doenetml-worker/dist-cells/cells_wasm_bg.wasm?url&inline";

/**
 * A blob URL for a classic worker whose script is `source`, with `global`
 * set to `wasmDataUrl` before it runs. This way we don't need to load any
 * other files.
 */
function inlineWorkerUrl(
    global: string,
    wasmDataUrl: string,
    source: string,
): string {
    return URL.createObjectURL(
        new Blob(
            [`self.${global} = ${JSON.stringify(wasmDataUrl)};\n`, source],
            { type: "application/javascript" },
        ),
    );
}

// The JavaScript core's worker, which the code editor's language server
// runs.
doenetGlobalConfig.doenetWorkerUrl = inlineWorkerUrl(
    "__doenetWorkerWasmUrl",
    wasmUrl,
    workerSource,
);
// A host that chose a cells worker before this module evaluated keeps it
// (`hostProvidedCellsWorkerUrl`), as the code-split entry does.
if (!hostProvidedCellsWorkerUrl) {
    const cellsWorkerUrl = inlineWorkerUrl(
        "__doenetCellsWasmUrl",
        cellsWasmUrl,
        cellsWorkerSource,
    );
    doenetGlobalConfig.doenetCellsWorkerUrl = cellsWorkerUrl;
    // The page compiles the inline wasm once for every document's worker.
    recordCellsWasmUrl(cellsWorkerUrl, cellsWasmUrl);
}
