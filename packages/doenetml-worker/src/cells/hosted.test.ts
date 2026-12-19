/**
 * Several documents in one cells worker (#2946): a host makes a core for
 * each with `createCore`, on a port of its own, as the iframe's shared-core
 * pool does with the JavaScript worker; each answers for its own document;
 * and `destroyCore` frees the one it names and leaves the others working.
 */
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import * as Comlink from "comlink";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import {
    Core,
    clear_compile_cache,
    compile_cache_len,
} from "@doenet/cells-core/pkg/cells_wasm.js";
import { initCellsCore } from "./loadCellsCore";

vi.hoisted(() => {
    // `worker.ts` exposes an instance over Comlink as it loads, which in a
    // worker is `self.addEventListener`; node has no such global.
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
});

const { CellsCoreWorker } = await import("./worker");
type CellsCoreWorker = InstanceType<typeof CellsCoreWorker>;

beforeAll(async () => {
    await initCellsCore(
        fs.readFileSync(
            path.resolve(
                __dirname,
                "../../../cells-core/pkg/cells_wasm_bg.wasm",
            ),
        ),
    );
});

const ports: MessagePort[] = [];
afterEach(() => {
    for (const port of ports.splice(0)) port.close();
    vi.restoreAllMocks();
});

/** A core the host makes on a port of its own, loaded with `source`, as a
 * viewer drives it through the port. */
async function hosted(host: CellsCoreWorker, source: string) {
    const { port1, port2 } = new MessageChannel();
    ports.push(port2);
    const id = await host.createCore(port1);
    const core = Comlink.wrap<CellsCoreWorker>(port2);
    await core.setCoreType("cells");
    await core.setSource({
        source,
        dast: normalizeDocumentDast(lezerToDast(source)),
    });
    await core.initialize({ flags: {} });
    const root = await core.returnDast();
    return { id, core, root };
}

/** The value each named component holds, from the debug dump. */
async function values(core: Comlink.Remote<CellsCoreWorker>) {
    const dump = (await core.returnAllStateVariables()) as Record<
        string,
        { componentName: string | null; stateValues: { value?: unknown } }
    >;
    const out: Record<string, unknown> = {};
    for (const c of Object.values(dump)) {
        if (c.componentName) out[c.componentName] = c.stateValues.value;
    }
    return out;
}

describe("several documents in one cells worker", () => {
    it("hosts three documents, each answering for its own, and frees the one destroyed", async () => {
        const host = new CellsCoreWorker();
        host.setCoreType("cells");
        const docs = await Promise.all(
            [1, 2, 3].map((k) =>
                hosted(
                    host,
                    `<booleanInput name="b${k}"/><number name="n${k}">${k} * 10</number>`,
                ),
            ),
        );
        expect(host._hostedCores.size).toBe(3);
        expect(await Promise.all(docs.map((d) => values(d.core)))).toEqual([
            { b1: 0, n1: 10 },
            { b2: 0, n2: 20 },
            { b3: 0, n3: 30 },
        ]);

        // An action in the second document changes it alone.
        const input = (docs[1].root.elements as any[]).find(
            (e) => e?.name === "booleanInput",
        );
        await docs[1].core.dispatchAction({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: input.data.id,
            args: { boolean: true },
        });
        expect(await Promise.all(docs.map((d) => values(d.core)))).toEqual([
            { b1: 0, n1: 10 },
            { b2: 1, n2: 20 },
            { b3: 0, n3: 30 },
        ]);

        // Destroying the second frees its core in the wasm, once, and
        // leaves the others as they were.
        const destroyed = host._hostedCores.get(docs[1].id)!.core;
        const free = vi.spyOn(Core.prototype, "free");
        await host.destroyCore(docs[1].id);
        expect(free).toHaveBeenCalledTimes(1);
        expect(destroyed._cells.bridge).toBeUndefined();
        expect(host._hostedCores.size).toBe(2);
        expect(host._hostedCores.has(docs[1].id)).toBe(false);
        expect(await values(docs[0].core)).toEqual({ b1: 0, n1: 10 });
        expect(await values(docs[2].core)).toEqual({ b3: 0, n3: 30 });

        // A core made after it gets an id of its own.
        const later = await hosted(host, `<number name="n4">4</number>`);
        expect(docs.map((d) => d.id)).not.toContain(later.id);
        expect(await values(later.core)).toEqual({ n4: 4 });

        // Destroying an id twice, or one never made, does nothing.
        await host.destroyCore(docs[1].id);
        await host.destroyCore(999);
        expect(host._hostedCores.size).toBe(3);
    });

    it("shares a source's compile among its documents, and forgets it once the last is destroyed", async () => {
        clear_compile_cache();
        const host = new CellsCoreWorker();
        host.setCoreType("cells");
        const source = `<number name="n">2 * 21</number>`;
        const a = await hosted(host, source);
        expect(compile_cache_len()).toBe(1);
        // The same source again takes the kept compile (#3132).
        const b = await hosted(host, source);
        expect(compile_cache_len()).toBe(1);
        expect(await values(b.core)).toEqual({ n: 42 });

        // While a document is left, the compile stays for its next load.
        await host.destroyCore(a.id);
        expect(compile_cache_len()).toBe(1);
        await host.destroyCore(b.id);
        expect(compile_cache_len()).toBe(0);
    });
});
