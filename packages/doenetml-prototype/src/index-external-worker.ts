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

/** The worker directory beside this bundle, or `null` where this module's
 * URL has none (a `blob:` or `data:` URL): the defaults then stay. */
function workerUrlBesideBundle(): string | null {
    try {
        return new URL(workerPath, import.meta.url).href;
    } catch {
        return null;
    }
}

if (!hostProvidedWorkerUrl) {
    const beside = workerUrlBesideBundle();
    if (beside !== null) {
        setExternalCoreWorkerUrl(beside);
    }
}
