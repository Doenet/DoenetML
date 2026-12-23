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

const WASM = path.resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm");

// The wasm beside the worker's script, as a browser finds it; counted, to
// tell a worker that fetched its own from one given a module.
const fetched = vi.hoisted(() => ({ count: 0 }));
vi.mock("../src/wasmLoading", () => ({
    resolveWasmInput: async () => {
        fetched.count++;
        return fs.readFileSync(WASM);
    },
}));

const SOURCE = `<booleanInput name="b"/><boolean name="v">$b</boolean>`;
const ATTEMPT = { activityId: "act", docId: "doc", attemptNumber: 1 };

/** A worker of a module imported afresh, its core not yet instantiated,
 * initialized as asked. */
async function fresh(options: {
    flags: object;
    initialState?: unknown;
    module?: WebAssembly.Module;
}) {
    vi.resetModules();
    const { CellsCoreWorker } = await import("../src/cells/worker");
    const worker = new CellsCoreWorker();
    worker.setCoreType("cells");
    if (options.module) {
        expect(await worker.setWasmModule(options.module)).toBe(true);
    }
    await worker.setSource({
        source: SOURCE,
        dast: normalizeDocumentDast(lezerToDast(SOURCE)),
    });
    const reports: any[] = [];
    worker.setStateReporter((r: any) => reports.push(r.state));
    const { module: _, ...init } = options;
    await worker.initialize({ ...ATTEMPT, ...init } as any);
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

    it("instantiates a module the host compiled, fetching nothing, and loads as from its own", async () => {
        const module = await WebAssembly.compile(fs.readFileSync(WASM));
        const before = fetched.count;
        const { worker, element } = await fresh({ flags: {}, module });
        expect(fetched.count).toBe(before);
        expect(element("boolean").data.props.value).toBe(false);
        expect(await worker.stateRestore()).toBe("none");
    });

    it("fetches its own wasm when given no module, and refuses one once instantiated", async () => {
        const before = fetched.count;
        const { worker } = await fresh({ flags: {} });
        expect(fetched.count).toBe(before + 1);
        const module = await WebAssembly.compile(fs.readFileSync(WASM));
        expect(await worker.setWasmModule(module)).toBe(false);
    });
});

describe("compileCellsWasm", () => {
    it("compiles the wasm once per URL, and tries again after a failure", async () => {
        const { compileCellsWasm, cellsWasmUrlFor } =
            await import("../src/sharedCellsWasm");
        const bytes = fs.readFileSync(WASM);
        let calls = 0;
        let fail = true;
        const realFetch = globalThis.fetch;
        globalThis.fetch = (async () => {
            calls++;
            if (fail) return new Response(null, { status: 404 });
            return new Response(bytes, {
                headers: { "Content-Type": "application/wasm" },
            });
        }) as typeof fetch;
        try {
            const url = cellsWasmUrlFor(
                "https://example.test/w/cells-worker.js",
            );
            expect(url).toBe("https://example.test/w/cells_wasm_bg.wasm");
            await expect(compileCellsWasm(url)).rejects.toThrow();
            fail = false;
            const [a, b] = await Promise.all([
                compileCellsWasm(url),
                compileCellsWasm(url),
            ]);
            expect(a).toBeInstanceOf(WebAssembly.Module);
            expect(b).toBe(a);
            expect(await compileCellsWasm(url)).toBe(a);
            expect(calls).toBe(2);
        } finally {
            globalThis.fetch = realFetch;
        }
    });
});
