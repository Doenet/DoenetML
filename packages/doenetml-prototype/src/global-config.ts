if (typeof window === "undefined") {
    // @ts-ignore
    globalThis.window = globalThis;
}

/**
 * The keys of the page-wide `window.doenetGlobalConfig` that the prototype
 * reads. The object is shared: `@doenet/doenetml` keeps its own keys on it
 * (`packages/doenetml/src/global-config.ts`), and the editor the prototype
 * runs inside comes from that package, so both modules evaluate on one page.
 */
type SharedGlobalConfig = {
    doenetWorkerUrl?: string;
    doenetCellsWorkerUrl?: string | null;
    [key: string]: unknown;
};

/**
 * The page-wide config object: `window.doenetGlobalConfig` when a host, or
 * `@doenet/doenetml`, already created one, a fresh object otherwise. Adopted
 * rather than replaced, as `@doenet/doenetml` does, so neither package
 * overwrites what the other (or the host) put there, whichever evaluates
 * first.
 */
const sharedConfig: SharedGlobalConfig = (() => {
    const existing = (window as any).doenetGlobalConfig;
    if (typeof existing === "object" && existing !== null) {
        return existing;
    }
    return {};
})();
// We want this to be available in the global scope
(window as any).doenetGlobalConfig = sharedConfig;

/**
 * Whether the cells worker's URL was chosen before this module evaluated: by
 * the host page, or by an earlier copy of the prototype on the page. A
 * bundle that re-points the worker (as `@doenet/standalone` re-points the
 * JavaScript core's to a version-pinned copy beside itself) should leave
 * that choice in force, as it does for `@doenet/doenetml`'s
 * `hostProvidedWorkerUrl`.
 */
export const hostProvidedCellsWorkerUrl: boolean =
    typeof sharedConfig.doenetCellsWorkerUrl === "string";
if (!hostProvidedCellsWorkerUrl) {
    sharedConfig.doenetCellsWorkerUrl = getWorkerUrl("cells-worker.js");
}

/**
 * Global configuration for the prototype, read through to the page-wide
 * `window.doenetGlobalConfig`.
 */
export const doenetGlobalConfig = {
    /**
     * The JavaScript core's worker, which the prototype's code editor hands
     * to its language server. Read from the shared config when a host or
     * `@doenet/doenetml` set one, and otherwise the origin's
     * `/doenetml-worker/index.js`. The default is not written to the shared
     * object: `@doenet/doenetml` would read a URL already there as the
     * host's choice (`hostProvidedWorkerUrl`) and skip resolving its own.
     */
    get doenetWorkerUrl(): string {
        return typeof sharedConfig.doenetWorkerUrl === "string"
            ? sharedConfig.doenetWorkerUrl
            : getWorkerUrl();
    },
    set doenetWorkerUrl(url: string) {
        sharedConfig.doenetWorkerUrl = url;
    },
    /**
     * The cells core's own worker, which starts without the other two cores
     * (ADR 0020 in `packages/cells-core`); `null` in a build that has no
     * cells core. Set it with `setCellsWorkerUrl` to load it from elsewhere.
     */
    get doenetCellsWorkerUrl(): string | null {
        return sharedConfig.doenetCellsWorkerUrl ?? null;
    },
    set doenetCellsWorkerUrl(url: string | null) {
        sharedConfig.doenetCellsWorkerUrl = url;
    },
    /**
     * The cells core's wasm for the worker in force, which the page compiles
     * once for all its documents (`../cells-wasm.ts`): what this bundle
     * recorded with that worker (`setCellsWorkerUrl` records the real URL
     * behind a cross-origin bootstrap, and the single-file entry its inline
     * wasm), else `cells_wasm_bg.wasm` beside a worker URL that has a place
     * (not a `blob:` URL); `null` when neither is known, and the worker
     * fetches its own.
     */
    get doenetCellsWasmUrl(): string | null {
        const workerUrl = sharedConfig.doenetCellsWorkerUrl ?? null;
        if (!workerUrl) return null;
        if (recordedWasm?.workerUrl === workerUrl) return recordedWasm.wasmUrl;
        return wasmBeside(workerUrl);
    },
};

/** The cells wasm this bundle chose along with the cells worker it chose. */
let recordedWasm: { workerUrl: string; wasmUrl: string } | null = null;

/**
 * Record that the cells worker at `workerUrl` is to be given the wasm at
 * `wasmUrl` (`doenetGlobalConfig.doenetCellsWasmUrl`).
 */
export function recordCellsWasmUrl(workerUrl: string, wasmUrl: string) {
    recordedWasm = { workerUrl, wasmUrl };
}

/** `cells_wasm_bg.wasm` beside `workerUrl`, or `null` for a URL with no
 * place beside it (a `blob:` or `data:` URL, or one that doesn't parse). */
function wasmBeside(workerUrl: string): string | null {
    try {
        const url = new URL(workerUrl, self.location.href);
        if (url.protocol !== "http:" && url.protocol !== "https:") return null;
        return new URL("cells_wasm_bg.wasm", url).href;
    } catch {
        return null;
    }
}

/**
 * The bootstrap Blob URL `setCellsWorkerUrl` created for the URL in force, so
 * a later call can revoke it; `null` while that URL needs no wrapper.
 */
let ownedBootstrapUrl: string | null = null;

/**
 * Load the cells core's worker from `workerUrl`, for documents loaded after
 * this call. A bundle that serves `cells-worker.js` (and the
 * `cells_wasm_bg.wasm` the worker fetches from beside itself) somewhere other
 * than the page's `/doenetml-worker/` calls this, as `@doenet/standalone`
 * calls `@doenet/doenetml`'s `setExternalCoreWorkerUrl` for the JavaScript
 * core's.
 *
 * A cross-origin URL (a CDN) can't start a worker directly, so it is wrapped
 * in a same-origin classic-worker bootstrap that `importScripts()` it, as
 * `setExternalCoreWorkerUrl` does. The bootstrap records the real URL in
 * `self.__doenetWorkerScriptUrl`, where the worker looks for its WASM
 * (`resolveWasmInput` in `@doenet/doenetml-worker`).
 */
export function setCellsWorkerUrl(workerUrl: string) {
    const bootstrapUrl = isSameOrigin(workerUrl)
        ? null
        : URL.createObjectURL(
              new Blob(
                  [
                      `self.__doenetWorkerScriptUrl = ${JSON.stringify(workerUrl)};` +
                          `importScripts(${JSON.stringify(workerUrl)});`,
                  ],
                  { type: "text/javascript" },
              ),
          );
    if (ownedBootstrapUrl !== null) {
        URL.revokeObjectURL(ownedBootstrapUrl);
    }
    ownedBootstrapUrl = bootstrapUrl;
    doenetGlobalConfig.doenetCellsWorkerUrl = bootstrapUrl ?? workerUrl;
    const wasmUrl = wasmBeside(workerUrl);
    if (wasmUrl !== null) {
        recordCellsWasmUrl(bootstrapUrl ?? workerUrl, wasmUrl);
    }
}

/**
 * Is `url` same-origin with the realm that loaded this bundle? Blob and data
 * URLs are same-origin to their realm. When it can't be told, assume so and
 * let `new Worker` try the URL directly.
 */
function isSameOrigin(url: string): boolean {
    try {
        const u = new URL(url, self.location.href);
        if (u.protocol === "blob:" || u.protocol === "data:") {
            return true;
        }
        return u.origin === self.location.origin;
    } catch {
        return true;
    }
}

/**
 * Attempt to resolve the URL of a doenet worker. This function falls back
 * to `doenet.org` if an error is thrown.
 * @returns
 */
function getWorkerUrl(file = "index.js") {
    try {
        return new URL(
            `/doenetml-worker/${file}`,
            window?.location?.href || "https://doenet.org",
        ).href;
    } catch (e) {
        // `window.location.href` may not be a valid URL. For example, in an iframe it
        // could be `about:srcdoc`.
        return `https://doenet.org/doenetml-worker/${file}`;
    }
}
