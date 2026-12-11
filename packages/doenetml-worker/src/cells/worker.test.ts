/**
 * The cells worker as a viewer drives it (`DoenetCoreWorker`): `initialize`
 * names the variant and the state a load restores, and `returnDast` can name
 * another variant.
 */
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { initCellsCore } from "./loadCellsCore";
import type { CellsStateReport } from "./stateReport";

vi.hoisted(() => {
    // `worker.ts` exposes an instance over Comlink as it loads, which in a
    // worker is `self.addEventListener`; node has no such global.
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
});

const { CellsCoreWorker, STATE_REPORT_DELAY_MS } = await import("./worker");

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

    it("restores in one load the state reported from another", async () => {
        const source = `<booleanInput name="b"/><boolean>$b</boolean>`;
        const worker = await start(source);
        const reports: CellsStateReport[] = [];
        worker.setStateReporter((r) => reports.push(r));
        await worker.initialize({
            flags: FLAGS,
            activityId: "act",
            docId: "doc",
            attemptNumber: 2,
            requestedVariantIndex: 3,
        });
        const root = await worker.returnDast();
        await check(worker, root, true);
        await worker.flushState();
        expect(reports).toHaveLength(1);
        const report = reports[0];
        expect(report).toMatchObject({
            coreKind: "cells",
            activityId: "act",
            docId: "doc",
            attemptNumber: 2,
            onSubmission: false,
        });
        expect(report.data_format_version).toMatch(/^cells-\d+$/);

        const other = await start(source);
        await other.initialize({
            flags: FLAGS,
            requestedVariantIndex: 3,
            initialState: report,
        });
        const restored = await other.returnDast();
        expect(await other.stateRestore()).toBe("restored");
        const element = (name: string) =>
            restored.elements.find((e: any) => e?.name === name) as any;
        expect(element("booleanInput").data.props.immediateValue).toBe(true);
        expect(element("boolean").data.props.value).toBe(true);
        expect(other._cells.saveState()).toBe(report.state);
    });
});

/** Check or uncheck the document's boolean input. */
async function check(worker: any, root: any, value: boolean) {
    const input = root.elements.find((e: any) => e?.name === "booleanInput");
    return worker.dispatchAction({
        component: "booleanInput",
        actionName: "updateBoolean",
        componentIdx: input.data.id,
        args: { boolean: value },
    });
}

describe("state reports", () => {
    afterEach(() => {
        vi.useRealTimers();
    });

    const SOURCE = `<booleanInput name="b"/><boolean>$b</boolean>`;

    async function loaded() {
        const worker = await start(SOURCE);
        const reports: CellsStateReport[] = [];
        worker.setStateReporter((r) => reports.push(r));
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        return { worker, root, reports };
    }

    it("reports once, a while after the last of a run of ticks", async () => {
        vi.useFakeTimers();
        const { worker, root, reports } = await loaded();
        await check(worker, root, true);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS / 2);
        await check(worker, root, false);
        await check(worker, root, true);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS / 2);
        expect(reports).toHaveLength(0);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS);
        expect(reports).toHaveLength(1);
        // Nothing changed since: flushing reports nothing more.
        expect(await worker.flushState()).toBe(true);
        expect(reports).toHaveLength(1);
    });

    it("reports at once on a submission", async () => {
        const { worker, reports } = await loaded();
        await worker.submitAllAnswers();
        expect(reports).toHaveLength(1);
        expect(reports[0].onSubmission).toBe(true);
    });

    it("reports a pending change when saved immediately", async () => {
        const { worker, root, reports } = await loaded();
        await check(worker, root, true);
        expect(reports).toHaveLength(0);
        await worker.saveImmediately();
        expect(reports).toHaveLength(1);
        expect(reports[0].onSubmission).toBe(false);
    });

    it("says there is no state before a load", async () => {
        const worker = await start(SOURCE);
        expect(await worker.flushState()).toBe(false);
    });

    it("refuses a state from another core or release, loading fresh", async () => {
        const { worker, root, reports } = await loaded();
        await check(worker, root, true);
        await worker.flushState();
        const report = reports[0];
        const cases: [unknown, string][] = [
            // The JavaScript core's report: no `coreKind`.
            [
                {
                    data_format_version: "0.8",
                    coreState: "{}",
                    coreInfo: "{}",
                },
                "otherCore",
            ],
            [{ ...report, release: "0.0.0+elsewhere" }, "otherRelease"],
            [{ coreKind: "cells" }, "malformed"],
            ["a string", "malformed"],
        ];
        for (const [initialState, refusal] of cases) {
            const other = await start(SOURCE);
            await other.initialize({
                flags: FLAGS,
                initialState: initialState as Record<string, any>,
            });
            const fresh = await other.returnDast();
            expect(await other.stateRestore()).toBe(refusal);
            const input = fresh.elements.find(
                (e: any) => e?.name === "booleanInput",
            ) as any;
            expect(input.data.props.immediateValue).toBe(false);
        }
    });
});
