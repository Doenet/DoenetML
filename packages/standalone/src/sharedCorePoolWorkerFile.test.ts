// @vitest-environment jsdom
import { afterAll, beforeAll, describe, expect, it } from "vitest";

import {
    destroySharedCoresForViewer,
    getSharedCorePoolStats,
    handleCreateSharedCore,
} from "../../doenetml-iframe/src/shared-core-pool";

// The coordinator's pool (shared with @doenet/doenetml-iframe) starts the
// worker beside each child's standalone bundle, whose name is the same in
// every version.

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

function create(viewerId: string, coreId: string, version: string) {
    const { port2 } = new MessageChannel();
    handleCreateSharedCore({
        viewerId,
        coreId,
        standaloneUrl: `${window.location.origin}/${version}/doenet-standalone.js`,
        port: port2,
    });
}

describe("the shared core pool's worker file", () => {
    it("is index.js beside each child's bundle, one host for each bundle", () => {
        create("a", "a-1", "0.7");
        create("a", "a-2", "0.8");
        create("b", "b-1", "0.8");
        expect(RecordingWorker.urls).toEqual([
            `${window.location.origin}/0.7/doenetml-worker/index.js`,
            `${window.location.origin}/0.8/doenetml-worker/index.js`,
        ]);
        expect(getSharedCorePoolStats()).toEqual({ hosts: 2, liveCores: 3 });
        destroySharedCoresForViewer("a");
        destroySharedCoresForViewer("b");
        expect(getSharedCorePoolStats().liveCores).toBe(0);
    });
});
