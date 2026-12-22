/**
 * The entry `@doenet/doenetml`'s `doenetml-external-worker.js` is the
 * counterpart of, with its names: the viewer, with its workers loaded from
 * the `doenetml-worker/` directory served beside this bundle (this
 * package's build copies `cells-worker.js` and its WASM there, beside the
 * JavaScript core's `index.js`), not inlined in it. `@doenet/standalone`
 * imports this entry and re-points the workers with
 * `setExternalCoreWorkerUrl`; see `docs/switch-plan.md`.
 */
export * from "./index";
import {
    doenetGlobalConfig,
    hostProvidedCellsWorkerUrl,
    setCellsWorkerUrl,
} from "./global-config";

/**
 * Whether the host chose where the cells core's worker loads from before
 * this module evaluated, as `@doenet/doenetml`'s `hostProvidedWorkerUrl`
 * says of its core's: a bundle that re-points the workers leaves that
 * choice in force. The prototype runs documents only on the cells core, so
 * that is the worker it is about.
 */
export const hostProvidedWorkerUrl: boolean = hostProvidedCellsWorkerUrl;

/**
 * Load the workers from the directory of `workerUrl`, the JavaScript core's
 * worker (`…/doenetml-worker/index.js`), as `@doenet/doenetml`'s
 * `setExternalCoreWorkerUrl` does: that worker for the code editor's
 * language server, and the cells core's `cells-worker.js` beside it for the
 * documents (wrapped for a cross-origin URL, `setCellsWorkerUrl`).
 */
export function setExternalCoreWorkerUrl(workerUrl: string) {
    doenetGlobalConfig.doenetWorkerUrl = workerUrl;
    setCellsWorkerUrl(new URL("cells-worker.js", workerUrl).href);
}

// `workerPath` is held in a variable so Vite does not rewrite the `new URL`
// below as a build-time asset reference.
const workerPath = "./doenetml-worker/index.js";

/**
 * The JavaScript core's worker beside this bundle, as
 * `@doenet/doenetml`'s entry resolves it: or, where this module's URL has
 * no "beside" (a bundle evaluated from a `blob:` or `data:` URL, as the
 * iframe wrapper's tests load it), the origin-root `/doenetml-worker/`
 * against the document's base URL, which a `srcdoc` iframe inherits from
 * the page that embeds it. `null` if neither resolves: the defaults stay.
 */
export function workerUrlBesideBundle(
    moduleUrl: string,
    baseUri: string | undefined,
): string | null {
    try {
        return new URL(workerPath, moduleUrl).href;
    } catch {
        // No hierarchical URL to resolve against.
    }
    try {
        return new URL("/doenetml-worker/index.js", baseUri).href;
    } catch {
        return null;
    }
}

if (!hostProvidedWorkerUrl) {
    const beside = workerUrlBesideBundle(
        import.meta.url,
        typeof document === "undefined" ? undefined : document.baseURI,
    );
    if (beside !== null) {
        setExternalCoreWorkerUrl(beside);
    }
}
