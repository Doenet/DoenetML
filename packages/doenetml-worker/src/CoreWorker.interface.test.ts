/**
 * `CoreWorker` as a viewer drives it through `DoenetCoreWorker`: `initialize`
 * in place of `setFlags`, and `dispatchAction` returning the JavaScript
 * core's updates as it returns the Rust core's.
 */
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { CoreWorker } from "./CoreWorker";
import type { DoenetCoreWorker } from "./coreWorkerInterface";

vi.hoisted(() => {
    // `CoreWorker.ts` exposes a default instance over Comlink as it loads,
    // which in a worker is `self.addEventListener`; node has no such global.
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
});

vi.stubGlobal("postMessage", vi.fn());
vi.stubGlobal("__DOENET_STANDALONE_VERSION__", "0.0.0-test");

const wasmPath = path.resolve(
    import.meta.dirname,
    "../../doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
);
const wasmAvailable = fs.existsSync(wasmPath);

const FLAGS = {
    showCorrectness: true,
    readOnly: false,
    solutionDisplayMode: "button",
    showFeedback: true,
    showHints: true,
    allowLoadState: true,
    allowSaveState: true,
    saveRendererState: false,
    allowLocalState: false,
    allowSaveEvents: true,
    messageParent: false,
    autoSubmit: false,
};

describe.skipIf(!wasmAvailable)("CoreWorker as a DoenetCoreWorker", () => {
    beforeAll(() => {
        const wasmBase64 = fs.readFileSync(wasmPath).toString("base64");
        vi.stubGlobal(
            "__doenetWorkerWasmUrl",
            `data:application/wasm;base64,${wasmBase64}`,
        );
    });

    afterEach(() => {
        vi.restoreAllMocks();
    });

    it("refuses the cells core, which runs in its own worker", () => {
        const worker: DoenetCoreWorker = new CoreWorker();
        expect(() => worker.setCoreType("cells")).toThrow(/own worker/);
    });

    it("returns the JavaScript core's updates from dispatchAction", async () => {
        const worker: DoenetCoreWorker = new CoreWorker();
        worker.setCoreType("javascript");
        const source = `<booleanInput name="b"/><boolean name="c" extend="$b"/>`;
        await worker.setSource({
            source,
            dast: normalizeDocumentDast(lezerToDast(source), true),
        });
        await worker.initialize({
            flags: FLAGS,
            activityId: "activity",
            docId: "doc",
            attemptNumber: 2,
        });
        const root = await worker.returnDast();
        const input = root.elements.find(
            (e) => e.type === "element" && e.name === "booleanInput",
        );
        const shown = root.elements.find(
            (e) => e.type === "element" && e.name === "boolean",
        );
        if (input?.type !== "element" || shown?.type !== "element") {
            throw Error("no booleanInput and boolean in the flat DAST");
        }

        const response = await worker.dispatchAction({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: input.data.id,
            args: { boolean: true },
        });
        const update = response.payload[shown.data.id] as {
            type: string;
            changedState?: Record<string, unknown>;
        };
        expect(update.type).toBe("elementUpdate");
        expect(update.changedState?.value).toBe(true);
    });

    it("hands the JavaScript core's reports, events and variant to the host's callbacks", async () => {
        const worker: DoenetCoreWorker = new CoreWorker();
        worker.setCoreType("javascript");
        const source = `<booleanInput name="b"/>`;
        await worker.setSource({
            source,
            dast: normalizeDocumentDast(lezerToDast(source), true),
        });
        await worker.initialize({
            flags: FLAGS,
            activityId: "activity",
            docId: "doc",
            attemptNumber: 2,
        });
        const reports: { score: number; state: unknown }[] = [];
        const events: unknown[] = [];
        worker.setStateReporter((report) => {
            reports.push(report);
        });
        worker.setEventSender((event) => {
            events.push(event);
        });
        expect(await worker.generatedVariant()).toBeNull();

        const root = await worker.returnDast();
        const variant = await worker.generatedVariant();
        expect(variant).toMatchObject({ activityId: "activity", docId: "doc" });
        expect(variant?.allPossibleVariants).toBeInstanceOf(Array);
        const structure = await worker.documentStructure();
        expect(structure).toMatchObject({
            activityId: "activity",
            docId: "doc",
            args: { baseComponentCounts: { booleanInput: 1 } },
        });

        const input = root.elements.find(
            (e) => e.type === "element" && e.name === "booleanInput",
        );
        if (input?.type !== "element") {
            throw Error("no booleanInput in the flat DAST");
        }
        await worker.dispatchAction({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: input.data.id,
            args: { boolean: true },
        });
        await worker.saveImmediately();

        expect(reports.length).toBeGreaterThan(0);
        expect(typeof reports[reports.length - 1].score).toBe("number");
        // The attempt `initialize` named reaches the JavaScript core.
        expect(events).toContainEqual(
            expect.objectContaining({
                verb: "selected",
                activityId: "activity",
                docId: "doc",
                attemptNumber: 2,
            }),
        );
    });
    it("loads the JavaScript core as the variant initialize requested", async () => {
        const worker: DoenetCoreWorker = new CoreWorker();
        worker.setCoreType("javascript");
        const source = `<variantControl numVariants="3"/><selectFromSequence from="1" to="10"/>`;
        await worker.setSource({
            source,
            dast: normalizeDocumentDast(lezerToDast(source), true),
        });
        await worker.initialize({ flags: FLAGS, requestedVariantIndex: 2 });
        await worker.returnDast();
        const variant = await worker.generatedVariant();
        expect((variant?.variantInfo as { index: number }).index).toBe(2);
    });
});
