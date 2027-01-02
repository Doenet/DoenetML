/**
 * The cells worker as a viewer drives it (`DoenetCoreWorker`): `initialize`
 * names the variant and the state a load restores, and `returnDast` can name
 * another variant.
 */
import {
    afterEach,
    beforeAll,
    beforeEach,
    describe,
    expect,
    it,
    vi,
} from "vitest";
import { data_format_version } from "@doenet/utils";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import type {
    CellsScoreAndState,
    CellsStateReport,
} from "../../doenetml-core/src/cells/bridge/stateReport";
import type { CellsEvent } from "../../doenetml-core/src/cells/bridge/events";
import type { ViewerReply } from "../src/cells/worker";
import { createJavascriptHeadlessCore } from "@doenet/doenetml-worker-javascript/headless";

vi.hoisted(() => {
    // `worker.ts` exposes an instance over Comlink as it loads, which in a
    // worker is `self.addEventListener`; node has no such global.
    const realm = globalThis as Record<string, unknown>;
    realm.addEventListener ??= () => {};
});

const {
    CellsCoreWorker,
    STATE_REPORT_DELAY_MS,
    STATE_REPORT_THROTTLE_MS,
    attemptsCap,
    displayFlags,
} = await import("../src/cells/worker");

beforeAll(async () => {
    await initCellsCore(
        fs.readFileSync(
            path.resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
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
    it("numbers the divisions from the host's initializeCounters (#3996)", async () => {
        const labels = async (initializeCounters?: Record<string, any>) => {
            const worker = await start(
                "<section/><problem/><section/><example/>",
            );
            await worker.initialize({ flags: FLAGS, initializeCounters });
            const root: any = await worker.returnDast();
            return root.elements
                .map((e: any) => e?.data?.props?.xrefLabel)
                .filter((l: any) => l?.label)
                .map((l: any) => `${l.label} ${l.global_ident}`);
        };
        expect(await labels()).toEqual([
            "Section 1",
            "Problem 1",
            "Section 2",
            "Example 2",
        ]);
        // The first entry for a counter is the one taken, in the order given.
        expect(
            await labels({ section: 4, problem: 7, aside: 2, note: "x" }),
        ).toEqual(["Section 4", "Problem 7", "Section 5", "Example 8"]);
    });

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

    it("reports the variant it loaded as, and restores a state at that variant whatever is requested", async () => {
        const source = `${SELECT}<booleanInput name="b"/>`;
        const worker = await start(source);
        const reports: any[] = [];
        worker.setStateReporter((r: any) => reports.push(r.state));
        await worker.initialize({ flags: FLAGS, requestedVariantIndex: 3 });
        const root = await worker.returnDast();
        const atThree = shown(root);
        await check(worker, root, true);
        await worker.flushState();
        const report = reports.at(-1);
        expect(report.variantIndex).toBe(3);

        // A reload that asks for another variant, as a host that picks one
        // at random each visit does, draws the saved one.
        const again = await start(source);
        await again.initialize({
            flags: FLAGS,
            requestedVariantIndex: 5,
            initialState: report,
        });
        expect(shown(await again.returnDast())).toEqual(atThree);
        expect(again._cells.variant()?.index).toBe(3);
        expect(await again.stateRestore()).toBe("restored");

        // A report without one (an earlier release's) loads as requested.
        const { variantIndex: _, ...older } = report;
        const asked = await start(source);
        await asked.initialize({
            flags: FLAGS,
            requestedVariantIndex: 5,
            initialState: older,
        });
        await asked.returnDast();
        expect(asked._cells.variant()?.index).toBe(5);
    });

    // Every consumer of the core API loads the first variant when it names
    // none (ADR 0120, drift 3), where this worker loaded at seed 0.
    it("loads the first variant when no variant is requested", async () => {
        const worker = await start(SELECT);
        await worker.initialize({ flags: FLAGS });
        await worker.returnDast();
        expect(worker._cells.variant()?.index).toBe(1);
    });

    it("restores in one load the state reported from another", async () => {
        const source = `<booleanInput name="b"/><boolean>$b</boolean>`;
        const worker = await start(source);
        const reports: CellsStateReport[] = [];
        worker.setStateReporter((r) => reports.push(r.state));
        await worker.initialize({
            flags: FLAGS,
            activityId: "act",
            docId: "doc",
            attemptNumber: 2,
            requestedVariantIndex: 3,
        });
        const root = await worker.returnDast();
        // The load's own report (`_load`), which this test does not count.
        await worker.flushState();
        reports.length = 0;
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
        const pending: CellsStateReport[] = [];
        worker.setStateReporter((r) => reports.push(r.state));
        worker.setPendingStateReporter((r) => pending.push(r.state));
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        // The load's own report (`_load`), which this test does not count.
        // It starts the throttle.
        await worker.flushState();
        reports.length = 0;
        return { worker, root, reports, pending };
    }

    it("reports once at a load that restored nothing, as the JavaScript core does, but not at a restore or under readOnly", async () => {
        const worker = await start(SOURCE);
        const reports: CellsStateReport[] = [];
        worker.setStateReporter((r) => reports.push(r.state));
        await worker.initialize({ flags: FLAGS });
        await worker.returnDast();
        await worker.flushState();
        expect(reports).toHaveLength(1);
        expect(reports[0].onSubmission).toBe(false);

        const restored = await start(SOURCE);
        const after: CellsStateReport[] = [];
        restored.setStateReporter((r) => after.push(r.state));
        await restored.initialize({ flags: FLAGS, initialState: reports[0] });
        await restored.returnDast();
        await restored.flushState();
        expect(await restored.stateRestore()).toBe("restored");
        expect(after).toHaveLength(0);

        const readOnly = await start(SOURCE);
        const none: CellsStateReport[] = [];
        readOnly.setStateReporter((r) => none.push(r.state));
        await readOnly.initialize({ flags: { ...FLAGS, readOnly: true } });
        await readOnly.returnDast();
        await readOnly.flushState();
        expect(none).toHaveLength(0);
    });

    it("reports once, a while after the last of a run of ticks, and no sooner than the throttle allows", async () => {
        vi.useFakeTimers();
        const { worker, root, reports, pending } = await loaded();
        await check(worker, root, true);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS / 2);
        await check(worker, root, false);
        await check(worker, root, true);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS / 2);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS);
        // The load's report started the throttle: the change is mirrored to
        // the main thread, once, not reported. The second and third changes
        // came together and left the state as it was.
        expect(reports).toHaveLength(0);
        expect(pending).toHaveLength(1);
        // The throttle's end reports it.
        await vi.advanceTimersByTimeAsync(STATE_REPORT_THROTTLE_MS);
        expect(reports).toHaveLength(1);
        expect(reports[0]).toEqual(pending[0]);
        // Nothing changed since: flushing reports nothing more.
        expect(await worker.flushState()).toBe(true);
        expect(reports).toHaveLength(1);
        // Nor does the throttle's end, after which a change is reported
        // after the debounce alone.
        await vi.advanceTimersByTimeAsync(STATE_REPORT_THROTTLE_MS);
        expect(reports).toHaveLength(1);
        await check(worker, root, false);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS - 1);
        expect(reports).toHaveLength(1);
        // The page has it meanwhile.
        expect(pending).toHaveLength(2);
        await vi.advanceTimersByTimeAsync(1);
        expect(reports).toHaveLength(2);
        expect(reports[1]).toEqual(pending[1]);
        expect(pending).toHaveLength(2);
    });

    it("mirrors a change to the page right after it, and one taken back", async () => {
        const { worker, root, reports, pending } = await loaded();
        const mirrored = (n: number) =>
            vi.waitFor(() => expect(pending).toHaveLength(n), {
                timeout: STATE_REPORT_DELAY_MS / 2,
            });
        await check(worker, root, true);
        await mirrored(1);
        await worker.flushState();
        expect(reports).toEqual([pending[0]]);

        await check(worker, root, false);
        await mirrored(2);
        // Back to what the host has: the page must not keep the change.
        await check(worker, root, true);
        await mirrored(3);
        expect(pending[1].state).not.toBe(pending[0].state);
        expect(pending[2].state).toBe(pending[0].state);
        await worker.flushState();
        expect(reports).toHaveLength(1);
    });

    it("reports at once what the throttle holds back on a flush, and mirrors each change it holds back", async () => {
        vi.useFakeTimers();
        const { worker, root, reports, pending } = await loaded();
        await check(worker, root, true);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS);
        await check(worker, root, false);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS);
        expect(reports).toHaveLength(0);
        // Each mirror is the state of its moment.
        expect(pending).toHaveLength(2);
        expect(pending[0].state).not.toBe(pending[1].state);

        expect(await worker.flushState()).toBe(true);
        expect(reports).toEqual([pending[1]]);
        // The flush's report starts the throttle again.
        await check(worker, root, true);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS);
        expect(reports).toHaveLength(1);
        expect(pending).toHaveLength(3);
    });

    it("reports at once a change of the last moment when the page is hidden", async () => {
        vi.useFakeTimers();
        const { worker, root, reports, pending } = await loaded();
        // Nothing changed: nothing to report, hidden or shown.
        await worker.handleVisibilityChange(false);
        await worker.handleVisibilityChange(true);
        expect(reports).toHaveLength(0);

        // The change is still in the queue as the page hides.
        const checked = check(worker, root, true);
        await worker.handleVisibilityChange(false);
        await checked;
        expect(reports).toHaveLength(1);
        expect(pending).toHaveLength(0);
        await vi.advanceTimersByTimeAsync(
            STATE_REPORT_DELAY_MS + STATE_REPORT_THROTTLE_MS,
        );
        expect(reports).toHaveLength(1);
    });

    it("reports at once on a submission while the throttle holds reports back", async () => {
        vi.useFakeTimers();
        const { worker, root, reports } = await loaded();
        await check(worker, root, true);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS);
        expect(reports).toHaveLength(0);
        await worker.submitAllAnswers();
        expect(reports).toHaveLength(1);
        expect(reports[0].onSubmission).toBe(true);
    });

    it("reports what the throttle holds back when terminated", async () => {
        vi.useFakeTimers();
        const { worker, root, reports, pending } = await loaded();
        worker._isHostedCore = true;
        await check(worker, root, true);
        await vi.advanceTimersByTimeAsync(STATE_REPORT_DELAY_MS);
        expect(reports).toHaveLength(0);
        await worker.terminate();
        expect(reports).toEqual(pending);
        // And no throttle is left to report again.
        await vi.advanceTimersByTimeAsync(STATE_REPORT_THROTTLE_MS);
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

    it("reports a pending change when terminated", async () => {
        const { worker, root, reports } = await loaded();
        // A hosted core's `terminate` leaves the worker open: node has no
        // `close`.
        worker._isHostedCore = true;
        await check(worker, root, true);
        expect(reports).toHaveLength(0);
        await worker.terminate();
        expect(reports).toHaveLength(1);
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
            // As 0.7.27 reports it: no `data_format_version` either.
            [
                {
                    cid: "bafk",
                    coreInfo: "{}",
                    coreState: "{}",
                    rendererState: null,
                    initializeCounters: {},
                    docId: "doc",
                    attemptNumber: 1,
                    activityId: "act",
                    onSubmission: false,
                },
                "otherCore",
            ],
            [{ ...report, release: "0.0.0+elsewhere" }, "earlierRelease"],
            [{ ...report, release: "999.0.0" }, "otherRelease"],
            [{ coreKind: "cells" }, "malformed"],
            [{ something: "else" }, "malformed"],
            ["a string", "malformed"],
            // An empty object is no saved work.
            [{}, "none"],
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

describe("score reports", () => {
    // Two answers, the first weighing twice the second; each awards full
    // credit when its boolean input is checked.
    const SOURCE = `<answer name="a" weight="2"><award><when>$b</when></award></answer>
<booleanInput name="b"/>
<answer name="c"><award><when>$e</when></award></answer>
<booleanInput name="e"/>`;

    it("reports the document's credit as the JavaScript core does, on every submission", async () => {
        const worker = await start(SOURCE);
        const reports: CellsScoreAndState[] = [];
        worker.setStateReporter((r) => reports.push(r));
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        const inputs = (root.elements as any[]).filter(
            (e) => e?.name === "booleanInput",
        );
        await worker.dispatchAction({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: inputs[0].data.id,
            args: { boolean: true },
        });
        // Checking is not submitting: the credit stays where it was (#3009).
        await worker.flushState();
        expect(reports[reports.length - 1]).toMatchObject({
            score: 0,
            answerCredits: [0, 0],
        });

        await worker.submitAllAnswers();
        const submitted = reports[reports.length - 1]!;
        expect(submitted.state.onSubmission).toBe(true);
        expect(submitted.answerCredits).toEqual([1, 0]);

        // A submission reports even when nothing else changed.
        const before = reports.length;
        await worker.submitAllAnswers();
        expect(reports.length).toBe(before + 1);

        // The JavaScript core, given the same responses.
        const core = await createJavascriptHeadlessCore({
            doenetML: SOURCE,
            wasm: fs.readFileSync(
                path.resolve(
                    __dirname,
                    "../../doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
                ),
            ),
        });
        const idx = async (name: string) => {
            const r = await core.resolvePath(name);
            if (r.status !== "resolved") throw Error(name);
            return r.component.componentIdx;
        };
        await core.dispatchAction({
            componentIdx: await idx("b"),
            actionName: "updateBoolean",
            args: { boolean: true },
        });
        for (const answer of ["a", "c"]) {
            await core.dispatchAction({
                componentIdx: await idx(answer),
                actionName: "submitAnswer",
            });
        }
        const expected = (await core.getDocumentCredit()).stored.creditAchieved;
        await core.terminate();
        expect(expected).toBeCloseTo(2 / 3);
        expect(submitted.score).toBeCloseTo(expected);
    });

    it("lists the answers' credits in document order, and numbers their events as the JavaScript core does", async () => {
        // What the repeat makes comes after the written answer in the
        // core's table, and before it in the document. The JavaScript core
        // numbers the answers written in the source (`numberAnswers`): the
        // repeat's share its number, and the case not taken keeps one.
        const worker = await start(`<repeatForSequence length="2">
    <answer><award><when>false</when></award></answer>
</repeatForSequence>
<conditionalContent condition="false">
    <answer name="hidden"><award><when>true</when></award></answer>
</conditionalContent>
<answer name="copy" extend="$last"/>
<answer name="last"><award><when>true</when></award></answer>`);
        const reports: CellsScoreAndState[] = [];
        const events: CellsEvent[] = [];
        worker.setStateReporter((r) => reports.push(r));
        worker.setEventSender((e) => events.push(e));
        await worker.initialize({ flags: FLAGS });
        const root: any = await worker.returnDast();
        await worker.submitAllAnswers();
        const { answerCredits } = reports[reports.length - 1];
        expect(answerCredits.slice(0, 2)).toEqual([0, 0]);
        const submitted = events
            .filter((e) => e.verb === "submitted")
            .map((e) => ({
                object: JSON.parse(e.object),
                result: JSON.parse(e.result),
            }))
            // The document's check work sends its own event first.
            .filter((e) => e.object.componentType !== "document");
        const numbers = submitted.map((e) => [
            e.object.rootName,
            e.object.answerNumber,
            e.result.creditAchieved,
        ]);
        expect(numbers.slice(0, 2)).toEqual([
            ["_id_2", 1, 0],
            ["_id_4", 1, 0],
        ]);
        // Every answer is named, unnamed ones too, each by its own name:
        // its element's html id, which a host keys its responses by (#3996).
        const htmlIds = new Map<number, string>(
            root.elements
                .filter((e: any) => e?.data?.htmlId)
                .map((e: any) => [e.data.id, e.data.htmlId]),
        );
        const rootNames = submitted.map((e) => e.object.rootName);
        expect(new Set(rootNames).size).toBe(rootNames.length);
        // The answer in the case not taken has no element, and keeps its name.
        const shownAnswers = submitted.filter((e) =>
            htmlIds.has(e.object.componentIdx),
        );
        expect(shownAnswers.length).toBeGreaterThanOrEqual(3);
        for (const { object } of shownAnswers) {
            expect(object.rootName).toBe(htmlIds.get(object.componentIdx));
        }
        // An `<answer extend>` is a copy, which takes no number.
        expect(numbers).toContainEqual(["last", 3, 1]);
    });
});

describe("the host's readOnly flag", () => {
    it("refuses a drag and sends the point back where it was", async () => {
        const worker = await start(
            `<graph><point name="p">(1,2)</point></graph>`,
        );
        const reports: CellsScoreAndState[] = [];
        worker.setStateReporter((r) => reports.push(r));
        await worker.initialize({ flags: { ...FLAGS, readOnly: true } });
        const root = await worker.returnDast();
        const point = (root.elements as any[]).find((e) => e?.name === "point");
        const before = point.data.props;
        const response = await worker.dispatchAction({
            component: "point",
            actionName: "move",
            componentIdx: point.data.id,
            args: { x: 5, y: 7 },
        });
        expect(response.payload[point.data.id]).toEqual({
            type: "elementUpdate",
            changedState: before,
        });
        expect(await worker.flushState()).toBe(true);
        expect(reports).toHaveLength(0);

        // The same document, writable, takes the drag.
        const writable = await start(
            `<graph><point name="p">(1,2)</point></graph>`,
        );
        await writable.initialize({ flags: FLAGS });
        const root2 = await writable.returnDast();
        const point2 = (root2.elements as any[]).find(
            (e) => e?.name === "point",
        );
        const moved = await writable.dispatchAction({
            component: "point",
            actionName: "move",
            componentIdx: point2.data.id,
            args: { x: 5, y: 7 },
        });
        expect(moved.payload[point2.data.id]).not.toEqual({
            type: "elementUpdate",
            changedState: point2.data.props,
        });
    });
});

describe("the host's readOnly flag, for a reader's navigation", () => {
    it("still turns a paginator's pages, from enabled controls", async () => {
        const worker = await start(
            `<paginator name="pgn"><section><p>One</p></section><section><p>Two</p></section></paginator>
<paginatorControls name="pc" paginator="$pgn"/>`,
        );
        await worker.initialize({ flags: { ...FLAGS, readOnly: true } });
        const root = await worker.returnDast();
        const all = (name: string) =>
            (root.elements as any[]).filter((e) => e?.name === name);
        const controls = all("paginatorControls")[0];
        const paginator = all("paginator")[0];
        expect(controls.data.props.disabledDirectly ?? false).toBe(false);
        expect(paginator.data.props.currentPage).toBe(1);
        const response = await worker.dispatchAction({
            component: "paginatorControls",
            actionName: "setPage",
            componentIdx: controls.data.id,
            args: { number: 2 },
        });
        expect(response.payload[paginator.data.id]?.changedState).toMatchObject(
            { currentPage: 2 },
        );
    });
});

describe("the host's readOnly flag, for a hint", () => {
    it("still opens a hint", async () => {
        const worker = await start(
            `<hint name="h"><title>Hello</title><p>Content</p></hint>`,
        );
        await worker.initialize({ flags: { ...FLAGS, readOnly: true } });
        const root = await worker.returnDast();
        const hint = (root.elements as any[]).find((e) => e?.name === "hint");
        const response = await worker.dispatchAction({
            component: "hint",
            actionName: "revealHint",
            componentIdx: hint.data.id,
            args: {},
        });
        expect(response.payload[hint.data.id]?.changedState).toMatchObject({
            open: true,
        });
    });

    it("reports nothing of it", async () => {
        const worker = await start(`<hint name="h"><p>Content</p></hint>`);
        const reports: unknown[] = [];
        worker.setStateReporter((r) => reports.push(r.state));
        worker.setPendingStateReporter((r) => reports.push(r.state));
        await worker.initialize({ flags: { ...FLAGS, readOnly: true } });
        const root = await worker.returnDast();
        const hint = (root.elements as any[]).find((e) => e?.name === "hint");
        await worker.dispatchAction({
            component: "hint",
            actionName: "revealHint",
            componentIdx: hint.data.id,
            args: {},
        });
        await worker.flushState();
        await worker.saveImmediately();
        expect(reports).toEqual([]);
    });
});

describe("the host's behavior flags", () => {
    const SOURCE = `<booleanInput name="b"/>
<answer name="a"><award><when>$b</when></award></answer>`;

    async function loaded(flags: Record<string, unknown>) {
        const worker = await start(SOURCE);
        const reports: CellsScoreAndState[] = [];
        worker.setStateReporter((r) => reports.push(r));
        await worker.initialize({ flags: { ...FLAGS, ...flags } });
        const root = await worker.returnDast();
        // The load's own report (`_load`), which this test does not count.
        await worker.flushState();
        reports.length = 0;
        const element = (name: string) =>
            (root.elements as any[]).find((e) => e?.name === name);
        return { worker, reports, element };
    }

    it("caps an answer's attempts with maxNumAttempts", async () => {
        const { worker, element } = await loaded({ maxNumAttempts: "2" });
        const a = worker._cells.bridge!.core.resolve_path("a");
        const value = (prop: string) => {
            const bridge = worker._cells.bridge!;
            bridge.table.sync();
            return bridge.table.value(bridge.core.prop_cells(a, prop)[0]);
        };
        expect(value("maxNumAttempts")).toBe(2);
        for (let k = 0; k < 3; k++) {
            await worker.dispatchAction({
                component: "answer",
                actionName: "submitAnswer",
                componentIdx: element("answer").data.id,
                args: {},
            });
        }
        expect(value("numSubmissions")).toBe(2);
        expect(value("numAttemptsLeft")).toBe(0);
    });

    it("reads the cap as the JavaScript core does", () => {
        expect(attemptsCap(3)).toBe(3);
        expect(attemptsCap("2")).toBe(2);
        expect(attemptsCap(2.5)).toBe(2.5);
        for (const none of [null, undefined, "", " ", "x", NaN]) {
            expect(attemptsCap(none)).toBeUndefined();
        }
    });

    it("draws an answer without its check-work button under autoSubmit (showCheckWork)", async () => {
        const plain = await loaded({});
        expect(plain.element("answer").data.props.showCheckWork).toBe(true);
        const auto = await loaded({ autoSubmit: true });
        expect(auto.element("answer").data.props.showCheckWork).toBe(false);
    });

    it("submits an answer as its response changes with autoSubmit, and reports it as a submission", async () => {
        const { worker, reports, element } = await loaded({
            autoSubmit: true,
        });
        await worker.dispatchAction({
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: element("booleanInput").data.id,
            args: { boolean: true },
        });
        expect(reports).toHaveLength(1);
        expect(reports[0].state.onSubmission).toBe(true);
        expect(reports[0].score).toBe(1);
    });
});

describe("the host's display flags", () => {
    const SOURCE = `<booleanInput name="b"/>
<answer name="a"><award><when>$b</when></award></answer>
<feedback condition="$b"><p>feedback-text</p></feedback>
<hint><p>hint-text</p></hint>
<solution><p>solution-text</p></solution>`;

    async function loaded(flags: Record<string, unknown>) {
        const worker = await start(SOURCE);
        await worker.initialize({ flags: { ...FLAGS, ...flags } });
        const root = await worker.returnDast();
        const of = (name: string) =>
            (root.elements as any[]).find((e) => e?.name === name);
        return { worker, root, of };
    }

    /** Check the box and submit: what the renderers are sent. */
    async function answerCorrectly(worker: any, of: (n: string) => any) {
        const sent = [
            await worker.dispatchAction({
                component: "booleanInput",
                actionName: "updateBoolean",
                componentIdx: of("booleanInput").data.id,
                args: { boolean: true },
            }),
            await worker.submitAllAnswers(),
        ];
        return JSON.stringify(sent);
    }

    it("sends everything with the default flags", async () => {
        const { worker, root, of } = await loaded({});
        const text = JSON.stringify(root);
        expect(text).toContain("hint-text");
        expect(of("solution")).toBeDefined();
        expect(of("answer").data.props).toHaveProperty("creditAchieved");
        const updates = await answerCorrectly(worker, of);
        expect(updates).toContain("feedback-text");
        expect(updates).toContain('"creditAchieved":1');
    });

    it("withholds the credit with showCorrectness false", async () => {
        const { worker, of } = await loaded({ showCorrectness: false });
        expect(of("answer").data.props).not.toHaveProperty("creditAchieved");
        expect(of("answer").data.props.showCorrectness).toBe(false);
        expect(of("booleanInput").data.props).not.toHaveProperty(
            "creditAchieved",
        );
        const updates = await answerCorrectly(worker, of);
        expect(updates).not.toContain("creditAchieved");
        // A submission still shows as saved, as on the current core: only
        // the credit is withheld, so nothing is colored.
        expect(updates).toContain('"justSubmitted":true');
        // The core still grades: the score is the host's.
        expect(worker._cells.credits()?.score).toBe(1);
    });

    it("withholds feedback with showFeedback false", async () => {
        const { worker, root, of } = await loaded({ showFeedback: false });
        expect(of("feedback")).toBeUndefined();
        const updates = await answerCorrectly(worker, of);
        expect(JSON.stringify(root) + updates).not.toContain("feedback-text");
    });

    it("withholds hints with showHints false", async () => {
        const { root, of } = await loaded({ showHints: false });
        expect(of("hint")).toBeUndefined();
        expect(JSON.stringify(root)).not.toContain("hint-text");
    });

    it("withholds solutions in mode none, and shows them open in mode displayed", async () => {
        const none = await loaded({ solutionDisplayMode: "none" });
        expect(none.of("solution")).toBeUndefined();
        expect(JSON.stringify(none.root)).not.toContain("solution-text");

        const shown = await loaded({ solutionDisplayMode: "displayed" });
        expect(shown.of("solution").data.props).toMatchObject({
            open: true,
            canBeClosed: false,
        });
        expect(JSON.stringify(shown.root)).toContain("solution-text");
    });

    // A given answer is a solution named "Answer" (#3307): withheld in mode
    // none, and what it holds sent only once it is open, as a solution's.
    // A pretzel's answers are what the student matches: always sent.
    describe("a given answer", () => {
        async function given(flags: Record<string, unknown>, source: string) {
            const worker = await start(source);
            await worker.initialize({ flags: { ...FLAGS, ...flags } });
            const root = await worker.returnDast();
            const solution = (root.elements as any[]).find(
                (e) => e?.name === "solution",
            );
            return { worker, root, solution };
        }
        const GIVEN = `<givenAnswer><p>given-text</p></givenAnswer>`;

        it("is withheld in mode none", async () => {
            const { root, solution } = await given(
                { solutionDisplayMode: "none" },
                GIVEN,
            );
            expect(solution).toBeUndefined();
            expect(JSON.stringify(root)).not.toContain("given-text");
        });

        it("holds nothing until it is opened in mode button", async () => {
            const { worker, root, solution } = await given(
                { solutionDisplayMode: "button" },
                GIVEN,
            );
            expect(solution.data.props).toMatchObject({
                open: false,
                sectionName: "Answer",
            });
            expect(JSON.stringify(root)).not.toContain("given-text");
            const opened = await worker.dispatchAction({
                component: "givenAnswer",
                actionName: "revealSolution",
                componentIdx: solution.data.id,
                args: {},
            });
            expect(JSON.stringify(opened)).toContain("given-text");
        });

        it("is open for good in mode displayed", async () => {
            const { root, solution } = await given(
                { solutionDisplayMode: "displayed" },
                GIVEN,
            );
            expect(solution.data.props).toMatchObject({
                open: true,
                canBeClosed: false,
            });
            expect(JSON.stringify(root)).toContain("given-text");
        });

        it("in a pretzel is sent in mode none", async () => {
            const { root } = await given(
                { solutionDisplayMode: "none" },
                `<pretzel>
  <problem><statement>first</statement><answer>pretzel-one</answer></problem>
  <problem><statement>second</statement><answer>pretzel-two</answer></problem>
</pretzel>`,
            );
            const text = JSON.stringify(root);
            expect(text).toContain("pretzel-one");
            expect(text).toContain("pretzel-two");
        });
    });

    it("reads the flags as the JavaScript core's defaults", () => {
        expect(displayFlags({})).toEqual({
            showCorrectness: true,
            showFeedback: true,
            showHints: true,
            solutionDisplayMode: "button",
        });
        expect(
            displayFlags({
                showCorrectness: false,
                showFeedback: false,
                showHints: false,
                solutionDisplayMode: "none",
            }),
        ).toEqual({
            showCorrectness: false,
            showFeedback: false,
            showHints: false,
            solutionDisplayMode: "none",
        });
    });
});

describe("saved state", () => {
    const SOURCE = `<booleanInput name="b"/><boolean>$b</boolean>`;
    const ATTEMPT = { activityId: "act", docId: "doc", attemptNumber: 1 };

    afterEach(() => {
        vi.restoreAllMocks();
    });

    async function open(flags: Record<string, unknown>, initialState?: any) {
        const worker = await start(SOURCE);
        const reports: CellsScoreAndState[] = [];
        worker.setStateReporter((r) => reports.push(r));
        await worker.initialize({
            flags: { ...FLAGS, ...flags },
            ...ATTEMPT,
            initialState,
        });
        const root = await worker.returnDast();
        // The load's own report (`_load`), which this test does not count.
        await worker.flushState();
        reports.length = 0;
        const props = (name: string) =>
            (root.elements as any[]).find((e) => e?.name === name).data.props;
        return { worker, root, reports, props };
    }

    it("keeps the saved state through a load that traps, and restores it on the next load in the same worker", async () => {
        const first = await open({});
        await check(first.worker, first.root, true);
        await first.worker.flushState();
        const saved = first.reports.at(-1)!.state;

        const worker = await start(SOURCE);
        const reports: CellsScoreAndState[] = [];
        worker.setStateReporter((r) => reports.push(r));
        await worker.initialize({
            flags: { ...FLAGS },
            ...ATTEMPT,
            initialState: saved,
        });
        const { CellsDocument } =
            await import("../../doenetml-core/src/cells/document");
        // A trap in the build, as a stack overflow is.
        vi.spyOn(
            CellsDocument.prototype,
            "_loadDocument",
        ).mockImplementationOnce(() => {
            throw new WebAssembly.RuntimeError("memory access out of bounds");
        });
        await expect(worker.returnDast()).rejects.toThrow(
            /memory access out of bounds/,
        );
        await worker.flushState();
        // Nothing is reported for the load that failed.
        expect(reports).toHaveLength(0);

        // The next load, of the same document in the same worker, restores
        // the student's state.
        await worker.setSource({
            source: SOURCE,
            dast: normalizeDocumentDast(lezerToDast(SOURCE)),
        });
        const root: any = await worker.returnDast();
        expect(
            root.elements.find((e: any) => e?.name === "boolean").data.props
                .value,
        ).toBe(true);
        expect(await worker.stateRestore()).toBe("restored");
    });

    it("reports to the host only with allowSaveState, and loads its state only with allowLoadState", async () => {
        const quiet = await open({ allowSaveState: false });
        await check(quiet.worker, quiet.root, true);
        await quiet.worker.flushState();
        expect(quiet.reports).toHaveLength(0);

        const host = await open({});
        await check(host.worker, host.root, true);
        await host.worker.flushState();
        const report = host.reports[0].state;

        const refused = await open({ allowLoadState: false }, report);
        expect(await refused.worker.stateRestore()).toBe("none");
        expect(refused.props("boolean").value).toBe(false);
    });

    it("ignores the removed allowLocalState flag of a host that still passes it", async () => {
        const first = await open({ allowLocalState: true });
        await check(first.worker, first.root, true);
        await first.worker.flushState();
        const second = await open(
            { allowLocalState: true },
            first.reports.at(-1)!.state,
        );
        expect(await second.worker.stateRestore()).toBe("restored");
        expect(second.props("boolean").value).toBe(true);
        // Nothing was kept in the browser: with no host state, it is fresh.
        const third = await open({ allowLocalState: true });
        expect(await third.worker.stateRestore()).toBe("none");
        expect(third.props("boolean").value).toBe(false);
    });

    it("loads fresh when the core cannot restore a state that passed the checks", async () => {
        const host = await open({});
        await check(host.worker, host.root, true);
        await host.worker.flushState();
        const broken = { ...host.reports[0].state, state: "not a state" };
        // Not `open`, which flushes and drops the load's own report.
        const worker = await start(SOURCE);
        const reports: CellsScoreAndState[] = [];
        worker.setStateReporter((r) => reports.push(r));
        await worker.initialize({
            flags: { ...FLAGS },
            ...ATTEMPT,
            initialState: broken,
        });
        const root = await worker.returnDast();
        // After any report the load queued.
        expect(await worker.stateRestore()).toBe("unrestorable");
        expect(
            (root.elements as any[]).find((e) => e?.name === "boolean").data
                .props.value,
        ).toBe(false);
        // It reports nothing of its own accord, which would replace the
        // saved work before the viewer holds its reports (ADR 0148).
        expect(reports).toHaveLength(0);
        // What the reader does is reported, for the viewer to keep back.
        await check(worker, root, true);
        await worker.flushState();
        expect(reports).toHaveLength(1);
    });

    it("writes a report the JavaScript viewer refuses as another version's", async () => {
        const host = await open({});
        await check(host.worker, host.root, true);
        await host.worker.flushState();
        // DocViewer's `savedStateIsReadable` compares this field alone.
        expect(host.reports[0].state.data_format_version).not.toBe(
            data_format_version,
        );
    });
});

describe("a solution's content, withheld until it is revealed", () => {
    const SOURCE = `<p>question</p>
<solution><p>solution-text</p></solution>`;

    async function loaded(flags: Record<string, unknown> = {}) {
        const worker = await start(SOURCE);
        await worker.initialize({ flags: { ...FLAGS, ...flags } });
        const root = await worker.returnDast();
        const solution = (root.elements as any[]).find(
            (e) => e?.name === "solution",
        );
        return { worker, root, solution };
    }

    it("sends no descendant of a closed solution, and all of it once revealed", async () => {
        const { worker, root, solution } = await loaded();
        expect(solution).toBeDefined();
        expect(JSON.stringify(root)).toContain("question");
        expect(JSON.stringify(root)).not.toContain("solution-text");

        const revealed = await worker.dispatchAction({
            component: "solution",
            actionName: "revealSolution",
            componentIdx: solution.data.id,
            args: {},
        });
        const text = JSON.stringify(revealed);
        expect(text).toContain("solution-text");
        expect(revealed.payload[solution.data.id]).toMatchObject({
            changedState: { open: true },
        });
        // The new children reach the renderer whole.
        expect(
            Object.values(revealed.payload).some(
                (u: any) => u.newFlatDastElement !== undefined,
            ),
        ).toBe(true);
    });

    it("sends a solution open, with its content, under solutionDisplayMode displayed", async () => {
        const { root, solution } = await loaded({
            solutionDisplayMode: "displayed",
        });
        expect(solution.data.props.open).toBe(true);
        expect(JSON.stringify(root)).toContain("solution-text");
    });

    it("withholds what an aside that postpones rendering holds until it is opened", async () => {
        const worker = await start(
            `<aside postponeRendering><title>Aside</title><p>aside-text</p></aside>`,
        );
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        const text = JSON.stringify(root);
        expect(text).toContain("aside");
        expect(text).not.toContain("aside-text");
    });
});

describe("diagnostics through the worker", () => {
    it("sends each diagnostic with its code, args, level and position", async () => {
        const source = `<p>$nope</p>\n<graph name="g"/>`;
        const worker = await start(source);
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        const diagnostics = root.diagnostics!;

        const reference = diagnostics.find((d) => d.code === "doenet-e0104");
        expect(reference).toMatchObject({
            type: "error",
            args: { reference: "$nope" },
        });
        // The reference, where it is written.
        expect(reference!.position!.start).toMatchObject({
            line: 1,
            column: 4,
        });

        const a11y = diagnostics.find((d) => d.type === "accessibility");
        expect(a11y).toMatchObject({ code: "doenet-a0001", level: 1 });
        // Narrowed to the opening tag's `<graph`.
        expect(a11y!.position).toMatchObject({
            start: { line: 2, column: 1 },
            end: { line: 2, column: 7 },
        });

        // In document order.
        expect(diagnostics.indexOf(reference!)).toBeLessThan(
            diagnostics.indexOf(a11y!),
        );
    });

    it("lists an element's diagnostic before its contents', as written", async () => {
        // The core numbers an element after its contents, so it lists the
        // graph's finding after the reference inside it.
        const source = `<graph name="g"><point>($nope, 1)</point></graph>`;
        const worker = await start(source);
        await worker.initialize({ flags: FLAGS });
        const diagnostics = (await worker.returnDast()).diagnostics!;
        expect(diagnostics.map((d) => d.code)).toEqual([
            "doenet-a0001",
            "doenet-e0104",
        ]);
    });
});

describe("variant information for a host", () => {
    const SOURCE = `<variantControl numVariants="3" variantNames="x y z"/>
<selectFromSequence name="n" from="1" to="10"/>
<p>$n</p><p>more</p>`;

    it("gives the document's structure and the variant it loaded as, in the callbacks' shapes", async () => {
        const worker = await start(SOURCE);
        expect(await worker.documentStructure()).toBeNull();
        await worker.initialize({
            flags: FLAGS,
            activityId: "act",
            docId: "doc",
            requestedVariantIndex: 2,
        });
        await worker.returnDast();

        expect(await worker.documentStructure()).toEqual({
            activityId: "act",
            docId: "doc",
            args: {
                allPossibleVariants: ["x", "y", "z"],
                baseComponentCounts: {
                    variantControl: 1,
                    selectFromSequence: 1,
                    p: 2,
                },
            },
        });
        const generated = await worker.generatedVariant();
        expect(generated).toMatchObject({
            activityId: "act",
            docId: "doc",
            allPossibleVariants: ["x", "y", "z"],
            variantInfo: { index: 2, name: "y" },
        });
        expect((generated!.variantInfo as any).subvariants).toHaveLength(1);
    });

    it("lists the variants of a load that names none, as the first", async () => {
        const worker = await start(SOURCE);
        await worker.initialize({ flags: FLAGS });
        await worker.returnDast();
        expect(
            (await worker.documentStructure())!.args.allPossibleVariants,
        ).toEqual(["x", "y", "z"]);
        // ADR 0120, drift 3: the first variant, as every consumer loads it.
        expect((await worker.generatedVariant())!.allPossibleVariants).toEqual([
            "x",
            "y",
            "z",
        ]);
    });
});

describe("events for a host", () => {
    async function recording(source: string, flags = {}) {
        const worker = await start(source);
        const events: CellsEvent[] = [];
        worker.setEventSender((e) => events.push(e));
        await worker.initialize({
            flags: { ...FLAGS, ...flags },
            activityId: "act",
            docId: "doc",
            attemptNumber: 1,
        });
        const root = await worker.returnDast();
        // What the load records (`experienced`) has its own test.
        events.length = 0;
        const id = (name: string) =>
            (root.elements as any[]).find((e) => e?.name === name).data.id;
        const parsed = () =>
            events.map((e) => ({
                ...e,
                object: JSON.parse(e.object),
                result: JSON.parse(e.result),
                context: JSON.parse(e.context),
            }));
        return { worker, events, id, parsed };
    }

    // The fields the JavaScript core's `Core.performRecordEvent` writes.
    const ENVELOPE = [
        "activityId",
        "attemptNumber",
        "cid",
        "context",
        "docId",
        "object",
        "result",
        "timestamp",
        "variantIndex",
        "verb",
        "version",
    ];

    it("records a submission as the JavaScript core does", async () => {
        const { worker, events, id, parsed } = await recording(
            `<answer name="ans" maxNumAttempts="3"><mathInput name="mi"/>x</answer>`,
        );
        const type = (text: string) =>
            worker.dispatchAction({
                component: "mathInput",
                actionName: "updateValue",
                componentIdx: id("mathInput"),
                args: { text },
            });
        const submit = () =>
            worker.dispatchAction({
                component: "answer",
                actionName: "submitAnswer",
                componentIdx: id("answer"),
                args: {},
            });
        await type("y");
        await submit();
        await type("x");
        await submit();

        expect(Object.keys(events[0]).sort()).toEqual(ENVELOPE);
        const submitted = parsed().filter((e) => e.verb === "submitted");
        expect(submitted).toHaveLength(2);
        expect(submitted[0]).toMatchObject({
            activityId: "act",
            docId: "doc",
            attemptNumber: 1,
            variantIndex: 1,
            version: "0.2.0",
            object: {
                componentIdx: id("answer"),
                componentType: "answer",
                answerNumber: 1,
                rootName: "ans",
            },
            result: {
                response: ["y"],
                responseText: ["y"],
                responseSources: ["mi"],
                componentTypes: ["math"],
                creditAchieved: 0,
                numSubmissions: 1,
                maxNumAttempts: 3,
                numAttemptsLeft: 2,
            },
            context: {},
        });
        expect(submitted[1].result).toMatchObject({
            response: ["x"],
            creditAchieved: 1,
            numSubmissions: 2,
            numAttemptsLeft: 1,
        });
        expect(Number.isNaN(Date.parse(submitted[0].timestamp))).toBe(false);
    });

    it("records a matching's check work as the JavaScript core does, numbered with the answers", async () => {
        // CORE-REQUESTS row 102: a block scored as one submits as an
        // answer does, its type its own (`submitScoredComponentResponses`).
        // Each premise's responses are a list, by the numbers written.
        const { worker, id, parsed } = await recording(
            `<answer name="a"><mathInput/>x</answer>
            <matching name="m2" shuffleOrder="false" allowMultipleMatches><label>L</label>
                <match><premise>one</premise><response>uno</response></match>
                <match><premise>two</premise><response>dos</response></match>
                <match><premise>three</premise><response>tres</response></match>
                <premise>four</premise>
            </matching>`,
        );
        const act = (actionName: string, args: object) =>
            worker.dispatchAction({
                component: "matching",
                actionName,
                componentIdx: id("matching"),
                args,
            });
        for (const [premiseSlot, responseSlot] of [
            [1, 3],
            [2, 2],
            [3, 1],
            [3, 2],
        ]) {
            await act("setMatch", { premiseSlot, responseSlot });
        }
        await act("submitAnswer", {});
        await act("clearMatches", {});
        const submitted = parsed().filter((e) => e.verb === "submitted");
        expect(submitted).toHaveLength(1);
        expect(submitted[0]).toMatchObject({
            object: {
                componentIdx: id("matching"),
                componentType: "matching",
                answerNumber: 2,
                rootName: "m2",
            },
            result: {
                response: [[3], [2], [1, 2], []],
                responseText: ["tres", "dos", "uno, dos", ""],
                componentTypes: Array(4).fill("numberList"),
                numSubmissions: 1,
            },
        });
    });

    it("sorts a card sort's cards into piles and records its check work as the JavaScript core does", async () => {
        // CORE-REQUESTS row 101: a `<cardSort>` drawn by `<matching>`'s
        // renderer in its open mode; its cards named by their places
        // shown.
        const { worker, id, parsed } = await recording(
            `<cardSort name="cs" shuffleOrder="false"><pile><card>a1</card><card>a2</card></pile><card>c</card></cardSort>`,
        );
        const act = (actionName: string, args: object) =>
            worker.dispatchAction({
                component: "matching",
                actionName,
                componentIdx: id("matching"),
                args,
            });
        const root = await worker.returnDast();
        const sort = (root.elements as any[]).find(
            (e) => e?.name === "matching",
        );
        expect(sort.data.props).toMatchObject({
            openSort: true,
            numPremises: 3,
            numResponses: 0,
            allowMultipleMatches: false,
            matchedResponseSlots: [[], [], []],
            piles: [],
            numPilesHint: null,
            premisesLabel: "Cards",
            responsesLabel: "Piles",
        });
        const changed = async (actionName: string, args: object) => {
            const response = (await act(actionName, args)) as any;
            return Object.values(response.payload).find(
                (u: any) => u.type === "elementUpdate",
            ) as any;
        };
        expect(
            (
                await changed("setMatchWith", {
                    premiseSlot: 2,
                    ontoPremiseSlot: 1,
                })
            ).changedState,
        ).toMatchObject({
            matchedResponseSlots: [[1], [1], []],
            piles: [{ pile: 1, cardSlots: [1, 2] }],
        });
        expect(
            (await changed("setMatch", { premiseSlot: 3, pile: "new" }))
                .changedState,
        ).toMatchObject({
            matchedResponseSlots: [[1], [1], [2]],
            piles: [
                { pile: 1, cardSlots: [1, 2] },
                { pile: 2, cardSlots: [3] },
            ],
        });
        await act("submitAnswer", {});
        const submitted = parsed().filter((e) => e.verb === "submitted");
        expect(submitted).toHaveLength(1);
        expect(submitted[0]).toMatchObject({
            object: {
                componentType: "cardSort",
                answerNumber: 1,
                rootName: "cs",
            },
            result: {
                response: [1, 1, 2],
                responseText: ["pile 1: a1", "pile 1: a2", "pile 2: c"],
                componentTypes: ["integer", "integer", "integer"],
                creditAchieved: 1,
                numSubmissions: 1,
            },
        });
    });

    it("names each response's source by the shortest path that reaches it, null for none", async () => {
        const sources = async (source: string) => {
            const { worker, id, parsed } = await recording(source);
            await worker.dispatchAction({
                component: "answer",
                actionName: "submitAnswer",
                componentIdx: id("answer"),
                args: {},
            });
            return parsed().find((e) => e.verb === "submitted")?.result
                .responseSources;
        };
        expect(
            await sources(
                `<answer name="a"><textInput name="ti"/><award>hi</award></answer>`,
            ),
        ).toEqual(["ti"]);
        expect(
            await sources(`<answer><textInput/><award>hi</award></answer>`),
        ).toEqual([null]);
        expect(
            await sources(
                `<answer name="a"><p name="s"><mathInput name="m"/></p><award>x</award></answer>`,
            ),
        ).toEqual(["m"]);
        // Where another bears the name too, through what holds it.
        expect(
            await sources(
                `<answer name="a"><p name="s"><mathInput name="m"/></p><award>x</award></answer><p name="t"><math name="m">3</math></p>`,
            ),
        ).toEqual(["s.m"]);
    });

    it("records an input's entry as the JavaScript core does: answered or selected, only on a change, with its answer", async () => {
        const { worker, id, parsed } = await recording(
            `<answer name="a"><mathInput name="mi"/><award>x+1</award></answer><booleanInput name="b"/><p>one</p>`,
        );
        const enter = (component: string, actionName: string, args: object) =>
            worker.dispatchAction({
                component,
                actionName,
                componentIdx: id(component),
                args,
            });
        await enter("mathInput", "updateValue", { text: "x+1" });
        // The same value again changes nothing, and records nothing.
        await enter("mathInput", "updateValue", { text: "x+1" });
        await enter("booleanInput", "updateBoolean", { boolean: true });
        const recorded = parsed().filter(
            (e) => e.verb === "answered" || e.verb === "selected",
        );
        expect(recorded).toHaveLength(2);
        expect(recorded[0]).toMatchObject({
            verb: "answered",
            object: {
                componentIdx: id("mathInput"),
                componentType: "mathInput",
            },
            // The expression's tree, as the JavaScript core sends it.
            result: { response: ["+", "x", 1], responseText: "x + 1" },
            context: { answerAncestor: id("answer") },
        });
        expect(recorded[1]).toMatchObject({
            verb: "selected",
            object: {
                componentIdx: id("booleanInput"),
                componentType: "booleanInput",
            },
            result: { response: true, responseText: "true" },
            context: {},
        });
    });

    it("records a matrix or a fraction input's box answered, as the JavaScript core does, and a number input not", async () => {
        const { worker, id, parsed } = await recording(
            `<answer name="a"><matrixInput name="m" numRows="1" numColumns="1"/><award>[[1]]</award></answer><fractionInput name="f"/><numberInput name="n"/>`,
        );
        // The boxes are rendered as math inputs, and their actions name that.
        const root = await worker.returnDast();
        const boxes = (root.elements as any[])
            .filter((e) => e?.name === "mathInput")
            .map((e) => e.data.id);
        const enter = (component: string, componentIdx: number, args: object) =>
            worker.dispatchAction({
                component,
                actionName: "updateValue",
                componentIdx,
                args,
            });
        await enter("mathInput", boxes[0], { text: "1" });
        await enter("mathInput", boxes[1], { text: "3" });
        await enter("numberInput", id("numberInput"), { value: 4 });
        const recorded = parsed().filter((e) => e.verb === "answered");
        expect(recorded.map((e) => e.object)).toEqual([
            {
                componentIdx: boxes[0],
                componentType: "_matrixComponentInput",
            },
            {
                componentIdx: boxes[1],
                componentType: "_fractionInputComponent",
            },
        ]);
        // Neither names the answer it is in (compared in `events.test.ts`).
        expect(recorded[0].context).toEqual({});
        expect(recorded[1].context).toEqual({});
        expect(recorded.map((e) => e.result.responseText)).toEqual(["1", "3"]);
    });

    it("records the document experienced when it is loaded", async () => {
        const worker = await start(`<p>one</p>`);
        const events: CellsEvent[] = [];
        worker.setEventSender((e) => events.push(e));
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        const document = (root.elements as any[]).find(
            (e) => e?.name === "document",
        );
        expect(events.map((e) => e.verb)).toEqual(["experienced"]);
        expect(JSON.parse(events[0].object)).toEqual({
            componentIdx: document.data.id,
            componentType: "document",
        });
    });

    it("records a drag as the JavaScript core does", async () => {
        const { worker, id, parsed } = await recording(
            `<graph><point name="P">(1,2)</point></graph>`,
        );
        await worker.dispatchAction({
            component: "point",
            actionName: "move",
            componentIdx: id("point"),
            args: { x: 3, y: 4 },
        });
        expect(parsed()).toMatchObject([
            {
                verb: "interacted",
                object: { componentIdx: id("point"), componentType: "point" },
                result: { x: 3, y: 4 },
            },
        ]);
    });

    // What the JavaScript core records for each, read in a browser from the
    // viewer that runs it (#2941); a line's and a curve's there name only
    // the component.
    const G = (inside: string) => `<graph>${inside}</graph>`;
    const INTERACTIONS: [
        string,
        string,
        [string, object][],
        [string, object][],
        string?,
    ][] = [
        [
            "lineSegment",
            G(`<lineSegment endpoints="(1,1) (5,5)"/>`),
            [
                [
                    "moveLineSegment",
                    { point1coords: [2, 2], point2coords: [6, 6] },
                ],
                ["moveLineSegment", { point2coords: [7, 7] }],
            ],
            [
                ["interacted", { point1: [2, 2], point2: [6, 6] }],
                ["interacted", { point2: [7, 7] }],
            ],
        ],
        [
            "line",
            G(`<line through="(1,1) (5,5)"/>`),
            [["moveLine", { point1coords: [2, 2], point2coords: [6, 6] }]],
            [["interacted", { point1: [2, 2], point2: [6, 6] }]],
        ],
        [
            "ray",
            G(`<ray endpoint="(1,1)" through="(5,5)"/>`),
            [["moveRay", { endpointcoords: [2, 2], throughcoords: [6, 6] }]],
            [["interacted", { endpoint: [2, 2], through: [6, 6] }]],
        ],
        [
            "polygon",
            G(`<polygon vertices="(0,0) (6,0) (0,6)"/>`),
            [
                [
                    "movePolygon",
                    { pointCoords: { 0: [1, 1], 1: [7, 1], 2: [1, 7] } },
                ],
            ],
            [
                [
                    "interacted",
                    {
                        pointCoordinates: [
                            [1, 1],
                            [7, 1],
                            [1, 7],
                        ],
                    },
                ],
            ],
        ],
        [
            "updateValue",
            `<text name="t">a</text><updateValue target="$t" newValue="b" type="text"/>`,
            [["updateValue", {}]],
            [["selected", { response: "b", responseText: "b" }]],
        ],
        [
            "updateValue",
            `<math name="m">x</math><updateValue target="$m" newValue="x+1"/>`,
            [["updateValue", {}]],
            [["selected", { response: ["+", "x", 1], responseText: "x + 1" }]],
        ],
        [
            "vector",
            G(`<vector tail="(1,1)" head="(5,5)"/>`),
            [["moveVector", { headcoords: [6, 6] }]],
            [["interacted", { head: [6, 6] }]],
        ],
        [
            "circle",
            G(`<circle center="(1,1)" radius="4"/>`),
            [["moveCircle", { center: [2, 2] }]],
            [["interacted", { center: [2, 2] }]],
        ],
        [
            "polygon",
            G(`<polygon vertices="(0,0) (6,0) (0,6)"/>`),
            [["movePolygon", { pointCoords: { 1: [7, 1] } }]],
            [["interacted", { pointCoordinates: { 1: [7, 1] } }]],
        ],
        [
            "curve",
            G(`<curve through="(0,0) (3,3) (6,0)"/>`),
            [
                [
                    "moveThroughPoint",
                    { throughPointInd: 1, throughPoint: [4, 4] },
                ],
            ],
            [["interacted", { throughPoint1: [4, 4] }]],
        ],
        [
            "math",
            G(`<math anchor="(3,3)">x</math>`),
            [["moveMath", { x: 4, y: 5 }]],
            [["interacted", { x: 4, y: 5 }]],
        ],
        [
            "graph",
            G(""),
            [["changeBoundingBox", { xMin: -5, xMax: 5, yMin: -4, yMax: 4 }]],
            [["interacted", { xMin: -5, xMax: 5, yMin: -4, yMax: 4 }]],
        ],
        [
            "spreadsheet",
            `<spreadsheet minNumRows="2" minNumColumns="2"/>`,
            [["onChange", { changes: [[0, 1, "", "5"]], source: "edit" }]],
            [["interacted", { "0,1": "5" }]],
        ],
        [
            "hint",
            `<hint><p>x</p></hint>`,
            [
                ["toggle", { open: true }],
                ["toggle", { open: false }],
            ],
            [
                ["viewed", {}],
                ["closed", {}],
            ],
        ],
        [
            "solution",
            `<solution><p>x</p></solution>`,
            [
                ["revealSolution", {}],
                ["closeSolution", {}],
            ],
            [
                ["viewed", {}],
                ["closed", {}],
            ],
        ],
        [
            "subsetOfRealsInput",
            `<subsetOfRealsInput/>`,
            [["clear", {}]],
            [
                [
                    "interacted",
                    {
                        cleared: true,
                        intervalsFromSubset: [],
                        pointsFromSubset: [],
                        additionalPoints: [],
                    },
                ],
            ],
        ],
        [
            "orbitalDiagramInput",
            `<orbitalDiagramInput/>`,
            [["addRow", {}]],
            [
                [
                    "interacted",
                    {
                        rows: [
                            { orbitalText: "", boxes: [] },
                            { orbitalText: "", boxes: [] },
                        ],
                    },
                ],
            ],
        ],
        [
            "updateValue",
            `<number name="n">1</number><updateValue target="$n" newValue="$n+1"/>`,
            [["updateValue", {}]],
            [["selected", { response: 2, responseText: "2" }]],
        ],
        [
            "paginatorControls",
            `<paginatorControls paginator="$pg"/><paginator name="pg"><p>a</p><p>b</p></paginator>`,
            [["setPage", { number: 2 }]],
            [["selected", { response: 2, responseText: "2" }]],
            "paginator",
        ],
        // What a drag's own attribute forbids is no interaction.
        [
            "circle",
            G(`<circle center="(1,1)" draggable="false"/>`),
            [["moveCircle", { center: [2, 2] }]],
            [],
        ],
    ];
    it.each(INTERACTIONS)(
        "records a reader's actions on a <%s> as the JavaScript core does: %s",
        async (name, source, actions, expected, recordedAs = name) => {
            const { worker, id: drawn, parsed } = await recording(source);
            // A curve is drawn by the polyline's renderer.
            const id = (type: string) =>
                drawn(type === "curve" ? "polyline" : type);
            for (const [actionName, args] of actions) {
                await worker.dispatchAction({
                    component: name,
                    actionName,
                    componentIdx: id(name),
                    args: args as Record<string, any>,
                });
            }
            expect(
                parsed().map(({ verb, object, result }) => ({
                    verb,
                    object,
                    result,
                })),
            ).toEqual(
                expected.map(([verb, result]) => ({
                    verb,
                    object: {
                        componentIdx: id(recordedAs),
                        componentType: recordedAs,
                    },
                    result,
                })),
            );
        },
    );

    it("records one event for a drag its moves name, at its end (ADR 0120 A20)", async () => {
        const { worker, id, parsed } = await recording(
            `<graph><point name="P">(1,2)</point></graph><p name="p">$P</p>`,
        );
        const move = (x: number, y: number, drag: object) =>
            worker.dispatchAction({
                component: "point",
                actionName: "move",
                componentIdx: id("point"),
                args: { x, y, drag },
            });
        await move(2, 3, { id: 7 });
        await move(3, 4, { id: 7 });
        expect(parsed(), "no event while the drag is under way").toEqual([]);
        await move(3, 4, { id: 7, end: true });
        expect(parsed()).toMatchObject([
            {
                verb: "interacted",
                object: { componentIdx: id("point"), componentType: "point" },
                result: { x: 3, y: 4 },
            },
        ]);
    });

    it("routes a video's player actions, changing nothing, and records the JavaScript core's events for them", async () => {
        const { worker, id, parsed } = await recording(
            `<video name="v" youtube="tJ4ypc5L6uU" />`,
        );
        const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
        try {
            const send = (actionName: string, args: Record<string, unknown>) =>
                worker.dispatchAction({
                    component: "video",
                    actionName,
                    componentIdx: id("video"),
                    args,
                });
            await send("recordVideoReady", { duration: 60 });
            await send("recordVideoStarted", {
                beginTime: 0,
                duration: 60,
                rate: 1,
            });
            await send("recordVideoWatched", {
                beginTime: 0,
                endTime: 10,
                duration: 60,
                rates: [{ startingPoint: 0, rate: 1 }],
            });
            await send("recordVideoPaused", { endTime: 10, duration: 60 });
            await send("recordVideoSkipped", {
                beginTime: 10,
                endTime: 30,
                duration: 60,
            });
            await send("recordVideoCompleted", { duration: 60 });
            await send("recordVideoSourceChanged", {});
            await send("setTime", { time: 5 });
            // Every one is routed: none is an action the cells document
            // does not know.
            expect(
                warn.mock.calls.filter(([m]) =>
                    String(m).includes("no renderer action"),
                ),
            ).toEqual([]);
        } finally {
            warn.mockRestore();
        }
        const object = {
            componentIdx: id("video"),
            componentType: "video",
            duration: 60,
        };
        expect(parsed()).toMatchObject([
            {
                verb: "played",
                object,
                result: {},
                context: { startingPoint: 0, rate: 1 },
            },
            {
                verb: "watched",
                object,
                context: {
                    startingPoint: 0,
                    endingPoint: 10,
                    rates: [{ startingPoint: 0, rate: 1 }],
                },
            },
            { verb: "paused", object, context: { endingPoint: 10 } },
            {
                verb: "skipped",
                object,
                context: { startingPoint: 10, endingPoint: 30 },
            },
            { verb: "completed", object, context: {} },
        ]);
    });

    it("records no drag for a move a newer one superseded", async () => {
        const { worker, id, parsed } = await recording(
            `<graph><point name="P">(1,2)</point></graph>`,
        );
        const move = (x: number) =>
            worker.dispatchAction({
                component: "point",
                actionName: "move",
                componentIdx: id("point"),
                args: { x, y: 4 },
            });
        await Promise.all([move(3), move(5)]);
        expect(parsed().map((e) => e.result)).toEqual([{ x: 5, y: 4 }]);
    });

    it("records nothing under allowSaveEvents false, nor what a read-only document refused", async () => {
        for (const flags of [{ allowSaveEvents: false }, { readOnly: true }]) {
            const { worker, events, id } = await recording(
                `<graph><point>(1,2)</point></graph>`,
                flags,
            );
            await worker.dispatchAction({
                component: "point",
                actionName: "move",
                componentIdx: id("point"),
                args: { x: 3, y: 4 },
            });
            expect(events).toHaveLength(0);
        }
    });
});

describe("a solution that needs the host's permission", () => {
    async function withSolution(allow: boolean | null | "fails") {
        const worker = await start(`<solution><p>solution-text</p></solution>`);
        const asked: number[] = [];
        if (allow !== null) {
            worker.setSolutionViewRequester(async (componentIdx) => {
                asked.push(componentIdx);
                if (allow === "fails") throw Error("no host");
                return { allowView: allow };
            });
        }
        const events: CellsEvent[] = [];
        worker.setEventSender((e) => events.push(e));
        await worker.initialize({
            flags: { ...FLAGS, solutionDisplayMode: "buttonRequirePermission" },
        });
        const root = await worker.returnDast();
        // What the load records (`experienced`) has its own test.
        events.length = 0;
        const solution = (root.elements as any[]).find(
            (e) => e?.name === "solution",
        );
        const response = await worker.dispatchAction({
            component: "solution",
            actionName: "revealSolution",
            componentIdx: solution.data.id,
            args: {},
        });
        return { asked, events, response, id: solution.data.id };
    }

    it("opens only when the host allows it, and records that it was viewed", async () => {
        const allowed = await withSolution(true);
        expect(allowed.asked).toEqual([allowed.id]);
        expect(JSON.stringify(allowed.response)).toContain("solution-text");
        expect(allowed.events.map((e) => e.verb)).toEqual(["viewed"]);
        expect(JSON.parse(allowed.events[0].object)).toEqual({
            componentIdx: allowed.id,
            componentType: "solution",
        });

        const refused = await withSolution(false);
        expect(refused.asked).toEqual([refused.id]);
        expect(refused.response).toEqual({ payload: {} });
        expect(refused.events).toHaveLength(0);
    });

    it("stays closed with no one to ask", async () => {
        vi.spyOn(console, "warn").mockImplementation(() => {});
        const unasked = await withSolution(null);
        expect(unasked.response).toEqual({ payload: {} });
        vi.restoreAllMocks();
    });

    it("stays closed when asking the host fails", async () => {
        vi.spyOn(console, "error").mockImplementation(() => {});
        const failed = await withSolution("fails");
        expect(failed.asked).toEqual([failed.id]);
        expect(failed.response).toEqual({ payload: {} });
        expect(failed.events).toHaveLength(0);
        vi.restoreAllMocks();
    });
});

// A renderer action the document can't take is a refused request, sent with
// the action's response for the renderer to tell at the element (step D).
describe("a renderer action the document can't take", () => {
    it("is refused at its element, or at no element when there is none", async () => {
        const worker = await start(`<p name="p">hello</p>`);
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        const p = (root.elements as any[]).find((e) => e?.name === "p");

        const unknown = worker._cells.dispatch(
            {
                component: "p",
                actionName: "flyAway",
                componentIdx: p.data.id,
                args: {},
            },
            () => true,
        );
        expect(unknown.response.refusedRequests).toEqual([
            {
                component: p.data.id,
                code: "cells-action-unknown",
                message: expect.stringContaining("flyAway"),
                reason: "notAllowedNow",
            },
        ]);
        expect(unknown.response.payload).toEqual({});

        // An id the tree doesn't have: the renderer has no element to tell
        // it after, so the prototype's note for it is never drawn.
        const missing = worker._cells.dispatch(
            {
                component: "p",
                actionName: "flyAway",
                componentIdx: 99999,
                args: {},
            },
            () => true,
        );
        expect(missing.response.refusedRequests).toEqual([
            expect.objectContaining({
                code: "cells-action-no-element",
                reason: "notAllowedNow",
            }),
        ]);
        expect(root.elements[99999]).toBeUndefined();
    });
});

// A change whose rebuild asks past the size budget is refused (#3042): the
// call's update says so in its `refusedRequests`, once, at the input, and
// nothing of it enters the tree or the diagnostics (step D: no message
// appears and disappears as values change).
describe("a rebuild past the size budget, refused where the change was made", () => {
    const SOURCE = `<numberInput name="n" value="2"><label>n</label></numberInput>
<repeatForSequence name="a" length="$n" maxNumber="1e9">
  <repeatForSequence name="b" length="$n" maxNumber="1e9"><number>1</number></repeatForSequence>
</repeatForSequence>`;

    /** An `updateValue` of input `id` to `value`, through the session, which
     * returns the call's update too. */
    function setter(worker: any, id: number) {
        return (value: number) =>
            worker._cells.dispatch(
                {
                    component: "numberInput",
                    actionName: "updateValue",
                    componentIdx: id,
                    args: { value },
                },
                () => true,
            );
    }

    it("is a refused request at the input, in that update alone", async () => {
        const worker = await start(SOURCE);
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        const input = (root.elements as any[]).find(
            (e) => e?.name === "numberInput",
        );
        const set = setter(worker, input.data.id);

        const refused = set(3000);
        expect(refused.result.ok).toBe(true);
        expect(refused.result.refusedRequests).toHaveLength(1);
        const said = refused.result.refusedRequests[0];
        expect(said).toMatchObject({
            component: input.data.id,
            reason: "tooLarge",
            code: "cells-too-large",
        });
        expect(said.property).toBeUndefined();
        expect(said.message).toMatch(/^A change was refused/);
        expect(said.position.start.line).toBe(1);
        // No error box enters the tree, and no diagnostic is kept.
        const boxes = Object.values(refused.response.payload).filter(
            (u: any) => u.newFlatDastElement?.type === "error",
        );
        expect(boxes).toHaveLength(0);
        expect(
            (await worker.diagnostics()).some(
                (d) => d.code === "cells-too-large",
            ),
        ).toBe(false);
        // The renderer is sent it with the action's response, to tell it
        // at the input for a moment.
        expect(refused.response.refusedRequests).toEqual([
            {
                component: input.data.id,
                code: "cells-too-large",
                message: said.message,
                reason: "tooLarge",
            },
        ]);

        // The next good tick refuses nothing.
        const accepted = set(3);
        expect(accepted.result.refusedRequests).toEqual([]);
        expect(accepted.response.refusedRequests).toBeUndefined();
    });

    it("names the input of the repeat's iteration whose change was refused", async () => {
        const worker = await start(
            `<repeatForSequence name="r" length="3"><numberInput name="k" value="1"><label>k</label></numberInput>` +
                `<repeatForSequence length="$k" maxNumber="1e9"><repeatForSequence length="$k" maxNumber="1e9"><number>1</number></repeatForSequence></repeatForSequence>` +
                `</repeatForSequence>`,
        );
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        const inputs = (root.elements as any[]).filter(
            (e) => e?.name === "numberInput",
        );
        expect(inputs).toHaveLength(3);
        const refused = setter(worker, inputs[1].data.id)(3000);
        // The second iteration's input, not the first's, which the same
        // source wrote.
        expect(
            refused.result.refusedRequests.map((r: any) => r.component),
        ).toEqual([inputs[1].data.id]);
    });
});

// The JavaScript viewer's `force*` props (`forceRendererState`), which the
// cells worker takes as flags: each draws the document as forced, and none
// changes anything when left out.
describe("the force flags", () => {
    const SOURCE = `<answer name="a" showCorrectness="false"><mathInput name="mi"/><award>x</award></answer><p disabled="false"><textInput name="ti"/></p><graph><point>(1,2)</point></graph><updateValue name="u" target="$n" newValue="2"/><number name="n">1</number><solution name="s"><p>sol</p></solution>`;

    async function drawn(flags: Record<string, unknown>) {
        const worker = await start(SOURCE);
        await worker.initialize({ flags: { ...FLAGS, ...flags } });
        const root = await worker.returnDast();
        const all = (name: string) =>
            (root.elements as any[]).filter((e) => e?.name === name);
        const errors = (root.elements as any[]).filter(
            (e) => e?.type === "error",
        );
        return {
            root,
            all,
            errors,
            props: (name: string) => all(name)[0]?.data.props,
        };
    }

    it("change nothing when left out or false", async () => {
        const plain = await drawn({});
        const off = await drawn({
            forceDisable: false,
            forceShowCorrectness: false,
            forceShowSolution: false,
            forceUnsuppressCheckWork: false,
        });
        expect(JSON.stringify(off.root)).toEqual(JSON.stringify(plain.root));
        expect(plain.props("textInput").disabled).toBe(false);
        expect(plain.props("answer").showCorrectness).toBe(false);
        // This core shows check work and solutions already: these two
        // draw nothing differently.
        const both = await drawn({
            forceShowSolution: true,
            forceUnsuppressCheckWork: true,
        });
        expect(JSON.stringify(both.root)).toEqual(JSON.stringify(plain.root));
    });

    it("forceDisable disables every input, button and answer, over a written disabled false, with no error", async () => {
        const plain = await drawn({});
        const { props, errors } = await drawn({ forceDisable: true });
        expect(props("textInput").disabled).toBe(true);
        expect(props("mathInput").disabled).toBe(true);
        expect(props("answer").disabled).toBe(true);
        expect(props("updateValue").disabled).toBe(true);
        expect(errors).toEqual(plain.errors);
    });

    it("readOnly and forceDisable leave a paginator's controls as written", async () => {
        const source = `<paginatorControls paginator="$pgn" name="pc"/><paginatorControls paginator="$pgn" name="off" disabled/><paginator name="pgn"><section><p>one</p></section><section><p>two</p></section></paginator><textInput name="ti"/>`;
        for (const flags of [{ readOnly: true }, { forceDisable: true }]) {
            const worker = await start(source);
            await worker.initialize({ flags: { ...FLAGS, ...flags } });
            const root = await worker.returnDast();
            const all = (name: string) =>
                (root.elements as any[]).filter((e) => e?.name === name);
            expect(
                all("paginatorControls").map((e) => e.data.props.disabled),
            ).toEqual([false, true]);
            expect(all("textInput")[0].data.props.disabled).toBe(true);
        }
    });

    it("readOnly draws every input disabled, as forceDisable does", async () => {
        const plain = await drawn({});
        const { props, errors } = await drawn({ readOnly: true });
        expect(props("textInput").disabled).toBe(true);
        expect(props("mathInput").disabled).toBe(true);
        expect(errors).toEqual(plain.errors);
    });

    it("forceShowCorrectness shows correctness, over an answer's and the host's", async () => {
        expect(
            (await drawn({ forceShowCorrectness: true })).props("answer")
                .showCorrectness,
        ).toBe(true);
        expect(
            (
                await drawn({
                    showCorrectness: false,
                    forceShowCorrectness: true,
                })
            ).props("answer").showCorrectness,
        ).toBe(true);
    });

    it("take a change through setFlags: one new load, and a flag left out keeps its value", async () => {
        const worker = await start(SOURCE);
        await worker.initialize({ flags: FLAGS });
        const root = await worker.returnDast();
        const textInput = () =>
            (root.elements as any[]).find((e) => e?.name === "textInput");
        const disabled = (reply: any) =>
            Object.values(reply.changes?.elements ?? {}).find(
                (u: any) => u.element?.type === "textInput",
            ) as any;
        expect(textInput().data.props.disabled).toBe(false);
        const forced = await worker.setFlags({ forceDisable: true } as any);
        expect(forced.ok).toBe(true);
        expect(disabled(forced)?.element.properties.disabled).toBe(true);
        // Another flag alone leaves forceDisable as it was.
        const again = await worker.setFlags({ showHints: false });
        expect(disabled(again)?.element.properties.disabled ?? true).toBe(true);
        const released = await worker.setFlags({ forceDisable: false } as any);
        expect(disabled(released)?.element.properties.disabled).toBe(false);
    });

    it("forceShowSolution shows the solutions solutionDisplayMode none withholds", async () => {
        const button = await drawn({});
        const none = await drawn({ solutionDisplayMode: "none" });
        const forced = await drawn({
            solutionDisplayMode: "none",
            forceShowSolution: true,
        });
        expect(JSON.stringify(none.root)).not.toEqual(
            JSON.stringify(button.root),
        );
        expect(JSON.stringify(forced.root)).toEqual(
            JSON.stringify(button.root),
        );
    });
});

// The core API's calls (ADR 0120, migration step 6): what a viewer that
// makes property requests and the verbs calls, each answered with the
// viewer-facing part of its result.
describe("the core API's calls", () => {
    /** Stop its clock and free its document; as a hosted core, so the
     * test's own scope is not closed. */
    async function end(worker: InstanceType<typeof CellsCoreWorker>) {
        worker._isHostedCore = true;
        await worker.terminate();
    }

    async function loaded(source: string, flags = {}) {
        const worker = await start(source);
        await worker.initialize({ flags: { ...FLAGS, ...flags } });
        const reply = await worker.loadDocument();
        const id = (name: string) =>
            Number(
                (
                    Object.values(reply.changes!.elements).find(
                        (u: any) => u.element?.type === name,
                    ) as any
                ).element.id,
            );
        return { worker, reply, id };
    }

    it("loads with the whole tree as its changes", async () => {
        const { worker, reply } = await loaded(`<p>Hi <text>there</text></p>`);
        expect(reply.ok).toBe(true);
        const flat = await worker.getTree();
        expect(reply.changes!.elements[flat.root]).toHaveProperty("element");
        expect(Object.keys(reply.changes!.elements).sort()).toEqual(
            Object.keys(flat.elements).sort(),
        );
        await end(worker);
    });

    it("keeps no clock running for a document with nothing to wake for", async () => {
        // Its updates' `nextWakeAt` is null (step D): the clock sleeps, and
        // sets no timer that would wake it at once, again and again.
        const { worker, reply } = await loaded(`<p>Hi <text>there</text></p>`);
        expect(reply.ok).toBe(true);
        expect(worker._cells.loadResult!.nextWakeAt).toBeNull();
        expect(worker._wakeTimer).toBeNull();
        await end(worker);
    });

    it("requests a property, and answers with what changed", async () => {
        const { worker, id } = await loaded(
            `<booleanInput name="b"/><boolean name="v">$b</boolean>`,
        );
        const b = id("booleanInput");
        const reply = await worker.request([
            { component: b, property: "value", value: true },
        ]);
        expect(reply.ok).toBe(true);
        expect(JSON.stringify(reply.changes)).toContain("true");
        await end(worker);
    });

    it("lets a newer request of the same property supersede one waiting", async () => {
        const { worker, id } = await loaded(`<mathInput name="m"/>`);
        const m = id("mathInput");
        const [first, second] = await Promise.all([
            worker.request([{ component: m, property: "value", value: "1" }]),
            worker.request([{ component: m, property: "value", value: "2" }]),
        ]);
        expect(first.changes).toEqual({ elements: {} });
        expect(JSON.stringify(second.changes)).toContain("2");
        await end(worker);
    });

    it("opens a solution once the host allows it, in a pushed reply", async () => {
        const { worker, id } = await loaded(
            `<solution><p>inside</p></solution>`,
            { solutionDisplayMode: "buttonRequirePermission" },
        );
        const pushed: ViewerReply[] = [];
        worker.setDiffListener((r) => pushed.push(r));
        worker.setSolutionViewRequester(async () => ({ allowView: true }));
        const reply = await worker.revealSolution(id("solution"));
        expect(reply.ok).toBe(true);
        await vi.waitFor(() => expect(pushed).toHaveLength(1));
        expect(JSON.stringify(pushed[0].changes)).toContain("inside");
        await end(worker);
    });

    it("keeps the document's time, pushing each animation step", async () => {
        const { worker } = await loaded(
            `<number name="n">1</number>
<animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="20" animationOn/>`,
        );
        const pushed: ViewerReply[] = [];
        worker.setDiffListener((r) => pushed.push(r));
        await vi.waitFor(() => expect(pushed.length).toBeGreaterThan(1), {
            timeout: 2000,
        });
        await end(worker);
    });
});

/** The clock a viewer's timer keeps (`advanceClock`, ADR 0116). */
describe("the clock of a viewer that sends renderer actions", () => {
    const SOURCE = `<number name="n">1</number>
<section hide><animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="100"/></section>
<callAction name="go" target="$a" actionName="startAnimation"/>`;
    let now = 0;
    beforeEach(() => {
        now = 5000;
        vi.spyOn(performance, "now").mockImplementation(() => now);
    });
    afterEach(() => void vi.restoreAllMocks());

    /** Press the button, and read each answer's number. */
    async function running(initialState?: any) {
        const worker = await start(SOURCE);
        // So that ending it doesn't close the test's own scope.
        worker._isHostedCore = true;
        const reports: any[] = [];
        worker.setStateReporter((r) => reports.push(r));
        await worker.initialize({ flags: FLAGS, initialState });
        const root: any = await worker.returnDast();
        const id = (name: string) =>
            root.elements.findIndex((e: any) => e?.name === name);
        let n = root.elements[id("number")].data.props.text;
        const step = async () => {
            const answer: any = await worker.advanceClock();
            n = answer.payload[id("number")]?.changedState?.text ?? n;
            return [n, answer.wakeIn];
        };
        const go = () =>
            worker.dispatchAction({
                component: "callAction",
                componentIdx: id("callAction"),
                actionName: "callAction",
                args: {},
            }) as Promise<any>;
        return { worker, step, go, reports };
    }

    it("steps an animation that is not drawn, each step an interval after the last, however late", async () => {
        const { worker, step, go } = await running();
        expect(await step()).toEqual(["1", null]);
        now = 9000;
        expect((await go()).wakeIn).toBe(0);
        expect(await step()).toEqual(["1", 100]);
        now += 60;
        expect(await step()).toEqual(["1", 40]);
        now += 40;
        expect(await step()).toEqual(["2", 100]);
        // A step far too late is one step, the next an interval later.
        now += 5000;
        expect(await step()).toEqual(["3", 100]);
        now += 100;
        expect(await step()).toEqual(["4", 100]);
        await worker.terminate();
    });

    it("goes on with one that was running when its state was saved, on a page whose clock is earlier", async () => {
        const first = await running();
        await first.go();
        await first.step();
        now += 100;
        expect(await first.step()).toEqual(["2", 100]);
        await first.worker.saveImmediately();
        const saved = first.reports.at(-1).state;
        await first.worker.terminate();

        now = 10;
        const second = await running(saved);
        expect(await second.step()).toEqual(["3", 100]);
        now += 100;
        expect(await second.step()).toEqual(["4", 100]);
        await second.worker.terminate();
    });
});

/**
 * A student's work round-trips (criterion 4): what each input kind holds
 * after an edit and a submission is reported, and a new viewer loaded
 * from the report shows the same, with the same credit and attempts.
 */
describe("a student's work through a save and a reload", () => {
    type Step = [element: string, action: string, args: object, nth?: number];
    const CASES: {
        kind: string;
        source: string;
        steps: Step[];
        /** The core's gap that keeps it from round-tripping, if any: the
         * case is expected to fail until it is fixed. */
        knownFailure?: string;
        /** The variant both loads ask for, in a document that has several. */
        variant?: number;
        /** The steps, from what the first load sends, where they depend
         * on it (a choice shown in a shuffled order). */
        stepsFrom?: (root: any) => Step[];
    }[] = [
        {
            kind: "math",
            source: `<answer><mathInput/><award>x+1</award></answer>`,
            steps: [["mathInput", "updateValue", { text: "x+1" }]],
        },
        {
            kind: "text",
            source: `<answer><textInput/><award>hi</award></answer>`,
            steps: [
                ["textInput", "updateImmediateValue", { text: "hi" }],
                ["textInput", "updateValue", {}],
            ],
        },
        {
            kind: "boolean",
            source: `<booleanInput name="b"/><answer><award><when>$b</when></award></answer>`,
            steps: [["booleanInput", "updateBoolean", { boolean: true }]],
        },
        {
            kind: "choice",
            source: `<answer><choiceInput shuffleOrder="false"><choice>a</choice><choice credit="1">b</choice></choiceInput></answer>`,
            steps: [
                [
                    "choiceInput",
                    "updateSelectedIndices",
                    { selectedIndices: [2] },
                ],
            ],
        },
        {
            kind: "matrix",
            // A 1×2 matrix's value was restored as the list `[1, 2]` (#2996,
            // CORE-REQUESTS row 1), fixed in the core since.
            source: `<matrixInput name="m" numRows="1" numColumns="2"/><answer><award><when>$m = <matrix><row><cell>1</cell><cell>2</cell></row></matrix></when></award></answer>`,
            steps: [
                // Its boxes are sent as math inputs.
                ["mathInput", "updateValue", { text: "1" }, 0],
                ["mathInput", "updateValue", { text: "2" }, 1],
            ],
        },
        {
            kind: "slider",
            source: `<slider name="s" from="0" to="10"/><answer><award><when>$s = 4</when></award></answer>`,
            steps: [["slider", "changeValue", { value: 4 }]],
        },
        {
            // A shuffled choice in a document with variants: the second
            // variant, its order shown, and the reload asks for it again.
            kind: "choice in a variant",
            source: `<select name="s"><option><number>1</number></option><option><number>2</number></option><option><number>3</number></option></select>
<answer><choiceInput><choice credit="1">right</choice><choice>wrong</choice><choice>also wrong</choice></choiceInput></answer>`,
            variant: 2,
            steps: [],
            stepsFrom: (root) => {
                const elements = root.elements as any[];
                const input = elements.find((e) => e?.name === "choiceInput");
                const shown = (input.children as any[]).flatMap((c) =>
                    typeof c === "object" && elements[c.id]?.name === "choice"
                        ? [elements[c.id]]
                        : [],
                );
                const at = shown.findIndex((choice) =>
                    JSON.stringify(choice.children).includes('"right"'),
                );
                return [
                    [
                        "choiceInput",
                        "updateSelectedIndices",
                        { selectedIndices: [at + 1] },
                    ],
                ];
            },
        },
        {
            kind: "graph point drag",
            source: `<graph><point name="P">(0,0)</point></graph><answer><award><when>$P = (2,3)</when></award></answer>`,
            steps: [["point", "move", { x: 2, y: 3 }]],
        },
    ];

    for (const { kind, source, knownFailure, variant, ...rest } of CASES) {
        (knownFailure ? it.fails : it)(
            `keeps a ${kind} input's value, credit and attempts`,
            async () => {
                const worker = await start(source);
                const reports: CellsScoreAndState[] = [];
                worker.setStateReporter((r) => reports.push(r));
                const asked = variant ? { requestedVariantIndex: variant } : {};
                await worker.initialize({ flags: FLAGS, ...asked });
                const root = await worker.returnDast();
                const steps = rest.stepsFrom
                    ? rest.stepsFrom(root)
                    : rest.steps;
                const nth = (name: string, i = 0) =>
                    (root.elements as any[]).filter((e) => e?.name === name)[i];
                for (const [element, actionName, args, i] of steps) {
                    await worker.dispatchAction({
                        component: element,
                        actionName,
                        componentIdx: nth(element, i).data.id,
                        args,
                    });
                }
                await worker.dispatchAction({
                    component: "answer",
                    actionName: "submitAnswer",
                    componentIdx: nth("answer").data.id,
                    args: {},
                });
                const report = reports[reports.length - 1];
                expect(report?.state.onSubmission, kind).toBe(true);
                expect(report.answerCredits, kind).toEqual([1]);

                const other = await start(source);
                await other.initialize({
                    flags: FLAGS,
                    initialState: report.state,
                    ...asked,
                });
                const restored = await other.returnDast();
                expect(await other.stateRestore()).toBe("restored");
                expect(other._cells.saveState(), kind).toBe(
                    worker._cells.saveState(),
                );
                expect(other._cells.credits(), kind).toEqual(
                    worker._cells.credits(),
                );
                const answers = (w: any) =>
                    w._cells.doc
                        .getAnswers()
                        .map((a: any) => [a.creditAchieved, a.numSubmissions]);
                expect(answers(other), kind).toEqual([[1, 1]]);
                // What the student sees of the input, as before the reload.
                const input = steps[0][0];
                const props = (w: any) =>
                    Object.values(w._cells.doc.getTree().elements as any[])
                        .filter((e) => e?.type === input)
                        .map((e) => e.properties);
                expect(props(other), kind).toEqual(props(worker));
                expect(props(other).length, kind).toBeGreaterThan(0);
                void restored;
            },
        );
    }
});
