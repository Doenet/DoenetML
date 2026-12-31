/**
 * The entry `@doenet/doenetml-legacy`'s `doenetml-external-worker.js` is the
 * counterpart of, with its names: the viewer, with its worker loaded from
 * the `doenetml-worker/` directory served beside this bundle (this
 * package's build copies `cells-worker.js` and its WASM there), not inlined
 * in it. `@doenet/standalone` imports this entry and re-points the worker with
 * `setExternalCoreWorkerUrl`; see `docs/switch-plan.md`.
 */
export * from "./index";
import { hostProvidedCellsWorkerUrl, setCellsWorkerUrl } from "./global-config";

/**
 * Whether the host chose where the cells core's worker loads from before
 * this module evaluated, as `@doenet/doenetml-legacy`'s `hostProvidedWorkerUrl`
 * says of its core's: a bundle that re-points the workers leaves that
 * choice in force. The prototype runs documents only on the cells core, so
 * that is the worker it is about.
 */
export const hostProvidedWorkerUrl: boolean = hostProvidedCellsWorkerUrl;

/**
 * Load the cells core's worker, `cells-worker.js`, from the directory of
 * `workerUrl` (wrapped for a cross-origin URL, `setCellsWorkerUrl`). Hosts call
 * this with the URL they give `@doenet/doenetml-legacy`'s function of the same name,
 * `…/doenetml-worker/index.js`, so only its directory counts. It leaves the
 * page's `doenetGlobalConfig.doenetWorkerUrl` alone: that is the JavaScript
 * core's, for a copy of `@doenet/doenetml-legacy` on the same page.
 */
export function setExternalCoreWorkerUrl(workerUrl: string) {
    setCellsWorkerUrl(new URL("cells-worker.js", workerUrl).href);
}

// `workerPath` is held in a variable so Vite does not rewrite the `new URL`
// below as a build-time asset reference.
const workerPath = "./doenetml-worker/cells-worker.js";

/**
 * The cells core's worker beside this bundle: or, where this module's URL has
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
        return new URL("/doenetml-worker/cells-worker.js", baseUri).href;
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
        setCellsWorkerUrl(beside);
    }
}
