/**
 * The cells core's wasm compiled once in the page, for every cells worker it
 * starts (each worker's `setWasmModule`). A worker that compiles its own
 * holds its own copy of the compiled code, about 9 MB; workers given one
 * module share it. Nothing here runs in a worker, and nothing is imported:
 * a host page loads this alone.
 */

/** The file name of the cells core's wasm, beside the worker's script. */
export const CELLS_WASM_FILE = "cells_wasm_bg.wasm";

const compiled = new Map<string, Promise<WebAssembly.Module>>();

/**
 * The cells core's wasm at `url`, compiled once per page: every call for the
 * same URL gets the same module. Streamed where the response allows it. A
 * failure is not kept, so a later call tries again, and a host that can't
 * compile it gives its workers nothing; they fetch their own.
 */
export function compileCellsWasm(
    url: string | URL,
): Promise<WebAssembly.Module> {
    const key = String(url);
    let module = compiled.get(key);
    if (!module) {
        module = (async () => {
            const response = await fetch(key);
            if (!response.ok) {
                throw Error(
                    `could not fetch the cells core's wasm: ${response.status}`,
                );
            }
            if (typeof WebAssembly.compileStreaming === "function") {
                try {
                    return await WebAssembly.compileStreaming(response.clone());
                } catch {
                    // A server that sends the wasm with another MIME type:
                    // compiled from its bytes instead.
                }
            }
            return WebAssembly.compile(await response.arrayBuffer());
        })();
        module.catch(() => compiled.delete(key));
        compiled.set(key, module);
    }
    return module;
}

/** The cells core's wasm beside a cells worker's script (`cells-worker.js`). */
export function cellsWasmUrlFor(workerUrl: string | URL): string {
    return new URL(CELLS_WASM_FILE, workerUrl).href;
}
