import * as Comlink from "comlink";
import type { DoenetCoreWorker } from "@doenet/doenetml-worker";
import { doenetGlobalConfig } from "../global-config";
import type { CoreWorker } from "./instance";

/**
 * How a document gets its cells core, as `DoenetViewer`'s `createCoreWorker`
 * (`@doenet/doenetml-legacy`'s `docUtils.ts`) gets its JavaScript core (#1466):
 *
 * 1. a port the host page hands over (`createExternalCoreWorkerPort`), whose
 *    far end the host forwards to a worker it shares among iframes;
 * 2. with `useSharedCoreWorker`, a core on a worker this page shares among
 *    its documents (`createCore`, up to `sharedCoreWorkerMaxCores` each);
 * 3. otherwise a worker of its own.
 *
 * Cores sharing a worker share its one wasm instance, so they share its
 * compiled module and memory too; a trap in one resets the instance and
 * ends the others' documents with it (`CellsSession._checkInstance`).
 */
export type CoreWorkerHandle = {
    worker: CoreWorker;
    /** End the core; `suspectWedge` when it stopped answering, so a shared
     * worker it ran on takes no more cores. */
    terminate: (suspectWedge?: boolean) => void;
    /** Whether to give the worker the wasm the page compiles, before
     * `initialize`: not one the host lends. A shared worker that already has
     * its instance keeps it. */
    takesWasm: boolean;
};

type PortProvider = (options?: { core?: "cells" }) => {
    port: MessagePort;
    destroy: (suspectWedge?: boolean) => void;
} | null;

/** The keys of the page-wide config, shared with `@doenet/doenetml-legacy`, that
 * choose how cores are hosted. */
type PoolConfig = {
    createExternalCoreWorkerPort?: PortProvider;
    useSharedCoreWorker?: boolean;
    sharedCoreWorkerMaxCores?: number;
};

/** As `@doenet/doenetml-legacy`'s default. */
const DEFAULT_MAX_CORES = 12;

type SharedHost = {
    url: string;
    worker: Worker;
    remote: Comlink.Remote<{
        createCore(port: MessagePort): Promise<number>;
        destroyCore(id: number): Promise<void>;
    }>;
    liveCores: number;
    quarantined: boolean;
};

const sharedHosts: SharedHost[] = [];

function poolConfig(): PoolConfig {
    return ((window as any).doenetGlobalConfig ?? {}) as PoolConfig;
}

function cellsWorkerUrl(): string {
    const url = doenetGlobalConfig.doenetCellsWorkerUrl;
    if (!url) {
        throw Error(
            "The viewer needs the cells core's worker (doenetml-worker/index.js), which this build does not provide",
        );
    }
    return url;
}

/** Take no more cores on `host`, and end it once it holds none. */
function quarantine(host: SharedHost) {
    host.quarantined = true;
    if (host.liveCores > 0) return;
    host.worker.terminate();
    const index = sharedHosts.indexOf(host);
    if (index !== -1) sharedHosts.splice(index, 1);
}

function wrapPort(
    port: MessagePort,
    destroy: (suspectWedge?: boolean) => void,
    takesWasm: boolean,
): CoreWorkerHandle {
    let ended = false;
    return {
        worker: Comlink.wrap<DoenetCoreWorker>(port),
        takesWasm,
        terminate: (suspectWedge) => {
            if (ended) return;
            ended = true;
            port.close();
            destroy(suspectWedge);
        },
    };
}

function createSharedCore(url: string, maxCores: number): CoreWorkerHandle {
    let host = sharedHosts.find(
        (h) => h.url === url && !h.quarantined && h.liveCores < maxCores,
    );
    if (!host) {
        const worker = new Worker(url, { type: "classic" });
        const created: SharedHost = {
            url,
            worker,
            remote: Comlink.wrap(worker) as SharedHost["remote"],
            liveCores: 0,
            quarantined: false,
        };
        // A worker that failed to start takes no more cores.
        worker.addEventListener("error", () => quarantine(created));
        sharedHosts.push(created);
        host = created;
    }
    const shared = host;
    const channel = new MessageChannel();
    // Not awaited: what the viewer sends on port1 waits in the channel until
    // the worker exposes the core on port2.
    const id = shared.remote.createCore(
        Comlink.transfer(channel.port2, [channel.port2]),
    );
    id.catch(() => {
        // Surfaces through the viewer's own calls on the core.
    });
    shared.liveCores++;
    return wrapPort(
        channel.port1,
        (suspectWedge) => {
            shared.liveCores--;
            id.then((coreId) => shared.remote.destroyCore(coreId)).catch(
                () => {},
            );
            if (suspectWedge || shared.quarantined) quarantine(shared);
        },
        true,
    );
}

/** Start a cells core for one document (see `CoreWorkerHandle`). */
export function createCoreWorkerHandle(): CoreWorkerHandle {
    const config = poolConfig();
    if (config.createExternalCoreWorkerPort) {
        try {
            const external = config.createExternalCoreWorkerPort({
                core: "cells",
            });
            if (external) {
                return wrapPort(external.port, external.destroy, false);
            }
        } catch (e) {
            console.warn("The host's core port is unavailable:", e);
        }
    }
    const url = cellsWorkerUrl();
    if (config.useSharedCoreWorker) {
        return createSharedCore(
            url,
            config.sharedCoreWorkerMaxCores ?? DEFAULT_MAX_CORES,
        );
    }
    const worker = new Worker(url, { type: "classic" });
    return {
        worker: Comlink.wrap<DoenetCoreWorker>(worker),
        terminate: () => worker.terminate(),
        takesWasm: true,
    };
}

/** The shared workers this page holds and the cores on them, for tests. */
export function sharedCoreWorkerStats() {
    return {
        hosts: sharedHosts.length,
        liveCores: sharedHosts.reduce((n, h) => n + h.liveCores, 0),
    };
}
