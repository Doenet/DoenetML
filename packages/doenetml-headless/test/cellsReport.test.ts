/**
 * Grading a state a cells viewer reported (the cells worker's `stateReport`,
 * the core's state under `state`), as the prototype hands it to a host: with
 * the `cid` of its source inside (`withCid`). Exit criterion 3: headless
 * grading runs on the cells core, on what the cells viewer saves.
 */
import { describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { cidFromText } from "@doenet/utils";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { gradeState, HeadlessError, loadDefaultCoreFactory } from "../src";

vi.hoisted(() => {
    // The worker exposes itself over Comlink as it loads, which in a worker
    // is `self.addEventListener`; node has none.
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
});

const WASM = path.resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm");
vi.mock("../../doenetml-worker/src/wasmLoading", () => ({
    resolveWasmInput: async () => fs.readFileSync(WASM),
}));

const { CellsCoreWorker } =
    await import("../../doenetml-worker/src/cells/worker");

const SOURCE = `<answer name="a">x</answer><answer name="b">y</answer>`;

/** What the prototype reports after `x` is entered and submitted in `a`:
 * the cells worker's report, with its source's `cid` inside. */
async function reportedState(source = SOURCE) {
    const worker = new CellsCoreWorker();
    worker.setCoreType("cells");
    await worker.setSource({
        source,
        dast: normalizeDocumentDast(lezerToDast(source)),
    });
    const reports: any[] = [];
    worker.setStateReporter((r: any) => reports.push(r));
    await worker.initialize({
        flags: {},
        activityId: "act",
        docId: "doc",
        attemptNumber: 1,
    } as any);
    const root = await worker.returnDast();
    const elements = root.elements as any[];
    const a = elements.find((e) => e?.data?.htmlId === "a");
    const input = elements[a.children[0].id];
    await worker.dispatchAction({
        component: "mathInput",
        actionName: "updateValue",
        componentIdx: input.data.id,
        args: { text: "x" },
    });
    await worker.dispatchAction({
        component: "answer",
        actionName: "submitAnswer",
        componentIdx: a.data.id,
        args: {},
    });
    await worker.flushState();
    const { state } = reports.at(-1);
    return { ...state, cid: await cidFromText(source) };
}

async function refusal(promise: Promise<unknown>) {
    try {
        await promise;
    } catch (e) {
        expect(e).toBeInstanceOf(HeadlessError);
        return e as HeadlessError;
    }
    throw Error("expected a refusal");
}

describe("gradeState, given what a cells viewer reported", () => {
    it("grades it on the cells core: each answer's credit and the document's", async () => {
        const state = await reportedState();
        expect(state).toMatchObject({ coreKind: "cells", variantIndex: 1 });
        const result = await gradeState(SOURCE, 1, state);
        expect(
            result.answers.map(({ stableKey, credit }) => ({
                stableKey,
                credit,
            })),
        ).toEqual([
            { stableKey: "a", credit: 1 },
            { stableKey: "b", credit: 0 },
        ]);
        expect(result.document.credit).toBe(0.5);
        expect(result.savedState.onSubmission).toBe(true);
        // Stored as JSON text too, as a host keeps it.
        expect(
            (await gradeState(SOURCE, 1, JSON.stringify(state))).document
                .credit,
        ).toBe(0.5);
    });

    it("refuses it for another document source, another variant or another attempt", async () => {
        const state = await reportedState();
        const other = `<answer name="a">z</answer>`;
        expect((await refusal(gradeState(other, 1, state))).code).toBe(
            "documentMismatch",
        );
        expect((await refusal(gradeState(SOURCE, 2, state))).code).toBe(
            "variantMismatch",
        );
        expect(
            (await refusal(gradeState(SOURCE, 1, state, { attemptNumber: 2 })))
                .code,
        ).toBe("attemptMismatch");
    });

    it("refuses it from another release of the cells core, or on another core", async () => {
        const state = await reportedState();
        expect(
            (
                await refusal(
                    gradeState(SOURCE, 1, { ...state, release: "0.0.0+other" }),
                )
            ).code,
        ).toBe("dataFormatVersion");
        expect(
            (
                await refusal(
                    gradeState(SOURCE, 1, state, {
                        coreFactory: {
                            ...(await loadDefaultCoreFactory()),
                            dataFormatVersion: "another-core",
                        },
                    }),
                )
            ).code,
        ).toBe("dataFormatVersion");
        // The cells core is the default.
        expect((await loadDefaultCoreFactory()).dataFormatVersion).toMatch(
            /^cells-/,
        );
    });
});
