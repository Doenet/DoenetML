import type * as Comlink from "comlink";
import type { DoenetCoreWorker } from "@doenet/doenetml-worker";
import type { HostSettings } from "../host";
import { defaultHost } from "../host";

/** The cells core's worker, wrapped in Comlink. */
export type CoreWorker = Comlink.Remote<DoenetCoreWorker>;

/**
 * What one document on the page holds besides its Redux state: the
 * settings and callbacks of its host, and its core's worker. Neither is
 * serializable, so neither goes in the store; each store has one of these
 * (`createDoenetStore`), which its thunks get as their `extra` argument.
 * Two `DoenetML`s on one page so share nothing.
 */
export type DoenetInstance = {
    /** The host's attempt and callbacks; `PageViewer` puts the latest here. */
    host: HostSettings;
    /** The core's worker, once a load has started one (`_loadWorker`). */
    worker?: CoreWorker;
    /** Ends the worker's thread; none for a worker this did not start. */
    terminate?: () => void;
};

export function createDoenetInstance(
    host: HostSettings = defaultHost,
): DoenetInstance {
    return { host };
}

/** End the instance's worker, if it has one; a later load starts another. */
export function terminateWorker(instance: DoenetInstance) {
    instance.terminate?.();
    instance.worker = undefined;
    instance.terminate = undefined;
}
