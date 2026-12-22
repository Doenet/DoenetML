// A worker whose first call is `initialize`: nothing has instantiated the
// cells core's wasm yet, as in a fresh browser.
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

const { CellsCoreWorker } = await import("../src/cells/worker");

describe("a fresh worker", () => {
    it("initializes with allowLocalState and nothing stored, before any load instantiated the core", async () => {
        const worker = new CellsCoreWorker();
        worker.setCoreType("cells");
        const source = `<number name="n">3</number>`;
        await worker.setSource({
            source,
            dast: normalizeDocumentDast(lezerToDast(source)),
        });
        await worker.initialize({
            flags: { allowLocalState: true },
            activityId: "act",
            docId: "doc",
            attemptNumber: 1,
        });
        const root = await worker.returnDast();
        expect(
            (root.elements as any[]).find((e) => e?.name === "number").data
                .props.text,
        ).toBe("3");
        expect(await worker.stateRestore()).toBe("none");
    });
});
