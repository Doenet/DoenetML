/**
 * The cells core's wasm compiled once in the page, for every cells worker a
 * document starts (the worker's `setWasmModule`). A worker that compiles its
 * own holds its own copy of the compiled code, about 9 MB; workers given one
 * module share it.
 *
 * `@doenet/doenetml-worker`'s `compileCellsWasm` (`src/sharedCellsWasm.ts`)
 * does the same, but its only entry is the worker's own bundle, which the
 * page should not load: this is that function, kept to the prototype.
 */
const compiled = new Map<string, Promise<WebAssembly.Module>>();

/**
 * The cells core's wasm at `url` (an `http(s):` or `data:` URL), compiled
 * once per page: every call for the same URL gets the same module, streamed
 * where the response allows it. A failure is not kept, so a later call tries
 * again.
 */
export function compileCellsWasm(url: string): Promise<WebAssembly.Module> {
    let module = compiled.get(url);
    if (!module) {
        module = (async () => {
            const response = await fetch(url);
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
        module.catch(() => compiled.delete(url));
        compiled.set(url, module);
    }
    return module;
}

/** How long a document waits for the page's compiled wasm before its worker
 * goes on to fetch its own. */
export const SHARE_WASM_TIMEOUT_MS = 10_000;

/**
 * Give `worker` the cells core's wasm compiled in the page from `wasmUrl`,
 * before its core is first instantiated. Resolves `true` when the worker took
 * it. Anything else (no URL, no `setWasmModule`, a fetch or compile that
 * fails or takes longer than `timeoutMs`, a worker that already instantiated
 * its own) resolves `false`, and the worker fetches the wasm beside itself,
 * as before. Never rejects.
 */
export async function shareCompiledWasm(
    // The document's worker through Comlink, whose type for an optional
    // method isn't a plain function; called as one.
    worker: { setWasmModule?: unknown },
    wasmUrl: string | null,
    timeoutMs = SHARE_WASM_TIMEOUT_MS,
): Promise<boolean> {
    if (!wasmUrl || typeof worker.setWasmModule !== "function") return false;
    if (typeof WebAssembly === "undefined") return false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
        const module = await Promise.race([
            compileCellsWasm(wasmUrl),
            new Promise<null>((resolve) => {
                timer = setTimeout(() => resolve(null), timeoutMs);
            }),
        ]);
        if (module === null) return false;
        const setWasmModule = worker.setWasmModule as (
            module: WebAssembly.Module,
        ) => Promise<boolean> | boolean;
        // Reflect.apply, not `.call`: on a Comlink proxy `.call` is a remote
        // property of its own.
        return (await Reflect.apply(setWasmModule, worker, [module])) === true;
    } catch {
        return false;
    } finally {
        clearTimeout(timer);
    }
}
