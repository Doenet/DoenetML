// @vitest-environment jsdom
import { afterAll, beforeAll, describe, expect, it } from "vitest";

import {
    destroySharedCoresForViewer,
    getSharedCorePoolStats,
    handleCreateSharedCore,
} from "../../doenetml-iframe/src/shared-core-pool";

// The coordinator's pool (shared with @doenet/doenetml-iframe) starts the
// worker a child's core asks for: the JavaScript core's `index.js` by
// default, or the cells core's `cells-worker.js`, each beside the child's
// standalone bundle.

class RecordingWorker {
    static urls: string[] = [];
    constructor(url: string) {
        RecordingWorker.urls.push(url);
    }
    postMessage() {}
    addEventListener() {}
    removeEventListener() {}
    terminate() {}
}

const originalWorker = globalThis.Worker;
beforeAll(() => {
    (globalThis as any).Worker = RecordingWorker;
});
afterAll(() => {
    (globalThis as any).Worker = originalWorker;
});

const standaloneUrl = `${window.location.origin}/pkg/doenet-standalone.js`;

function create(viewerId: string, coreId: string, workerFile?: unknown) {
    const { port2 } = new MessageChannel();
    handleCreateSharedCore({
        viewerId,
        coreId,
        standaloneUrl,
        workerFile,
        port: port2,
    });
}

describe("the shared core pool's worker file", () => {
    it("hosts each core on the worker its child names, beside the bundle", () => {
        create("a", "a-1");
        create("a", "a-2", "cells-worker.js");
        create("b", "b-1", "cells-worker.js");
        // Not on the allowlist: the default.
        create("b", "b-2", "../../elsewhere.js");
        expect(RecordingWorker.urls).toEqual([
            `${window.location.origin}/pkg/doenetml-worker/index.js`,
            `${window.location.origin}/pkg/doenetml-worker/cells-worker.js`,
        ]);
        // Two hosts, one per worker file, holding all four cores.
        expect(getSharedCorePoolStats()).toEqual({ hosts: 2, liveCores: 4 });
        destroySharedCoresForViewer("a");
        destroySharedCoresForViewer("b");
        expect(getSharedCorePoolStats().liveCores).toBe(0);
    });
});
