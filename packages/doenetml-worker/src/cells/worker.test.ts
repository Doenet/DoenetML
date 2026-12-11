/**
 * The cells worker as a viewer drives it (`DoenetCoreWorker`): `initialize`
 * names the variant and the state a load restores, and `returnDast` can name
 * another variant.
 */
import { beforeAll, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { initCellsCore } from "./loadCellsCore";

vi.hoisted(() => {
    // `worker.ts` exposes an instance over Comlink as it loads, which in a
    // worker is `self.addEventListener`; node has no such global.
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
});

const { CellsCoreWorker } = await import("./worker");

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

const FLAGS = { showCorrectness: true };

async function start(source: string) {
    const worker = new CellsCoreWorker();
    worker.setCoreType("cells");
    await worker.setSource({
        source,
        dast: normalizeDocumentDast(lezerToDast(source)),
    });
    return worker;
}

/** The text of every `text` and `number` element, in id order. */
function shown(root: { elements: any[] }) {
    return root.elements
        .filter((e) => e?.name === "number" || e?.name === "text")
        .map((e) => JSON.stringify(e.data.props));
}

const SELECT = `<select name="s" numToSelect="2">
    <option><number>1</number></option>
    <option><number>2</number></option>
    <option><number>3</number></option>
    <option><number>4</number></option>
    <option><number>5</number></option>
</select>`;

describe("initializing the cells worker", () => {
    it("loads the variant initialize requests, and the one returnDast names", async () => {
        const worker = await start(SELECT);
        await worker.initialize({ flags: FLAGS, requestedVariantIndex: 1 });
        const first = shown(await worker.returnDast());
        expect(worker._cells.variant()?.index).toBe(1);

        await worker.initialize({ flags: FLAGS, requestedVariantIndex: 2 });
        const second = shown(await worker.returnDast());
        expect(worker._cells.variant()?.index).toBe(2);
        expect(second).not.toEqual(first);

        // Variant 1 again picks as it did; `returnDast` overrides.
        expect(shown(await worker.returnDast({ variantIndex: 1 }))).toEqual(
            first,
        );
        expect(worker._cells.variant()?.index).toBe(1);
    });

    it("loads at a seed when no variant is requested", async () => {
        const worker = await start(SELECT);
        await worker.initialize({ flags: FLAGS });
        await worker.returnDast();
        expect(worker._cells.variant()).toBeNull();
    });

    it("restores in one load the state saved from another", async () => {
        const source = `<booleanInput name="b"/><boolean>$b</boolean>`;
        const worker = await start(source);
        await worker.initialize({ flags: FLAGS, requestedVariantIndex: 3 });
        const root = await worker.returnDast();
        const input = root.elements.find(
            (e: any) => e?.name === "booleanInput",
        );
        await worker.dispatchAction({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: (input as any).data.id,
            args: { boolean: true },
        });
        const state = worker._cells.saveState()!;
        expect(JSON.parse(state)).not.toEqual({});

        const other = await start(source);
        await other.initialize({
            flags: FLAGS,
            requestedVariantIndex: 3,
            initialState: state,
        });
        const restored = await other.returnDast();
        const value = (name: string) =>
            restored.elements.find((e: any) => e?.name === name) as any;
        expect(value("booleanInput").data.props.immediateValue).toBe(true);
        expect(value("boolean").data.props.value).toBe(true);
        expect(other._cells.saveState()).toBe(state);
    });
});
