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
    /**
     * Counts the loads started (`setSourceAndStartWorker`). A load holds
     * the count it started at, and once another has started it is stale:
     * it makes no further calls of the worker, and what it already asked
     * for (its flat DAST, its diagnostics, its reports to the host) is
     * dropped, so it cannot overwrite the newer load's.
     */
    loadGeneration: number;
    /** The load whose failure the host was last told of
     * (`coreStartFailedCallback`), so it hears once a load. */
    startFailureReportedFor?: number;
    /** The diagnostics last handed to `setDiagnosticsCallback`, as JSON,
     * and the source they were of: an action reports them again only when
     * they change. */
    diagnosticsSent?: { json: string; source: string };
};

export function createDoenetInstance(
    host: HostSettings = defaultHost,
): DoenetInstance {
    return { host, loadGeneration: 0 };
}

/** Whether the load that started at `generation` has been overtaken by
 * another; a call with no generation is never stale. */
export function isStaleLoad(instance: DoenetInstance, generation?: number) {
    return generation !== undefined && generation !== instance.loadGeneration;
}

/** End the instance's worker, if it has one; a later load starts another. */
export function terminateWorker(instance: DoenetInstance) {
    instance.terminate?.();
    instance.worker = undefined;
    instance.terminate = undefined;
}
