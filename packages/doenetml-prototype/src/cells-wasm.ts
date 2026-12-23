/**
 * The cells core's wasm compiled once in the page, for every cells worker a
 * document starts (the worker's `setWasmModule`). A worker that compiles its
 * own holds its own copy of the compiled code, about 9 MB; workers given one
 * module share it. `compileCellsWasm` is `@doenet/doenetml-worker`'s small
 * entry of its own (no imports), not the worker's bundle.
 */
import { compileCellsWasm } from "@doenet/doenetml-worker/sharedCellsWasm.js";

export { compileCellsWasm };

/** The key on the topmost same-origin window of the modules compiled there. */
const PAGE_MODULES_KEY = "__doenetCellsWasmModules";

/**
 * The compiled modules shared by every same-origin realm of the page: kept on
 * the topmost window this realm can reach, since a host puts each viewer in
 * its own iframe and `compileCellsWasm`'s cache is one realm's. Only finished
 * modules are kept: a promise of an iframe since removed might never settle.
 * A module compiled in another realm posts to a worker as well (one agent
 * cluster). `null` when no window is reachable.
 */
function pageModules(): Map<string, WebAssembly.Module> | null {
    if (typeof window === "undefined") return null;
    let top: Window = window;
    try {
        while (top.parent !== top) {
            const parent = top.parent;
            // Throws for a cross-origin parent.
            void parent.location.href;
            top = parent;
        }
    } catch {
        // `top` is the topmost same-origin window.
    }
    const holder = top as unknown as Record<string, unknown>;
    const existing = holder[PAGE_MODULES_KEY];
    if (existing instanceof Map) return existing;
    // A Map of another realm fails `instanceof`; any map-like one will do.
    if (
        existing &&
        typeof (existing as Map<string, unknown>).get === "function" &&
        typeof (existing as Map<string, unknown>).set === "function"
    ) {
        return existing as Map<string, WebAssembly.Module>;
    }
    const modules = new Map<string, WebAssembly.Module>();
    holder[PAGE_MODULES_KEY] = modules;
    return modules;
}

/**
 * The cells wasm at `url` compiled once for the page's same-origin realms:
 * the module another realm already compiled, or this realm's compile, kept
 * for the others.
 */
export async function compilePageCellsWasm(
    url: string,
): Promise<WebAssembly.Module> {
    let modules: Map<string, WebAssembly.Module> | null = null;
    try {
        modules = pageModules();
        const shared = modules?.get(url);
        if (shared) return shared;
    } catch {
        modules = null;
    }
    const module = await compileCellsWasm(url);
    try {
        modules?.set(url, module);
    } catch {
        // A holder that went away: this realm keeps its own.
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
            compilePageCellsWasm(wasmUrl),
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
