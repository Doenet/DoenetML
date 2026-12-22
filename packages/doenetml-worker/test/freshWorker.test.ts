// A worker whose first call is `initialize`: nothing has instantiated the
// cells core's wasm yet, as in a fresh browser. Each test imports the
// worker afresh (`vi.resetModules`), with a wasm instance of its own.
import { describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";

vi.hoisted(() => {
    // `worker.ts` exposes an instance over Comlink as it loads, which in a
    // worker is `self.addEventListener`; node has no such global.
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
});

// The wasm beside the worker's script, as a browser finds it.
vi.mock("../src/wasmLoading", () => ({
    resolveWasmInput: async () =>
        fs.readFileSync(
            path.resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
}));

const SOURCE = `<booleanInput name="b"/><boolean name="v">$b</boolean>`;
const ATTEMPT = { activityId: "act", docId: "doc", attemptNumber: 1 };

/** A worker of a module imported afresh, its core not yet instantiated,
 * initialized as asked. */
async function fresh(options: { flags: object; initialState?: unknown }) {
    vi.resetModules();
    const { CellsCoreWorker } = await import("../src/cells/worker");
    const worker = new CellsCoreWorker();
    worker.setCoreType("cells");
    await worker.setSource({
        source: SOURCE,
        dast: normalizeDocumentDast(lezerToDast(SOURCE)),
    });
    const reports: any[] = [];
    worker.setStateReporter((r: any) => reports.push(r.state));
    await worker.initialize({ ...ATTEMPT, ...options } as any);
    const root = await worker.returnDast();
    const element = (name: string) =>
        (root.elements as any[]).find((e) => e?.name === name);
    return { worker, reports, element };
}

describe("a fresh worker", () => {
    it("initializes with allowLocalState and nothing stored", async () => {
        const { worker, element } = await fresh({
            flags: { allowLocalState: true },
        });
        expect(element("boolean").data.props.value).toBe(false);
        expect(await worker.stateRestore()).toBe("none");
    });

    it("restores a host's initialState", async () => {
        const first = await fresh({ flags: {} });
        await first.worker.dispatchAction({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: first.element("booleanInput").data.id,
            args: { boolean: true },
        });
        await first.worker.flushState();
        const report = first.reports.at(-1);
        expect(report).toMatchObject({ coreKind: "cells" });

        const { worker, element } = await fresh({
            flags: {},
            initialState: report,
        });
        expect(await worker.stateRestore()).toBe("restored");
        expect(element("boolean").data.props.value).toBe(true);
    });
});
