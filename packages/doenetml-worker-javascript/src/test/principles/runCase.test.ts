/**
 * The case runner (`./runCase.ts`) end to end, with steps: a case fails
 * when the document doesn't do what it claims. Each pair runs one document
 * and one set of steps twice, with a true claim, which gives no failures,
 * and a false one, which gives a failure naming what differs. The
 * comparison functions are tested apart (`./graphics.test.ts`,
 * `./shows.test.ts`, `./values.test.ts`); these show that the steps are
 * dispatched and their claims checked, on both cores. A drag that the
 * runner never sent would leave a point where it was, so each claim that a
 * point stayed is paired with a claim, in the same case, that a movable
 * point moved.
 */
import { describe, expect, it, vi } from "vitest";
import type { CoreName } from "../utils/headless-cores";
import { headlessFactory } from "../utils/headless-cores";
import {
    cellPlace,
    createCore,
    enterEdits,
    placesChosenIn,
    roundTrip,
    runCase,
    setStyleOverrides,
    stepActions,
    wait,
    type RunnableCase,
} from "./runCase";
import { CORE_FAULT } from "./referenceChecks";
import type { DragPart, Expectation, RendersCheck, Step } from "./specCases";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/** The failures of `c` on `core`, one per line. */
async function failures(c: RunnableCase, core: CoreName): Promise<string> {
    return (await runCase(c, core)).join("\n");
}

const MOVABLE = '<graph><point name="P">(1,2)</point></graph>';

/** `P` dragged from (1,2) to (3,4), claimed by `claim`. */
function dragP(claim: Expectation): RunnableCase {
    return {
        doenetML: MOVABLE,
        expect: { renders: { P: { coords: [1, 2] } } },
        steps: [{ do: "drag", name: "P", to: [3, 4], expect: claim }],
    };
}

const REFUSES =
    '<graph><point name="P" draggable="false">(1,2)</point><point name="Q">(5,6)</point></graph>';

/** `P`, which refuses a drag, dragged to (3,4) and claimed by `claim`;
 * then the movable `Q` dragged to (7,8) and claimed moved, which shows the
 * drags are dispatched. */
function dragRefused(claim: Expectation): RunnableCase {
    return {
        doenetML: REFUSES,
        expect: {},
        steps: [
            { do: "drag", name: "P", to: [3, 4], expect: claim },
            {
                do: "drag",
                name: "Q",
                to: [7, 8],
                expect: { renders: { Q: { coords: [7, 8] } } },
            },
        ],
    };
}

/** An answer whose right response is `x`, with `typed` typed and
 * submitted, its credit claimed by `claim`. */
function submitted(typed: string, claim: Expectation): RunnableCase {
    const steps: Step[] = [
        { do: "typeMath", name: "mi", value: typed, expect: {} },
        { do: "submit", name: "a", expect: claim },
    ];
    return {
        doenetML:
            '<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>',
        expect: {},
        steps,
    };
}

const VECTOR = '<graph><vector name="v" tail="(1,2)" head="(3,4)"/></graph>';

/** The vector `v`, from (1,2) to (3,4), dragged by `part` to `to`, claimed
 * by `claim`. */
function dragV(
    part: DragPart | undefined,
    to: number[] | number[][],
    claim: Expectation,
): RunnableCase {
    return {
        doenetML: VECTOR,
        expect: { renders: { v: { tail: [1, 2], head: [3, 4] } } },
        steps: [{ do: "drag", name: "v", to, part, expect: claim }],
    };
}

const credit = (value: number): Expectation => ({
    references: [{ ref: "$a.creditAchieved", value }],
});

/** A point `P` in style 1, which the author makes green. */
const STYLED = `<setup><styleDefinition styleNumber="1" markerColor="green"/></setup>
<graph><point name="P">(1,2)</point></graph>`;

const marker = (color: string): Expectation => ({
    renders: { P: { style: { markerColor: color } } },
});

/** Two animations, of `n` each 100 ms and of `m` each 300, started by
 * `start` and `start2`. */
const ANIMATED = `<p name="o"><number name="n">1</number> <number name="m">1</number></p>
<animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="100"/>
<animateFromSequence name="b" target="$m" from="1" to="9" animationInterval="300"/>
<callAction name="start" target="$a" actionName="startAnimation"/>
<callAction name="stop" target="$a" actionName="stopAnimation"/>
<callAction name="start2" target="$b" actionName="startAnimation"/>`;

const o = (text: string): Expectation => ({
    showsOf: [{ name: "o", shows: text }],
});

for (const core of ["js", "cells"] as CoreName[]) {
    describe.skipIf(
        core === "cells" && process.env.DOENET_TEST_CORE === "rust",
    )(
        `The case runner catches what a case gets wrong, with steps (${core})`,
        () => {
            it("a wait: the steps an animation takes in it", async () => {
                const c = (after: string): RunnableCase => ({
                    doenetML: ANIMATED,
                    expect: o("1 1"),
                    steps: [
                        { do: "click", name: "start", expect: o("1 1") },
                        { do: "wait", ms: 250, expect: o(after) },
                        { do: "wait", ms: 50, expect: o("4 1") },
                    ],
                });
                expect(await failures(c("3 1"), core)).toBe("");
                expect(await failures(c("4 1"), core)).toBe(
                    'after step 2 (wait): o shows "3 1", expected "4 1"',
                );
            });

            it("a wait: one that is stopped takes none, and one started after a wait counts from its start", async () => {
                expect(
                    await failures(
                        {
                            doenetML: ANIMATED,
                            expect: o("1 1"),
                            steps: [
                                { do: "wait", ms: 1000, expect: o("1 1") },
                                { do: "click", name: "start", expect: {} },
                                { do: "wait", ms: 150, expect: o("2 1") },
                                { do: "click", name: "stop", expect: {} },
                                { do: "wait", ms: 1000, expect: o("2 1") },
                                { do: "click", name: "start", expect: {} },
                                { do: "click", name: "start2", expect: {} },
                                { do: "wait", ms: 99, expect: o("2 1") },
                                { do: "wait", ms: 1, expect: o("3 1") },
                                { do: "wait", ms: 200, expect: o("5 2") },
                            ],
                        },
                        core,
                    ),
                ).toBe("");
            });

            it("a wait: started and stopped again and again, an animation takes one step an interval", async () => {
                const click = (name: string): Step => ({
                    do: "click",
                    name,
                    expect: {},
                });
                expect(
                    await failures(
                        {
                            doenetML: ANIMATED,
                            expect: {},
                            steps: [
                                click("start"),
                                click("stop"),
                                click("start"),
                                click("stop"),
                                click("start"),
                                { do: "wait", ms: 100, expect: o("2 1") },
                                { do: "wait", ms: 100, expect: o("3 1") },
                            ],
                        },
                        core,
                    ),
                ).toBe("");
            });

            it("a wait: an animation goes on after a reload, and a load starts afresh", async () => {
                expect(
                    await failures(
                        {
                            doenetML: ANIMATED,
                            expect: {},
                            steps: [
                                { do: "wait", ms: 5000, expect: o("1 1") },
                                { do: "click", name: "start", expect: {} },
                                { do: "wait", ms: 200, expect: o("3 1") },
                                { do: "reload", expect: o("3 1") },
                                { do: "wait", ms: 99, expect: o("3 1") },
                                { do: "wait", ms: 1, expect: o("4 1") },
                                { do: "load", expect: o("1 1") },
                                { do: "click", name: "start", expect: {} },
                                { do: "wait", ms: 100, expect: o("2 1") },
                            ],
                        },
                        core,
                    ),
                ).toBe("");
            });

            it("an animation nothing waits for takes no step, and its document saves what one without a clock does", async () => {
                const factory = await headlessFactory(core);
                const made = await factory.create({ doenetML: ANIMATED });
                const start = await made.resolvePath("start");
                if (start.status !== "resolved") throw Error("no start");
                await made.dispatchAction({
                    componentIdx: start.component.componentIdx,
                    actionName: "callAction",
                });
                const saved = await made.serializeState();
                // The cells core's clock isn't in the state, nor is a time
                // its animation was told.
                expect(JSON.stringify(saved.coreInfo)).not.toContain("time");
                expect(await made.serializeState()).toEqual(saved);
                if (core === "cells") {
                    const untold = await factory.create({
                        doenetML: ANIMATED,
                        savedState: saved,
                    });
                    expect(await untold.serializeState()).toEqual(saved);
                    await untold.advanceTime!(0);
                    expect((await untold.serializeState()).coreState).not.toBe(
                        saved.coreState,
                    );
                    await untold.terminate();
                }
                const n = await made.resolvePath("n");
                if (n.status !== "resolved") throw Error("no n");
                await new Promise((resolve) => setTimeout(resolve, 250));
                expect(
                    (
                        await made.readProperties(n.component.componentIdx, [
                            "value",
                        ])
                    ).value,
                ).toBe(1);
                await made.terminate();
            });

            it("refuses a time that isn't one, and a wait on a core with no clock", async () => {
                const factory = await headlessFactory(core);
                const made = await factory.create({
                    doenetML: ANIMATED,
                });
                for (const ms of [-1, NaN, Infinity]) {
                    await expect(made.advanceTime!(ms)).rejects.toThrow(
                        /number of ms/,
                    );
                }
                const { advanceTime: _, ...rest } = made;
                await expect(
                    wait(
                        {
                            ...rest,
                            capabilities: {
                                ...made.capabilities,
                                clock: undefined,
                            },
                        },
                        core,
                        100,
                    ),
                ).rejects.toThrow(`the ${core} core has no clock`);
                await made.terminate();
                await expect(made.advanceTime!(1)).rejects.toThrow(
                    /terminated/,
                );
            });

            it("a reader's style overrides: drawn from the load, given again at each reload and load, changed by a step", async () => {
                const c = (afterClear: string): RunnableCase => ({
                    doenetML: STYLED,
                    styleOverrides: {
                        styles: { 1: { markerColor: "purple" } },
                    },
                    expect: marker("purple"),
                    steps: [
                        { do: "reload", expect: marker("purple") },
                        { do: "load", expect: marker("purple") },
                        {
                            do: "setStyleOverrides",
                            styleOverrides: null,
                            expect: marker(afterClear),
                        },
                        { do: "reload", expect: marker("green") },
                        {
                            do: "setStyleOverrides",
                            styleOverrides: { palette: "grayscale" },
                            expect: marker("#000000"),
                        },
                        { do: "reload", expect: marker("#000000") },
                        { do: "load", expect: marker("#000000") },
                    ],
                });
                expect(await failures(c("green"), core)).toBe("");
                expect(await failures(c("purple"), core)).toBe(
                    'after step 3 (setStyleOverrides): renders P: style.markerColor is "green", expected "purple"',
                );
            });

            it("a paginator's controls: a press turns the page, and only a paginator has pages", async () => {
                const c = (name: string, shows: string): RunnableCase => ({
                    doenetML:
                        '<paginator name="p"><p>a</p><p>b</p></paginator><paginatorControls name="c" paginator="$p"/>',
                    expect: { shows: "a" },
                    steps: [{ do: "turnPage", name, to: 2, expect: { shows } }],
                });
                expect(await failures(c("p", "b"), core)).toBe("");
                expect(await failures(c("p", "a"), core)).toBe(
                    'after step 1 (turnPage): shows "b", expected "a"',
                );
                expect(await failures(c("c", "b"), core)).toContain(
                    "a <paginatorControls> has no pages to turn",
                );
            });

            it("a host's language: at the load, a reload and a load, and a document's own comes before it", async () => {
                const BOOLEAN =
                    '<setup><boolean name="b">true</boolean></setup><p>$b.text</p>';
                const c = (shows: string, locale?: string): RunnableCase => ({
                    doenetML: BOOLEAN,
                    ...(locale ? { locale } : {}),
                    expect: { shows },
                    steps: [
                        { do: "reload", expect: { shows } },
                        { do: "load", expect: { shows } },
                        {
                            do: "load",
                            doenetML: `<document lang="fr">${BOOLEAN}</document>`,
                            expect: { shows: "vrai" },
                        },
                    ],
                });
                expect(await failures(c("verdadero", "es"), core)).toBe("");
                // a region is served by its language
                expect(await failures(c("verdadero", "es-MX"), core)).toBe("");
                expect(await failures(c("true"), core)).toBe("");
                expect(await failures(c("true", "es"), core)).toMatch(
                    /^after the load: shows "verdadero", expected "true"/,
                );
            });

            it("a reader's style overrides: a step on a case loaded with none", async () => {
                const c: RunnableCase = {
                    doenetML: STYLED,
                    expect: marker("green"),
                    steps: [
                        {
                            do: "setStyleOverrides",
                            styleOverrides: {
                                styles: { 1: { markerColor: "purple" } },
                            },
                            expect: marker("purple"),
                        },
                    ],
                };
                expect(await failures(c, core)).toBe("");
            });

            it("a reader's style overrides: the core says whether it takes them, and they aren't in what it saves", async () => {
                const factory = await headlessFactory(core);
                const made = await factory.create({
                    doenetML: STYLED,
                    styleOverrides: {
                        styles: { 1: { markerColor: "purple" } },
                    },
                });
                expect(Boolean(made.capabilities.styleOverrides)).toBe(true);
                expect(made.setStyleOverrides).toBeDefined();
                const saved = await made.serializeState();
                expect(JSON.stringify(saved)).not.toContain("purple");
                await made.terminate();
                {
                    const reloaded = await createCore(
                        factory,
                        core,
                        { doenetML: STYLED, savedState: saved },
                        undefined,
                    );
                    const P = await reloaded.resolvePath("P");
                    if (P.status !== "resolved") throw Error("no P");
                    // The cells core has no styleDescription property.
                    if (core === "js") {
                        expect(
                            await reloaded.readProperties(
                                P.component.componentIdx,
                                ["styleDescription"],
                            ),
                        ).toEqual({ styleDescription: "green" });
                    }
                    await reloaded.terminate();
                    await expect(
                        reloaded.setStyleOverrides!(null),
                    ).rejects.toThrow(/terminated/);
                }
                // A core without them is refused at the step.
                const { setStyleOverrides: _, ...rest } = made;
                await expect(
                    setStyleOverrides(rest, core, null),
                ).rejects.toThrow(
                    `the ${core} core takes no reader's style overrides`,
                );
            });

            it("a dragged point: where it renders", async () => {
                expect(
                    await failures(
                        dragP({ renders: { P: { coords: [3, 4] } } }),
                        core,
                    ),
                ).eq("");
                // claimed to stay
                expect(
                    await failures(
                        dragP({ renders: { P: { coords: [1, 2] } } }),
                        core,
                    ),
                ).toMatch(/^after step 1 \(drag\): renders P: coords is /);
                // claimed somewhere else
                expect(
                    await failures(
                        dragP({ renders: { P: { coords: [5, 6] } } }),
                        core,
                    ),
                ).toMatch(/^after step 1 \(drag\): renders P: coords is /);
            });

            it("a point dragged along a path: where each point renders", async () => {
                // `P` passes over `Q`'s place on its way; only `P` moves.
                // (Which actions the step sends is the unit test's, "a drag
                // step with a path"; this checks where the drag leaves each
                // point.)
                const along = (claim: Expectation): RunnableCase => ({
                    doenetML:
                        '<graph><point name="P">(1,2)</point><point name="Q">(3,4)</point></graph>',
                    expect: {},
                    steps: [
                        {
                            do: "drag",
                            name: "P",
                            path: [
                                [3, 4],
                                [5, 6],
                            ],
                            to: [7, 8],
                            expect: claim,
                        },
                    ],
                });
                expect(
                    await failures(
                        along({
                            renders: {
                                P: { coords: [7, 8] },
                                Q: { coords: [3, 4] },
                            },
                        }),
                        core,
                    ),
                ).eq("");
                // the wrong point claimed moved
                expect(
                    await failures(
                        along({
                            renders: {
                                P: { coords: [1, 2] },
                                Q: { coords: [7, 8] },
                            },
                        }),
                        core,
                    ),
                ).toMatch(/^after step 1 \(drag\): renders P: coords is /);
                // stopped on the way
                expect(
                    await failures(
                        along({ renders: { P: { coords: [5, 6] } } }),
                        core,
                    ),
                ).toMatch(/^after step 1 \(drag\): renders P: coords is /);
            });

            it("a slider's handle, moved", async () => {
                const slid = (value: number): RunnableCase => ({
                    name: "a slide",
                    doenetML:
                        '<slider name="s"/><slider name="f" fixed initialValue="2"/>',
                    expect: { renders: { s: { kind: "slider", value: 0 } } },
                    steps: [
                        { do: "slide", name: "f", to: 7, expect: {} },
                        {
                            do: "slide",
                            name: "s",
                            to: 3.8,
                            expect: {
                                renders: { s: { value }, f: { value: 2 } },
                            },
                        },
                    ],
                });
                expect(await failures(slid(4), core)).eq("");
                expect(await failures(slid(0), core)).toMatch(
                    /^after step 2 \(slide\): renders s: value is /,
                );
                expect(
                    await failures(
                        {
                            name: "no handle",
                            doenetML: '<textInput name="t"/>',
                            expect: {},
                            steps: [
                                { do: "slide", name: "t", to: 1, expect: {} },
                            ],
                        },
                        core,
                    ),
                ).toMatch(/a <textInput> has no handle to slide/);
            });

            it("what a graph places at an anchor, dragged by it", async () => {
                const dragged = (anchor: number[]): RunnableCase => ({
                    name: "a drag by an anchor",
                    doenetML:
                        '<graph><text name="t" anchor="(1,2)">a</text><math name="m">x</math><number name="n" fixed>5</number></graph>',
                    expect: { renders: { t: { anchor: [1, 2], text: "a" } } },
                    steps: [
                        { do: "drag", name: "t", to: [3, 4], expect: {} },
                        { do: "drag", name: "m", to: [5, 6], expect: {} },
                        {
                            do: "drag",
                            name: "n",
                            to: [7, 8],
                            expect: {
                                renders: {
                                    t: { anchor },
                                    m: { anchor: [5, 6] },
                                    n: { anchor: [0, 0] },
                                },
                            },
                        },
                    ],
                });
                expect(await failures(dragged([3, 4]), core)).eq("");
                expect(await failures(dragged([1, 2]), core)).toMatch(
                    /^after step 3 \(drag\): renders t: anchor is /,
                );
            });

            it("a dragged point: what a reference to it is", async () => {
                const ref = (x: number, y: number) =>
                    dragP({
                        references: [
                            { ref: "$P.x", value: x },
                            { ref: "$P", value: `(${x},${y})` },
                        ],
                    });
                expect(await failures(ref(3, 4), core)).eq("");
                // claimed to stay: both references fail
                const stayed = await failures(ref(1, 2), core);
                expect(stayed).toMatch(
                    /after step 1 \(drag\): \$P\.x is .*, expected 1/,
                );
                expect(stayed).toMatch(
                    /after step 1 \(drag\): \$P is .*, expected /,
                );
                // claimed somewhere else
                expect(await failures(ref(5, 6), core)).toMatch(
                    /after step 1 \(drag\): \$P\.x is .*, expected 5/,
                );
            });

            it("a point that refuses a drag, beside one that moves", async () => {
                expect(
                    await failures(
                        dragRefused({ renders: { P: { coords: [1, 2] } } }),
                        core,
                    ),
                ).eq("");
                // claimed to move: only P's claim fails, and Q's holds
                expect(
                    await failures(
                        dragRefused({ renders: { P: { coords: [3, 4] } } }),
                        core,
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): renders P: coords is [^\n]*$/,
                );
                // the same through a reference
                expect(
                    await failures(
                        dragRefused({
                            references: [{ ref: "$P.x", value: 1 }],
                        }),
                        core,
                    ),
                ).eq("");
                expect(
                    await failures(
                        dragRefused({
                            references: [{ ref: "$P.x", value: 3 }],
                        }),
                        core,
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): \$P\.x is [^\n]*, expected 3$/,
                );
            });

            it("whether a point is movable", async () => {
                const movable = (doenetML: string, claim: boolean) =>
                    failures(
                        {
                            doenetML,
                            expect: { renders: { P: { movable: claim } } },
                        },
                        core,
                    );
                expect(await movable(MOVABLE, true)).eq("");
                expect(await movable(MOVABLE, false)).toMatch(
                    /^after the load: renders P: movable is true, expected false$/,
                );
                expect(await movable(REFUSES, false)).eq("");
                expect(await movable(REFUSES, true)).toMatch(
                    /^after the load: renders P: movable is false, expected true$/,
                );
            });

            it("a vector dragged by its head, its tail, or whole", async () => {
                const ends = (tail: number[], head: number[]): Expectation => ({
                    renders: { v: { tail, head } },
                });
                // by its head, the default, and the tail stays
                expect(
                    await failures(
                        dragV(undefined, [5, 6], ends([1, 2], [5, 6])),
                        core,
                    ),
                ).eq("");
                expect(
                    await failures(
                        dragV("head", [5, 6], ends([1, 2], [5, 6])),
                        core,
                    ),
                ).eq("");
                // claimed to stay
                expect(
                    await failures(
                        dragV("head", [5, 6], ends([1, 2], [3, 4])),
                        core,
                    ),
                ).toMatch(/^after step 1 \(drag\): renders v: head is /);
                // by its tail, and the head stays
                expect(
                    await failures(
                        dragV("tail", [0, -1], ends([0, -1], [3, 4])),
                        core,
                    ),
                ).eq("");
                // claimed to stay, or claimed to have moved the head
                expect(
                    await failures(
                        dragV("tail", [0, -1], ends([1, 2], [3, 4])),
                        core,
                    ),
                ).toMatch(/^after step 1 \(drag\): renders v: tail is /);
                expect(
                    await failures(
                        dragV("tail", [0, -1], ends([0, -1], [2, 1])),
                        core,
                    ),
                ).toMatch(/^after step 1 \(drag\): renders v: head is /);
                // whole: both ends
                expect(
                    await failures(
                        dragV(
                            "whole",
                            [
                                [2, 2],
                                [4, 4],
                            ],
                            ends([2, 2], [4, 4]),
                        ),
                        core,
                    ),
                ).eq("");
                // claimed to stay
                expect(
                    await failures(
                        dragV(
                            "whole",
                            [
                                [2, 2],
                                [4, 4],
                            ],
                            ends([1, 2], [3, 4]),
                        ),
                        core,
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): renders v: tail is [^\n]*\nafter step 1 \(drag\): renders v: head is /,
                );
                // a whole drag keeps the displacement, as the renderer's
                // does: one to ends it can't reach fails, though they are
                // claimed
                expect(
                    await failures(
                        dragV(
                            "whole",
                            [
                                [2, 2],
                                [5, 5],
                            ],
                            ends([2, 2], [5, 5]),
                        ),
                        core,
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a whole vector is dragged rigidly: from tail \[1,2\] and head \[3,4\], its tail and head can't end at \[\[2,2\],\[5,5\]\]$/,
                );
                // a whole drag is to two points, and a point has no parts
                expect(
                    await failures(
                        dragV("whole", [2, 2], ends([2, 2], [4, 4])),
                        core,
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a whole vector is dragged to its tail and head/,
                );
                expect(
                    await failures(
                        {
                            doenetML: MOVABLE,
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "P",
                                    to: [3, 4],
                                    part: "tail",
                                    expect: {},
                                },
                            ],
                        },
                        core,
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a <point> has no part tail to drag$/,
                );
            });

            it("a vector part that refuses a drag, beside one that moves", async () => {
                const doenetML =
                    '<graph><vector name="v" tail="(1,2)" head="(3,4)" headDraggable="false"/></graph>';
                const run = (claim: number[]) =>
                    failures(
                        {
                            doenetML,
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "v",
                                    part: "head",
                                    to: [5, 6],
                                    expect: { renders: { v: { head: claim } } },
                                },
                                {
                                    do: "drag",
                                    name: "v",
                                    part: "tail",
                                    to: [0, 0],
                                    expect: {
                                        renders: { v: { tail: [0, 0] } },
                                    },
                                },
                            ],
                        },
                        core,
                    );
                expect(await run([3, 4])).eq("");
                expect(await run([5, 6])).toMatch(
                    /^after step 1 \(drag\): renders v: head is [^\n]*$/,
                );
            });

            it("a whole shape dragged: a rectangle, a triangle, a regular polygon, a polyline, a segment, a line", async () => {
                const square = [
                    [1, 1],
                    [2, 1],
                    [2, 2],
                    [1, 2],
                ];
                const run = (
                    doenetML: string,
                    to: number[][],
                    claim: number[][],
                ) =>
                    failures(
                        {
                            doenetML: `<graph>${doenetML}</graph>`,
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "s",
                                    to,
                                    expect: {
                                        renders: { s: { vertices: claim } },
                                    },
                                },
                            ],
                        },
                        core,
                    );
                const rectangle = '<rectangle name="s"/>';
                expect(await run(rectangle, square, square)).eq("");
                expect(
                    await run(rectangle, square, [
                        [0, 0],
                        [1, 0],
                        [1, 1],
                        [0, 1],
                    ]),
                ).toMatch(
                    /^after step 1 \(drag\): renders s: vertices is [^\n]*$/,
                );
                const tri = [
                    [1, 1],
                    [2, 1],
                    [1, 2],
                ];
                expect(
                    await run(
                        '<triangle name="s" vertices="(0,0) (1,0) (0,1)"/>',
                        tri,
                        tri,
                    ),
                ).eq("");
                expect(
                    await run(
                        '<polyline name="s" vertices="(0,0) (1,0) (0,1)"/>',
                        tri,
                        tri,
                    ),
                ).eq("");
                expect(
                    await run(
                        '<polyline name="s" vertices="(0,0) (1,0) (0,1)"/>',
                        tri,
                        [
                            [0, 0],
                            [1, 0],
                            [0, 1],
                        ],
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): renders s: vertices is [^\n]*$/,
                );
                // A whole shape is dragged to its vertices, every one.
                expect(await run(rectangle, [1, 1] as any, square)).toMatch(
                    /^after step 1 \(drag\): Error: a whole shape is dragged to its vertices, every one/,
                );
                // ... each moved as the first is, as the renderer's drag
                // does: one to vertices it can't reach fails, though they
                // are claimed
                expect(
                    await run(rectangle, square.slice(0, 3), square),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a whole <rectangle> drawn with 4 vertices is dragged to 4 points, not 3$/,
                );
                const tall = [
                    [1, 1],
                    [2, 1],
                    [2, 3],
                    [1, 3],
                ];
                expect(await run(rectangle, tall, tall)).toMatch(
                    /^after step 1 \(drag\): Error: a whole <rectangle> is dragged rigidly: from \[\[0,0\],\[1,0\],\[1,1\],\[0,1\]\], its vertices can't end at /,
                );
                const segment = (to: number[][]) =>
                    failures(
                        {
                            doenetML:
                                '<graph><lineSegment name="s" endpoints="(0,0) (4,0)"/></graph>',
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "s",
                                    to,
                                    expect: {
                                        renders: { s: { endpoints: to } },
                                    },
                                },
                            ],
                        },
                        core,
                    );
                expect(
                    await segment([
                        [1, 1],
                        [5, 1],
                    ]),
                ).eq("");
                expect(
                    await segment([
                        [0, 0],
                        [0, 4],
                    ]),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a whole <lineSegment> is dragged rigidly: from \[\[0,0\],\[4,0\]\], its endpoints can't end at \[\[0,0\],\[0,4\]\]$/,
                );
                // A line's renderer, too, moves both of its points by the
                // pointer's move.
                const line = (to: number[][]) =>
                    failures(
                        {
                            doenetML:
                                '<graph><line name="l" through="(0,0) (4,0)"/></graph>',
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "l",
                                    to,
                                    expect: {
                                        renders: { l: { points: to } },
                                    },
                                },
                            ],
                        },
                        core,
                    );
                expect(
                    await line([
                        [1, 1],
                        [5, 1],
                    ]),
                ).eq("");
                expect(
                    await line([
                        [0, 0],
                        [0, 4],
                    ]),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a whole <line> is dragged rigidly: from \[\[0,0\],\[4,0\]\], its points can't end at \[\[0,0\],\[0,4\]\]$/,
                );
            });

            it("a whole ray dragged to its endpoint and the point it goes through, rigidly", async () => {
                const run = (to: unknown, claim: number[], part?: number) =>
                    failures(
                        {
                            doenetML:
                                '<graph><ray name="r" endpoint="(0,0)" through="(4,0)"/></graph>',
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "r",
                                    to: to as number[][],
                                    ...(part ? { part } : {}),
                                    expect: {
                                        renders: {
                                            r: {
                                                endpoint: [1, 1],
                                                through: claim,
                                            },
                                        },
                                    },
                                },
                            ],
                        },
                        core,
                    );
                const moved = [
                    [1, 1],
                    [5, 1],
                ];
                expect(await run(moved, [5, 1])).eq("");
                expect(await run(moved, [4, 0])).eq(
                    "after step 1 (drag): renders r: through is [5,1], expected [4,0]",
                );
                expect(
                    await run(
                        [
                            [0, 0],
                            [0, 4],
                        ],
                        [5, 1],
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a whole <ray> is dragged rigidly: from \[\[0,0\],\[4,0\]\], its points can't end at \[\[0,0\],\[0,4\]\]/,
                );
                expect(await run([1, 1], [5, 1])).toMatch(
                    /^after step 1 \(drag\): Error: a whole <ray> is dragged to its two points, \[\[x1, y1\], \[x2, y2\]\]/,
                );
                expect(await run([1, 1], [5, 1], 1)).toMatch(
                    /^after step 1 \(drag\): Error: a <ray> has no part 1 to drag/,
                );
            });

            it("a circle dragged by its center, with the points it passes through", async () => {
                // `c` passes through `A` and `B`, so its drag moves them with
                // its center: (0,0) to (1,1) moves A (-2,0) to (-1,1) and
                // B (2,0) to (3,1), the radius kept.
                const run = (to: unknown, claimA: string, center: number[]) =>
                    failures(
                        {
                            doenetML:
                                '<graph><point name="A">(-2,0)</point><point name="B">(2,0)</point><circle name="c" through="$A $B"/><circle name="d" center="(5,5)" radius="1"/></graph>',
                            expect: {
                                renders: { c: { center: [0, 0], radius: 2 } },
                            },
                            steps: [
                                {
                                    do: "drag",
                                    name: "c",
                                    to: to as number[],
                                    expect: {
                                        renders: {
                                            c: { center, radius: 2 },
                                            B: { coords: [3, 1] },
                                        },
                                        references: [
                                            { ref: "$A", value: claimA },
                                        ],
                                    },
                                },
                                {
                                    do: "drag",
                                    name: "d",
                                    to: [6, 4],
                                    expect: {
                                        renders: { d: { center: [6, 4] } },
                                    },
                                },
                            ],
                        },
                        core,
                    );
                expect(await run([1, 1], "(-1,1)", [1, 1])).eq("");
                // A false claim fails: where A went, or where the center did.
                expect(await run([1, 1], "(-2,0)", [1, 1])).toMatch(
                    /^after step 1 \(drag\): \$A is [^\n]*, expected "\(-2,0\)"$/,
                );
                expect(await run([1, 1], "(-1,1)", [0, 0])).toMatch(
                    /^after step 1 \(drag\): renders c: center is [^\n]*$/,
                );
                // A circle is dragged by its center, to one point.
                expect(
                    await run(
                        [
                            [1, 1],
                            [2, 2],
                        ],
                        "(-1,1)",
                        [1, 1],
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a circle is dragged by its center to a point, \[x, y\]$/,
                );
            });

            it("a whole line or segment is dragged to its two points", async () => {
                const run = (to: unknown) =>
                    failures(
                        {
                            doenetML:
                                '<graph><line name="l" through="(0,0) (4,0)"/></graph>',
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "l",
                                    to: to as number[][],
                                    expect: {},
                                },
                            ],
                        },
                        core,
                    );
                expect(await run([1, 1])).toMatch(
                    /^after step 1 \(drag\): Error: a whole <line> is dragged to its two points, \[\[x1, y1\], \[x2, y2\]\]$/,
                );
                expect(
                    await run([
                        [1, 1],
                        [5, 1],
                        [6, 1],
                    ]),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a whole <line> drawn with 2 points is dragged to 2 points, not 3$/,
                );
                // A segment, the same.
                expect(
                    await failures(
                        {
                            doenetML:
                                '<graph><lineSegment name="s" endpoints="(0,0) (4,0)"/></graph>',
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "s",
                                    to: [1, 1],
                                    expect: {},
                                },
                            ],
                        },
                        core,
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a whole <lineSegment> is dragged to its two points, \[\[x1, y1\], \[x2, y2\]\]$/,
                );
            });

            it("a whole regular polygon dragged", async () => {
                const doenetML =
                    '<graph><regularPolygon name="s" numVertices="4" center="(0,0)" circumRadius="1"/></graph>';
                const run = (claim: number[][]) =>
                    failures(
                        {
                            doenetML,
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "s",
                                    to: [
                                        [2, 1],
                                        [1, 2],
                                        [0, 1],
                                        [1, 0],
                                    ],
                                    expect: {
                                        references: [
                                            { ref: "$s.center", value: claim },
                                        ],
                                    },
                                },
                            ],
                        },
                        core,
                    );
                expect(await run("(1,1)" as any)).eq("");
                expect(await run("(0,0)" as any)).toMatch(
                    /^after step 1 \(drag\): \$s\.center is [^\n]*, expected "\(0,0\)"$/,
                );
            });

            it("a shape clicked: a polygon, a rectangle, a triangle, a regular polygon, a segment, a polyline, a line, a circle", async () => {
                const shapes = [
                    '<polygon name="s" vertices="(0,0) (1,0) (0,1)"/>',
                    '<rectangle name="s"/>',
                    '<triangle name="s"/>',
                    '<regularPolygon name="s" numVertices="4"/>',
                    '<lineSegment name="s"/>',
                    '<polyline name="s" vertices="(0,0) (1,0) (0,1)"/>',
                    '<line name="s" through="(0,0) (1,1)"/>',
                    '<circle name="s" center="(0,0)" radius="1"/>',
                ];
                // `s` clicked, which counts in `n`, and its count claimed;
                // the point `P`, which nothing waits on, beside it.
                const run = (shape: string, claim: string) =>
                    failures(
                        {
                            doenetML: `<graph>${shape}<point name="P">(3,3)</point></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$s" target="$n" newValue="$n+1"/>`,
                            expect: {},
                            steps: [
                                {
                                    do: "click",
                                    name: "s",
                                    expect: { shows: `[graph] ${claim}` },
                                },
                            ],
                        },
                        core,
                    );
                for (const shape of shapes) {
                    expect(await run(shape, "1")).eq("");
                    // A false claim fails: the click counted once.
                    expect(await run(shape, "0")).toMatch(
                        /^after step 1 \(click\): shows "\[graph: [^\]]*\]1", expected "\[graph\] 0"$/,
                    );
                }
            });

            it("a click on one shape doesn't count as a click on another", async () => {
                // Each shape's click names the shape clicked, so a click on
                // `t` doesn't set off what waits on `s`.
                const run = (claim: string) =>
                    failures(
                        {
                            doenetML:
                                '<graph><lineSegment name="s"/><lineSegment name="t" endpoints="(0,1) (1,1)"/></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$s" target="$n" newValue="$n+1"/>',
                            expect: {},
                            steps: [
                                {
                                    do: "click",
                                    name: "t",
                                    expect: { shows: `[graph] ${claim}` },
                                },
                            ],
                        },
                        core,
                    );
                expect(await run("0")).eq("");
                expect(await run("1")).toMatch(
                    /^after step 1 \(click\): shows "\[graph: [^\]]*\]0", expected "\[graph\] 1"$/,
                );
            });

            it("an object focused", async () => {
                const objects = [
                    '<point name="s">(1,1)</point>',
                    '<polygon name="s" vertices="(0,0) (1,0) (0,1)"/>',
                    '<rectangle name="s"/>',
                    '<triangle name="s"/>',
                    '<regularPolygon name="s" numVertices="4"/>',
                    '<lineSegment name="s"/>',
                    '<polyline name="s" vertices="(0,0) (1,0) (0,1)"/>',
                    '<line name="s" through="(0,0) (1,1)"/>',
                    '<circle name="s" center="(0,0)" radius="1"/>',
                    '<text name="s">a</text>',
                    '<number name="s">5</number>',
                    '<label name="s">a</label>',
                    '<image name="s" source="a.png" decorative/>',
                    '<equilibriumPoint name="s">(1,1)</equilibriumPoint>',
                    '<equilibriumLine name="s" through="(0,0) (1,1)"/>',
                    '<equilibriumCurve name="s">x^2</equilibriumCurve>',
                ];
                // `s` focused, which counts in `n`, and its count claimed.
                const run = (object: string, claim: string) =>
                    failures(
                        {
                            doenetML: `<graph>${object}<point name="P">(3,3)</point></graph><p name="p"><number name="n">0</number></p><updateValue triggerWhenObjectsFocused="$s" target="$n" newValue="$n+1"/>`,
                            expect: {},
                            steps: [
                                {
                                    do: "focus",
                                    name: "s",
                                    expect: {
                                        showsOf: [{ name: "p", shows: claim }],
                                    },
                                },
                            ],
                        },
                        core,
                    );
                for (const object of objects) {
                    expect(await run(object, "1")).eq("");
                    // A false claim fails: the focus counted once.
                    expect(await run(object, "0")).toMatch(
                        /^after step 1 \(focus\): p shows "1", expected "0"$/,
                    );
                }
            });

            it("no focus on a text outside a graph, or on a button", async () => {
                const run = (doenetML: string) =>
                    failures(
                        {
                            doenetML,
                            expect: {},
                            steps: [{ do: "focus", name: "s", expect: {} }],
                        },
                        core,
                    );
                expect(await run('<p><text name="s">a</text></p>')).toMatch(
                    /^after step 1 \(focus\): Error: no focus on the text: it isn't drawn in a graph$/,
                );
                expect(
                    await run('<graph><text name="s" hide>a</text></graph>'),
                ).toMatch(/no focus on the text: it isn't drawn in a graph$/);
                expect(
                    await run(
                        '<number name="n">0</number><updateValue name="s" target="$n" newValue="1"/>',
                    ),
                ).toMatch(
                    /^after step 1 \(focus\): Error: no focus for a <updateValue>$/,
                );
            });

            it("a cobweb's last vertex dragged, and no other", async () => {
                const dragged = (part: number, claim: unknown) =>
                    failures(
                        {
                            doenetML: `<setup><function name="f">x/2</function></setup>
<graph><cobwebPolyline name="s" function="$f" numPoints="2" initialPoint="(4,0)"/></graph>`,
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "s",
                                    part,
                                    to: [7, 7],
                                    expect: {
                                        renders: { s: { vertices: claim } },
                                    },
                                },
                            ],
                        },
                        core,
                    );
                const moved = [
                    [4, 0],
                    [7, 7],
                ];
                expect(await dragged(2, moved)).eq("");
                expect(await dragged(2, [[4, 0]])).toMatch(
                    /^after step 1 \(drag\): renders s: vertices is [^\n]*$/,
                );
                expect(await dragged(1, moved)).toMatch(
                    /^after step 1 \(drag\): Error: a <cobwebPolyline> drawn with 2 vertices has a handle on the last alone, not on vertex 1$/,
                );
                expect(await dragged(3, moved)).toMatch(
                    /has no vertex 3 to drag$/,
                );
            });

            it("an equilibrium object clicked, which switches one that is switchable alone, and an equilibrium point and line dragged", async () => {
                const steps = (
                    doenetML: string,
                    taken: Partial<Step>[],
                    stable: boolean,
                ) =>
                    failures(
                        {
                            doenetML: `<graph>${doenetML}</graph>`,
                            expect: {},
                            steps: taken.map((step) => ({
                                name: "s",
                                ...step,
                                expect: {
                                    ...(step.expect ?? {}),
                                    references: [
                                        { ref: "$s.stable", value: stable },
                                    ],
                                },
                            })) as Step[],
                        },
                        core,
                    );
                const clicked: Partial<Step>[] = [{ do: "click" }];
                for (const [tag, content] of [
                    ["equilibriumPoint", 'coords="(1,2)"'],
                    ["equilibriumLine", 'through="(0,0) (1,2)"'],
                    ["equilibriumCurve", 'through="(0,0) (1,2)"'],
                ]) {
                    const switchable = `<${tag} name="s" switchable ${content}/>`;
                    const not = `<${tag} name="s" ${content}/>`;
                    expect(await steps(switchable, clicked, false)).eq("");
                    expect(await steps(not, clicked, true)).eq("");
                    expect(await steps(not, clicked, false)).toMatch(
                        /^after step 1 \(click\): \$s\.stable is [^\n]*$/,
                    );
                }
                expect(
                    await steps(
                        '<equilibriumPoint name="s">(1,2)</equilibriumPoint>',
                        [
                            {
                                do: "drag",
                                to: [3, 4],
                                expect: { renders: { s: { coords: [3, 4] } } },
                            } as Partial<Step>,
                        ],
                        true,
                    ),
                ).eq("");
                const to = [
                    [1, 0],
                    [2, 2],
                ];
                expect(
                    await steps(
                        '<equilibriumLine name="s" through="(0,0) (1,2)"/>',
                        [
                            {
                                do: "drag",
                                to,
                                expect: { renders: { s: { points: to } } },
                            } as Partial<Step>,
                        ],
                        true,
                    ),
                ).eq("");
            });

            it("one vertex of a polygon or a polyline, or one end of a segment, dragged", async () => {
                const run = (
                    doenetML: string,
                    part: number,
                    to: number[],
                    claim: Record<string, unknown>,
                ) =>
                    failures(
                        {
                            doenetML: `<graph>${doenetML}</graph>`,
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "s",
                                    part,
                                    to,
                                    expect: { renders: { s: claim } },
                                },
                            ],
                        },
                        core,
                    );
                const polygon =
                    '<polygon name="s" vertices="(0,0) (4,0) (0,4)"/>';
                expect(
                    await run(polygon, 2, [5, 1], {
                        vertices: [
                            [0, 0],
                            [5, 1],
                            [0, 4],
                        ],
                    }),
                ).eq("");
                // A false claim after a vertex drag fails: the second
                // vertex moved, not the first.
                expect(
                    await run(polygon, 2, [5, 1], {
                        vertices: [
                            [5, 1],
                            [4, 0],
                            [0, 4],
                        ],
                    }),
                ).toMatch(
                    /^after step 1 \(drag\): renders s: vertices is [^\n]*$/,
                );
                const polyline =
                    '<polyline name="s" vertices="(0,0) (4,0) (0,4)"/>';
                expect(
                    await run(polyline, 3, [-1, 5], {
                        vertices: [
                            [0, 0],
                            [4, 0],
                            [-1, 5],
                        ],
                    }),
                ).eq("");
                expect(
                    await run(polyline, 3, [-1, 5], {
                        vertices: [
                            [0, 0],
                            [4, 0],
                            [0, 4],
                        ],
                    }),
                ).toMatch(
                    /^after step 1 \(drag\): renders s: vertices is [^\n]*$/,
                );
                const segment =
                    '<lineSegment name="s" endpoints="(1,2) (3,4)"/>';
                expect(
                    await run(segment, 1, [0, 0], {
                        endpoints: [
                            [0, 0],
                            [3, 4],
                        ],
                    }),
                ).eq("");
                expect(
                    await run(segment, 2, [5, 5], {
                        endpoints: [
                            [1, 2],
                            [5, 5],
                        ],
                    }),
                ).eq("");
                expect(
                    await run(segment, 2, [5, 5], {
                        endpoints: [
                            [5, 5],
                            [3, 4],
                        ],
                    }),
                ).toMatch(
                    /^after step 1 \(drag\): renders s: endpoints is [^\n]*$/,
                );
                // A corner of a rectangle: the opposite corner held.
                expect(
                    await run('<rectangle name="s"/>', 3, [3, 2], {
                        vertices: [
                            [0, 0],
                            [3, 0],
                            [3, 2],
                            [0, 2],
                        ],
                    }),
                ).eq("");
                // No vertex past the last, no third end, no part of a
                // circle, and one vertex goes to one point.
                expect(await run(polygon, 4, [1, 1], {})).toMatch(
                    /^after step 1 \(drag\): Error: a <polygon> drawn with 3 vertices has no vertex 4 to drag$/,
                );
                expect(await run(segment, 3, [1, 1], {})).toMatch(
                    /^after step 1 \(drag\): Error: a <lineSegment> has no endpoint 3$/,
                );
                expect(await run('<circle name="s"/>', 1, [1, 1], {})).toMatch(
                    /^after step 1 \(drag\): Error: a <circle> has no part 1 to drag$/,
                );
                // A vector's parts are named, a shape's numbered.
                expect(await run('<vector name="s"/>', 2, [1, 1], {})).toMatch(
                    /^after step 1 \(drag\): Error: a <vector> has no part 2 to drag$/,
                );
                expect(await run(polygon, "head" as any, [1, 1], {})).toMatch(
                    /^after step 1 \(drag\): Error: a <polygon> has no part head to drag$/,
                );
                expect(await run(polygon, 1, [[1, 1]] as any, {})).toMatch(
                    /^after step 1 \(drag\): Error: one vertex or endpoint is dragged to a point, \[x, y\]$/,
                );
                expect(await run(polygon, 1, [] as any, {})).toMatch(
                    /^after step 1 \(drag\): Error: one vertex or endpoint is dragged to a point, \[x, y\]$/,
                );
            });

            it("a curve's point and its controls, each a handle it is drawn with", async () => {
                const run = async (
                    part: number | [number, number] | undefined,
                    to: [number, number],
                    shows: string,
                    attribute = "",
                ) =>
                    (
                        await failures(
                            {
                                doenetML: `<graph><curve name="c" through="(0,0) (3,3) (6,0)" ${attribute}><bezierControls>(1,0) (-1,0)</bezierControls></curve></graph><p name="p">$c.throughPoints[2] $c.controlVectors[2][1] $c.controlVectors[2][2]</p>`,
                                expect: {},
                                steps: [
                                    {
                                        do: "drag",
                                        name: "c",
                                        part,
                                        to,
                                        expect: {
                                            showsOf: [{ name: "p", shows }],
                                        },
                                    },
                                ],
                            },
                            core,
                        )
                    )
                        // The cells core loses a control's drag in the
                        // save and reload that ends a run (#5264).
                        .replace(/^after a save and reload: .*$/ms, "")
                        .trim();
                expect(await run(2, [4, 5], "(4,5) (-1,0) (1,0)")).eq("");
                expect(await run([2, 1], [-2, 1], "(3,3) (-2,1) (2,-1)")).eq(
                    "",
                );
                expect(await run([2, 2], [-2, 1], "(3,3) (2,-1) (-2,1)")).eq(
                    "",
                );
                expect(
                    await run([2, 2], [-2, 1], "(3,3) (-1,0) (1,0)"),
                ).toMatch(/^after step 1 \(drag\): p shows [^\n]*$/);
                // A held curve's drags are the core's to refuse.
                expect(
                    await run(
                        2,
                        [4, 5],
                        "(3,3) (-1,0) (1,0)",
                        'draggable="false"',
                    ),
                ).eq("");
                expect(await run(4, [1, 1], "")).toMatch(
                    /^after step 1 \(drag\): Error: a curve drawn through 3 points has no point 4 to drag$/,
                );
                expect(await run([1, 1], [1, 1], "")).toMatch(
                    /^after step 1 \(drag\): Error: point 1 of the curve is drawn with no handle for its control toward the previous point \(its handles: next\)$/,
                );
                expect(await run([3, 1], [1, 1], "")).toMatch(
                    /^after step 1 \(drag\): Error: point 3 of the curve is drawn with no handle for its control toward the previous point \(its handles: none\)$/,
                );
                expect(await run(undefined, [1, 1], "")).toMatch(
                    /^after step 1 \(drag\): Error: a <curve> is dragged by a part: /,
                );
                expect(await run(1, [[1, 1]] as any, "")).toMatch(
                    /^after step 1 \(drag\): Error: a curve's point is dragged to a point, /,
                );
                // A function's curve goes through no points to drag.
                expect(
                    await failures(
                        {
                            doenetML:
                                '<graph><curve name="c">x^2</curve></graph>',
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "c",
                                    part: 1,
                                    to: [1, 1],
                                    expect: {},
                                },
                            ],
                        },
                        core,
                    ),
                ).toMatch(
                    /^after step 1 \(drag\): Error: a curve that isn't drawn through points has none to drag$/,
                );
            });

            it("a vertex that refuses a drag, beside a whole drag that moves", async () => {
                const run = (claim: number[][]) =>
                    failures(
                        {
                            doenetML:
                                '<graph><polygon name="s" verticesDraggable="false" vertices="(0,0) (4,0) (0,4)"/></graph>',
                            expect: {},
                            steps: [
                                {
                                    do: "drag",
                                    name: "s",
                                    part: 1,
                                    to: [2, 2],
                                    expect: {
                                        renders: { s: { vertices: claim } },
                                    },
                                },
                                {
                                    do: "drag",
                                    name: "s",
                                    to: [
                                        [1, 1],
                                        [5, 1],
                                        [1, 5],
                                    ],
                                    expect: {
                                        renders: {
                                            s: {
                                                vertices: [
                                                    [1, 1],
                                                    [5, 1],
                                                    [1, 5],
                                                ],
                                            },
                                        },
                                    },
                                },
                            ],
                        },
                        core,
                    );
                expect(
                    await run([
                        [0, 0],
                        [4, 0],
                        [0, 4],
                    ]),
                ).eq("");
                expect(
                    await run([
                        [2, 2],
                        [4, 0],
                        [0, 4],
                    ]),
                ).toMatch(
                    /^after step 1 \(drag\): renders s: vertices is [^\n]*$/,
                );
            });

            it("a point with a decimal coordinate, as a reference check", async () => {
                const run = (value: string) =>
                    failures(
                        {
                            doenetML:
                                '<graph><point name="P">(2,1.5)</point></graph>',
                            expect: { references: [{ ref: "$P", value }] },
                        },
                        core,
                    );
                expect(await run("(2,1.5)")).eq("");
                expect(await run("(2,3/2)")).eq("");
                expect(await run("(2,1.25)")).toMatch(
                    /^after the load: \$P is [^\n]*, expected "\(2,1\.25\)"$/,
                );
            });

            it("a graph panned, beside one whose axes are fixed", async () => {
                /** `g`, with fixAxes or not, and the free graph `free`,
                 * each panned to (-5, 15, -8, 12); `g` claimed by
                 * `claim`, `free` claimed panned, which shows the steps
                 * are dispatched. */
                const panned = (fixAxes: boolean, claim: Expectation) =>
                    failures(
                        {
                            doenetML: `<graph name="g"${fixAxes ? " fixAxes" : ""}/><graph name="free"/>`,
                            expect: {
                                renders: {
                                    g: { xMin: -10, navigable: !fixAxes },
                                },
                            },
                            steps: [
                                {
                                    do: "navigate",
                                    name: "g",
                                    to: [-5, 15, -8, 12],
                                    expect: claim,
                                },
                                {
                                    do: "navigate",
                                    name: "free",
                                    to: [-5, 15, -8, 12],
                                    expect: {
                                        renders: {
                                            free: {
                                                xMin: -5,
                                                xMax: 15,
                                                yMin: -8,
                                                yMax: 12,
                                            },
                                        },
                                    },
                                },
                            ],
                        },
                        core,
                    );
                const at = (xMin: number, xMax: number) => ({
                    renders: { g: { xMin, xMax } },
                });
                expect(await panned(false, at(-5, 15))).eq("");
                expect(await panned(false, at(-10, 10))).toMatch(
                    /^after step 1 \(navigate\): renders g: xMin is -5, expected -10\nafter step 1 \(navigate\): renders g: xMax is 15, expected 10$/,
                );
                expect(await panned(true, at(-10, 10))).eq("");
                expect(await panned(true, at(-5, 15))).toMatch(
                    /^after step 1 \(navigate\): renders g: xMin is -10, expected -5\n[^\n]*xMax is 10, expected 15$/,
                );
            });

            it("a graph itself, and a legend in it", async () => {
                const doenetML =
                    '<graph name="g" xMin="-5" displayXAxis="false"><line>y=x</line><legend name="lg"><label>a</label></legend></graph>';
                const renders = (g: RendersCheck, lg: RendersCheck) =>
                    failures(
                        { doenetML, expect: { renders: { g, lg } } },
                        core,
                    );
                expect(
                    await renders(
                        {
                            kind: "graph",
                            xMin: -5,
                            xAxis: false,
                            xLabel: "",
                            width: "425px",
                        },
                        { kind: "legend", position: "upperright" },
                    ),
                ).eq("");
                expect(await renders({ xMin: -10 }, {})).toMatch(
                    /^after the load: renders g: xMin is -5, expected -10$/,
                );
                // A graph's description is the graph's, not correctness's.
                expect(await renders({ xAxis: true }, {})).toMatch(
                    /^after the load: renders g: xAxis is false, expected true$/,
                );
                expect(await renders({}, { kind: "point" })).toMatch(
                    /^after the load: renders lg: it is drawn as a legend, expected a point$/,
                );
            });

            it("diagnostics, after a step that writes none, the ones there at load", async () => {
                // An error in what is loaded, whatever a reader does.
                const doenetML =
                    '<number name="n">1</number><updateValue name="u" target="$n" newValue="2"/><p>$nothing</p>';
                const after = (atLoad: Expectation, atStep: Expectation) =>
                    failures(
                        {
                            doenetML,
                            expect: atLoad,
                            steps: [{ do: "click", name: "u", expect: atStep }],
                        },
                        core,
                    );
                const there: Expectation = {
                    diagnostics: [{ level: "error", marks: "$nothing" }],
                };
                expect(await after(there, {})).eq("");
                expect(await after(there, there)).eq("");
                // None at load: the error is unexpected there, and after the
                // step.
                expect(await after({}, {})).toMatch(
                    /^after the load: unexpected error [^\n]*\nafter step 1 \(click\): unexpected error [^\n]*$/,
                );
                // One more at load is missing after the step too.
                expect(
                    await after(
                        {
                            diagnostics: [
                                ...there.diagnostics!,
                                { level: "info", marks: "$n" },
                            ],
                        },
                        {},
                    ),
                ).eq(
                    'after the load: no info at "$n"\nafter step 1 (click): no info at "$n"',
                );
            });

            it("accessibility diagnostics, checked only where a case writes accessibility", async () => {
                // A graph with no short description: an accessibility
                // diagnostic at its opening tag, on both cores.
                const doenetML = '<graph name="g"/>';
                const checked = (e: Expectation) =>
                    failures({ doenetML, expect: e }, core);
                // Not written: not checked, and diagnostics leaves it out.
                expect(await checked({})).eq("");
                expect(await checked({ diagnostics: [] })).eq("");
                // Written: every one, by its level and what it marks.
                expect(
                    await checked({
                        accessibility: [
                            { level: 1, marks: "<graph", code: "doenet-a0001" },
                        ],
                    }),
                ).eq("");
                expect(await checked({ accessibility: [] })).toMatch(
                    /^after the load: unexpected accessibility level 1 doenet-a0001 at "<graph": /,
                );
                const wrong = await checked({
                    accessibility: [{ level: 2, marks: "<graph" }],
                });
                expect(wrong).toMatch(
                    /^after the load: no accessibility level 2 at "<graph"$/m,
                );
                expect(wrong).toMatch(
                    /^after the load: unexpected accessibility level 1 doenet-a0001 at "<graph"/m,
                );
                expect(
                    await checked({
                        accessibility: [{ level: 1, marks: "<graph name" }],
                    }),
                ).toMatch(/no accessibility level 1 at "<graph name"/);
                // A reference check's setup adds none of its own.
                expect(
                    await failures(
                        {
                            doenetML: '<graph name="g"/><textInput name="ti"/>',
                            expect: {
                                references: [{ ref: "$ti", value: "" }],
                                accessibility: [
                                    { level: 1, marks: "<graph" },
                                    { level: 1, marks: "<textInput" },
                                ],
                            },
                        },
                        core,
                    ),
                ).eq("");
                // In a step's expect, after the step.
                expect(
                    await failures(
                        {
                            doenetML:
                                '<textInput name="t"><label>T</label></textInput><graph name="g"/>',
                            expect: {},
                            steps: [
                                {
                                    do: "typeText",
                                    name: "t",
                                    value: "a",
                                    expect: { accessibility: [] },
                                },
                            ],
                        },
                        core,
                    ),
                ).toMatch(
                    /^after step 1 \(typeText\): unexpected accessibility level 1 doenet-a0001 at "<graph"/,
                );
            });

            it("a typed value", async () => {
                const typed = (shows: string) =>
                    failures(
                        {
                            doenetML: '<mathInput name="mi"/><p>$mi</p>',
                            expect: { shows: "[] ＿" },
                            steps: [
                                {
                                    do: "typeMath",
                                    name: "mi",
                                    value: "x+1",
                                    expect: { shows },
                                },
                            ],
                        },
                        core,
                    );
                expect(await typed("[x + 1] x + 1")).eq("");
                expect(await typed("[x + 2] x + 2")).toMatch(
                    /^after step 1 \(typeMath\): shows .*, expected "\[x \+ 2\] x \+ 2"$/,
                );
                // claimed not typed
                expect(await typed("[] ＿")).toMatch(
                    /^after step 1 \(typeMath\): shows /,
                );
            });

            it("an edit typed and not entered", async () => {
                const edited = (shows: string, value = "＿") =>
                    failures(
                        {
                            doenetML:
                                '<mathInput name="mi"/><p name="p">$mi</p>',
                            expect: { shows: "[] ＿" },
                            steps: [
                                {
                                    do: "editMath",
                                    name: "mi",
                                    value: "x+1",
                                    expect: {
                                        showsOf: [
                                            { name: "mi", shows },
                                            { name: "p", shows: value },
                                        ],
                                    },
                                },
                            ],
                        },
                        core,
                    );
                // The box holds the edit on both cores (#3627).
                const box = "[x + 1]";
                expect(await edited(box)).eq("");
                expect(await edited("[x + 2]")).toMatch(
                    /^after step 1 \(editMath\): mi shows .*, expected "\[x \+ 2\]"$/,
                );
                // claimed as the other box
                expect(await edited("[]")).toMatch(
                    /^after step 1 \(editMath\): mi shows /,
                );
                // the value is unchanged on both: claimed entered, it fails
                expect(await edited(box, "x + 1")).toMatch(
                    /^after step 1 \(editMath\): p shows "＿", expected "x \+ 1"$/,
                );
            });

            it("a submitted answer's credit", async () => {
                expect(await failures(submitted("x", credit(1)), core)).eq("");
                expect(await failures(submitted("x", credit(0)), core)).toMatch(
                    /^after step 2 \(submit\): \$a\.creditAchieved is \[1\], expected 0$/,
                );
                expect(await failures(submitted("y", credit(0)), core)).eq("");
                expect(await failures(submitted("y", credit(1)), core)).toMatch(
                    /^after step 2 \(submit\): \$a\.creditAchieved is \[0\], expected 1$/,
                );
            });

            it("a choice chosen by its text or by its place as shown", async () => {
                const chosen = (step: Step, shows: string) =>
                        failures(
                            {
                                doenetML:
                                    '<choiceInput name="ci"><choice>cat</choice><choice>dog</choice><choice>  bird </choice></choiceInput><p name="p">$ci</p>',
                                expect: {
                                    showsOf: [{ name: "ci", shows: "[]" }],
                                },
                                steps: [
                                    step,
                                    {
                                        do: "choose",
                                        name: "ci",
                                        index: 1,
                                        expect: {
                                            showsOf: [
                                                { name: "ci", shows: "[cat]" },
                                                { name: "p", shows: "cat" },
                                            ],
                                        },
                                    },
                                ],
                            },
                            core,
                        ).then((f) => f.replace(/\n?after step 2[^\n]*/g, "")),
                    byText = (text: string | string[], shows: string) =>
                        chosen(
                            {
                                do: "choose",
                                name: "ci",
                                text,
                                expect: {
                                    showsOf: [
                                        { name: "ci", shows: `[${shows}]` },
                                        { name: "p", shows },
                                    ],
                                },
                            },
                            shows,
                        ),
                    byIndex = (index: number, shows: string) =>
                        chosen(
                            {
                                do: "choose",
                                name: "ci",
                                index,
                                expect: {
                                    showsOf: [
                                        { name: "ci", shows: `[${shows}]` },
                                        { name: "p", shows },
                                    ],
                                },
                            },
                            shows,
                        );
                expect(await byText("dog", "dog")).eq("");
                expect(await byText("dog", "cat")).toMatch(
                    /^after step 1 \(choose\): ci shows "\[dog\]", expected "\[cat\]"/,
                );
                // spaces around a choice's text, or around the text given,
                // are ignored
                expect(await byText(" bird", "bird")).eq("");
                expect(await byIndex(2, "dog")).eq("");
                expect(await byIndex(3, "bird")).eq("");
                expect(await byIndex(2, "cat")).toMatch(
                    /^after step 1 \(choose\): ci shows "\[dog\]"/,
                );
                // what a reader couldn't choose fails the step
                expect(await byText("mouse", "mouse")).toMatch(
                    /^after step 1 \(choose\): Error: no choice of "ci" shows "mouse"/,
                );
                expect(await byIndex(4, "")).toMatch(
                    /^after step 1 \(choose\): Error: the choice input "ci" shows 3 choices: it has no choice 4/,
                );
                expect(await byText(["cat", "dog"], "cat, dog")).toMatch(
                    /^after step 1 \(choose\): Error: the choice input "ci" selects one choice/,
                );
                expect(await byText([], "")).toMatch(
                    /^after step 1 \(choose\): Error: the choice input "ci" selects one choice/,
                );
                // the second step's claim is checked too: a step that
                // chose nothing would fail it
                expect(
                    await failures(
                        {
                            doenetML:
                                '<choiceInput name="ci"><choice>cat</choice><choice>dog</choice></choiceInput>',
                            expect: {},
                            steps: [
                                {
                                    do: "choose",
                                    name: "ci",
                                    index: 2,
                                    expect: {
                                        showsOf: [{ name: "ci", shows: "[]" }],
                                    },
                                },
                            ],
                        },
                        core,
                    ),
                ).toMatch(/^after step 1 \(choose\): ci shows "\[dog\]"/);
            });

            it("a choose step that can't say which choice it means", async () => {
                const step = (doenetML: string, chosen: Partial<Step>) =>
                    failures(
                        {
                            doenetML,
                            expect: {},
                            steps: [
                                {
                                    do: "choose",
                                    name: "ci",
                                    ...chosen,
                                    expect: {},
                                } as Step,
                            ],
                        },
                        core,
                    );
                expect(
                    await step(
                        '<choiceInput name="ci"><choice>cat</choice><choice>cat</choice></choiceInput>',
                        { text: "cat" },
                    ),
                ).toMatch(
                    /^after step 1 \(choose\): Error: 2 choices of "ci" show "cat": choose by index/,
                );
                expect(
                    await step(
                        '<choiceInput name="ci" selectMultiple><choice>cat</choice><choice>dog</choice></choiceInput>',
                        { index: [2, 2] },
                    ),
                ).toMatch(
                    /^after step 1 \(choose\): Error: a choose step names each choice of "ci" once/,
                );
                expect(
                    await step('<textInput name="ci"/>', { text: "cat" }),
                ).toMatch(
                    /^after step 1 \(choose\): Error: "ci" is a <textInput>: a choose step chooses in a choice input/,
                );
                expect(
                    await step(
                        '<choiceInput name="ci" hide><choice>cat</choice></choiceInput>',
                        { text: "cat" },
                    ),
                ).toMatch(
                    /^after step 1 \(choose\): Error: the choice input "ci" draws no choices/,
                );
                // a hidden choice, which only the JavaScript core draws
                // hidden (the cells core refuses `hide` on a choice, #3693)
                if (core === "js") {
                    expect(
                        await step(
                            '<choiceInput name="ci"><choice>cat</choice><choice hide>dog</choice></choiceInput>',
                            { text: "dog" },
                        ),
                    ).toMatch(
                        /^after step 1 \(choose\): Error: choice 2 of "ci" is hidden: a reader can't choose it/,
                    );
                }
            });

            it("several choices chosen, in the order the renderer sends them", async () => {
                const several = (
                    inline: boolean,
                    text: string[],
                    shows: string,
                ) =>
                    failures(
                        {
                            doenetML: `<choiceInput name="ci" selectMultiple${inline ? " inline" : ""}><choice>cat</choice><choice>dog</choice><choice>bird</choice></choiceInput>`,
                            expect: {},
                            steps: [
                                {
                                    do: "choose",
                                    name: "ci",
                                    text,
                                    expect: {
                                        showsOf: [{ name: "ci", shows }],
                                    },
                                },
                                {
                                    do: "choose",
                                    name: "ci",
                                    text: [],
                                    expect: {
                                        showsOf: [{ name: "ci", shows: "[]" }],
                                    },
                                },
                            ],
                        },
                        core,
                    );
                // checkboxes send the places in increasing order
                expect(await several(false, ["bird", "cat"], "[cat, bird]")).eq(
                    "",
                );
                expect(
                    await several(false, ["bird", "cat"], "[bird, cat]"),
                ).toMatch(/^after step 1 \(choose\): ci shows "\[cat, bird\]"/);
                // a dropdown in the order they were picked
                expect(await several(true, ["bird", "cat"], "[bird, cat]")).eq(
                    "",
                );
                expect(
                    await several(true, ["bird", "cat"], "[cat, bird]"),
                ).toMatch(/^after step 1 \(choose\): ci shows "\[bird, cat\]"/);
            });

            it("reads how many variants a document has, their names, and which is loaded", async () => {
                // A selection of three, whose three variants are its picks.
                const select = (n: number) =>
                    `<variantControl numVariants="${n}" variantNames="cat dog"/><selectFromSequence from="1" to="${n}"/>`;
                const run = (
                    asked: number,
                    expect: Expectation,
                    then: Expectation,
                ) =>
                    failures(
                        {
                            doenetML: select(3),
                            variants: [asked],
                            expect,
                            steps: [
                                {
                                    do: "load",
                                    doenetML: select(4),
                                    expect: then,
                                },
                            ],
                        },
                        core,
                    );
                const names = ["cat", "dog", "c"];
                const right = { numVariants: 3, variantNames: names };
                const then = { numVariants: 4 };
                expect(await run(2, { ...right, variant: 2 }, then)).eq("");
                expect(await run(2, { ...right, variant: "dog" }, then)).eq("");
                // A number past the last wraps around.
                expect(await run(5, { ...right, variant: 2 }, then)).eq("");
                expect(
                    await run(
                        2,
                        {
                            numVariants: 4,
                            variantNames: ["dog", "cat", "c"],
                            variant: 1,
                        },
                        { numVariants: 3, variant: "cat" },
                    ),
                ).eq(
                    [
                        "after the load (variant 2): the document has 3 variants, expected 4",
                        'after the load (variant 2): the variants are named ["cat","dog","c"], expected ["dog","cat","c"]',
                        "after the load (variant 2): variant 2 is loaded, expected 1",
                        "after step 1 (load) (variant 2): the document has 4 variants, expected 3",
                        'after step 1 (load) (variant 2): variant "dog" is loaded, expected "cat"',
                    ].join("\n"),
                );
            });

            it("«≠a» holds across a load in another variant, and fails across a load in the same one", async () => {
                // Five draws from a million: a chance repeat is negligible.
                // A selection, which the variant decides on both cores.
                const reloaded = (variant: number | undefined) =>
                    failures(
                        {
                            doenetML:
                                '<selectFromSequence numToSelect="5" from="1" to="1000000"/>',
                            variants: [1],
                            expect: { shows: "«a»" },
                            steps: [
                                {
                                    do: "load",
                                    ...(variant === undefined
                                        ? {}
                                        : { variant }),
                                    expect: { shows: "«≠a»" },
                                },
                            ],
                        },
                        core,
                    );
                expect(await reloaded(2)).eq("");
                expect(await reloaded(undefined)).toMatch(
                    /^after step 1 \(load\) \(variant 1\): shows /,
                );
            });

            it("«≠a» whose «a» a failed check left unbound is a failure, not an error", async () => {
                expect(
                    await failures(
                        {
                            doenetML: '<p name="p">1</p>',
                            expect: {
                                showsOf: [{ name: "q", shows: "«a»" }],
                            },
                            steps: [
                                {
                                    do: "reload",
                                    expect: {
                                        showsOf: [{ name: "p", shows: "«≠a»" }],
                                    },
                                },
                            ],
                        },
                        core,
                    ),
                ).toMatch(
                    /after step 1 \(reload\): p shows "1": «≠a» can't be checked, since the check that binds «a» failed/,
                );
            });

            it("an empty input written in typeset math shows as ＿, as on the other core", async () => {
                expect(
                    await failures(
                        {
                            doenetML:
                                '<p><m>x = <mathInput name="mi"/> + 3</m></p>',
                            expect: { shows: "x = ＿ + 3" },
                        },
                        core,
                    ),
                ).eq("");
            });

            it("a button shows its label, and a section, a subsection, a problem and a part their titles", async () => {
                for (const [doenetML, shown] of [
                    [
                        '<number name="n">1</number><updateValue target="$n" newValue="$n+1"><label>Adjust graph axes to fit</label></updateValue>',
                        "1 Adjust graph axes to fit",
                    ],
                    [
                        '<number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/><callAction target="$uv" actionName="updateValue"><label>Go</label></callAction>',
                        "1 Go",
                    ],
                    [
                        '<number name="n">1</number><updateValue target="$n" newValue="$n+1"/>',
                        "1",
                    ],
                    [
                        "<section><title>Intro <m>x</m></title><p>a</p></section>",
                        "Intro x a",
                    ],
                    [
                        "<subsection><title>Sub</title><p>a</p></subsection>",
                        "Sub a",
                    ],
                    [
                        "<problem><title>Prob</title><p>a</p></problem>",
                        "Prob a",
                    ],
                    ["<part><title>Part</title><p>a</p></part>", "Part a"],
                ]) {
                    expect(
                        await failures(
                            { doenetML, expect: { shows: shown } },
                            core,
                        ),
                        doenetML,
                    ).eq("");
                }
            });

            it("showsOf finds a component inside a section's title", async () => {
                expect(
                    await failures(
                        {
                            doenetML:
                                '<section><title><text name="q">Q</text></title><p>a</p></section>',
                            expect: {
                                shows: "Q a",
                                showsOf: [{ name: "q", shows: "Q" }],
                            },
                        },
                        core,
                    ),
                ).eq("");
            });

            it("a choice chosen in a shuffled input is the one drawn with that text", async () => {
                // The place sent is the place the choice is drawn at: a
                // reader's choice of `c` shows `[c]`, whatever the order.
                for (const variant of [1, 2, 3]) {
                    expect(
                        await failures(
                            {
                                doenetML:
                                    '<choiceInput name="ci" shuffleOrder><choice>a</choice><choice>b</choice><choice>c</choice><choice>d</choice></choiceInput>',
                                variants: [variant],
                                expect: {},
                                steps: [
                                    {
                                        do: "choose",
                                        name: "ci",
                                        text: "c",
                                        expect: {
                                            showsOf: [
                                                { name: "ci", shows: "[c]" },
                                            ],
                                        },
                                    },
                                ],
                            },
                            core,
                        ),
                    ).eq("");
                }
            });

            it("a step into an answer's own input, which has no name", async () => {
                /** `value` typed (or set) in the answer `a` itself, then
                 * submitted, its credit claimed `claimed`. */
                const ownInput = (
                    doenetML: string,
                    step: Step,
                    claimed: number,
                ): RunnableCase => ({
                    doenetML,
                    expect: {
                        references: [{ ref: "$a.creditAchieved", value: 0 }],
                    },
                    steps: [
                        step,
                        { do: "submit", name: "a", expect: credit(claimed) },
                    ],
                });
                const math = (value: string, claimed: number) =>
                    ownInput(
                        '<answer name="a">x+y</answer>',
                        { do: "typeMath", name: "a", value, expect: {} },
                        claimed,
                    );
                // the math input the answer adds
                expect(await failures(math("x+y", 1), core)).eq("");
                expect(await failures(math("x+y", 0), core)).toMatch(
                    /^after step 2 \(submit\): \$a\.creditAchieved is \[1\], expected 0$/,
                );
                expect(await failures(math("x", 0), core)).eq("");
                expect(await failures(math("x", 1), core)).toMatch(
                    /^after step 2 \(submit\): \$a\.creditAchieved is \[0\], expected 1$/,
                );
                // an input written in the answer with no name: what is
                // typed there is what is compared
                const text = (value: string, claimed: number) =>
                    ownInput(
                        '<answer name="a"><textInput/><award>hi</award></answer>',
                        { do: "typeText", name: "a", value, expect: {} },
                        claimed,
                    );
                expect(await failures(text("hi", 1), core)).eq("");
                expect(await failures(text("hi", 0), core)).toMatch(
                    /^after step 2 \(submit\): \$a\.creditAchieved is \[1\], expected 0$/,
                );
                expect(await failures(text("ho", 0), core)).eq("");
                expect(await failures(text("ho", 1), core)).toMatch(
                    /^after step 2 \(submit\): \$a\.creditAchieved is \[0\], expected 1$/,
                );
                // a boolean input
                const bool = (value: boolean, claimed: number) =>
                    ownInput(
                        '<answer name="a"><boolean>true</boolean></answer>',
                        { do: "setBoolean", name: "a", value, expect: {} },
                        claimed,
                    );
                expect(await failures(bool(true, 1), core)).eq("");
                expect(await failures(bool(false, 0), core)).eq("");
                expect(await failures(bool(false, 1), core)).toMatch(
                    /^after step 2 \(submit\): \$a\.creditAchieved is \[0\], expected 1$/,
                );
                // a choice input: the one the answer adds for its choices
                const chose = (text: string, claimed: number) =>
                    ownInput(
                        '<answer name="a"><choice credit="0.5">cat</choice><choice credit="1">dog</choice><choice>bird</choice></answer>',
                        { do: "choose", name: "a", text, expect: {} },
                        claimed,
                    );
                expect(await failures(chose("dog", 1), core)).eq("");
                expect(await failures(chose("cat", 0.5), core)).eq("");
                expect(await failures(chose("bird", 0), core)).eq("");
                expect(await failures(chose("bird", 1), core)).toMatch(
                    /^after step 2 \(submit\): \$a\.creditAchieved is \[0\], expected 1$/,
                );
                // a reference to an input elsewhere, as an award's content,
                // is its value, not a second input of the answer's
                expect(
                    await failures(
                        ownInput(
                            '<mathInput name="m" prefill="5"/><answer name="a"><award>$m</award></answer>',
                            {
                                do: "typeMath",
                                name: "a",
                                value: "5",
                                expect: {},
                            },
                            1,
                        ),
                        core,
                    ),
                ).eq("");
                // an answer drawing two inputs: the step can't choose
                const two = await failures(
                    ownInput(
                        '<answer name="a"><mathInput/><mathInput/><award><when>true</when></award></answer>',
                        { do: "typeMath", name: "a", value: "x", expect: {} },
                        1,
                    ),
                    core,
                );
                expect(two).toMatch(
                    /after step 1 \(typeMath\): .*the answer "a" has 2 inputs/,
                );
                // and none: an answer whose inputs are written elsewhere
                const none = await failures(
                    {
                        doenetML:
                            '<mathInput name="mi" forAnswer="$a"/><answer name="a"><award><when>$mi = x</when></award></answer>',
                        expect: {},
                        steps: [
                            {
                                do: "typeMath",
                                name: "a",
                                value: "x",
                                expect: {},
                            },
                        ],
                    },
                    core,
                );
                expect(none).toMatch(
                    /after step 1 \(typeMath\): .*the answer "a" has no input/,
                );
                // an edit (a keystroke, not entered) reaches the answer's
                // own input too: an <answer> itself has no such action. (The
                // edit is entered at the reload the runner adds, SAVING-2.4,
                // so only the step is checked.)
                for (const [doenetML, step] of [
                    ['<answer name="a">x+y</answer>', "editMath"],
                    ['<answer name="a" type="text">hi</answer>', "editText"],
                ] as const) {
                    expect(
                        await failures(
                            {
                                doenetML,
                                expect: {},
                                steps: [
                                    {
                                        do: step,
                                        name: "a",
                                        value: "x",
                                        expect: {},
                                    },
                                ],
                            },
                            core,
                        ),
                    ).not.toMatch(/after step 1/);
                }
            });

            it("a number typed into a pretzel's box, found by the statement beside it", async () => {
                const doenetML =
                    '<pretzel name="p" mode="circuit"><problem><statement><p>P 1</p></statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem><statement>same</statement><answer>A3</answer></problem><problem><statement>same</statement><answer>A4</answer></problem></pretzel><textInput name="ti"/><pretzel name="h" hide><problem><statement>P5</statement><answer>A5</answer></problem></pretzel>';
                const typed = (name: string, beside: string, shows?: string) =>
                    failures(
                        {
                            doenetML,
                            expect: {},
                            steps: [
                                {
                                    do: "typeText",
                                    name,
                                    beside,
                                    value: "7",
                                    expect:
                                        shows === undefined ? {} : { shows },
                                },
                            ],
                        },
                        core,
                    );
                const box = (value: string) => `«a»[${value}] P2«b»`;
                expect(await typed("p", "P2", box("7"))).eq("");
                expect(await typed("p", "P2", box("8"))).toMatch(
                    /^after step 1 \(typeText\): shows /,
                );
                // Whitespace is ignored, as in `shows`; a circuit's first
                // box takes nothing.
                expect(await typed("p", "P1", "«a»[1] P1«b»")).eq("");
                expect(await typed("p", "P3")).toMatch(
                    /after step 1 \(typeText\): .*draws no box beside a statement that shows "P3"/,
                );
                expect(await typed("p", "same")).toMatch(
                    /draws 2 boxes beside a statement that shows "same"/,
                );
                expect(await typed("ti", "P2")).toMatch(
                    /"ti" is a <textInput>: only a pretzel has boxes beside statements/,
                );
                expect(await typed("h", "P5")).toMatch(
                    /can't type into "h": it isn't drawn/,
                );
            });

            it("a case's flags reach the core, at the load, a reload and a load step", async () => {
                /** `x` typed into `mi` after the load (and again after a
                 * reload), with the host's `flags`, claimed to show
                 * `claimed`. Under `readOnly` the document refuses every
                 * change a reader asks for, on both cores. */
                const typed = (
                    flags: RunnableCase["flags"],
                    claimed: string,
                ): Promise<string> =>
                    failures(
                        {
                            doenetML: '<mathInput name="mi"/><p>$mi</p>',
                            flags,
                            expect: { shows: "[] ＿" },
                            steps: [
                                {
                                    do: "typeMath",
                                    name: "mi",
                                    value: "x",
                                    expect: { shows: claimed },
                                },
                                { do: "reload", expect: {} },
                                {
                                    do: "typeMath",
                                    name: "mi",
                                    value: "x",
                                    expect: { shows: claimed },
                                },
                                { do: "load", expect: {} },
                                {
                                    do: "typeMath",
                                    name: "mi",
                                    value: "x",
                                    expect: { shows: claimed },
                                },
                            ],
                        },
                        core,
                    );
                expect(await typed({ readOnly: true }, "[] ＿")).eq("");
                expect(await typed(undefined, "[x] x")).eq("");
                // a flag that never reached the core: the value is taken
                expect(await typed(undefined, "[] ＿")).toMatch(
                    /^after step 1 \(typeMath\): shows "\[x\][^"]*x"/,
                );
                // the flag is lost at the reload and at the load: the second
                // and third entries are taken
                expect(await typed({ readOnly: true }, "[x] x")).toMatch(
                    /^after step 1 \(typeMath\): shows "\[\][^"]*＿", expected "\[x\] x"\nafter step 3 \(typeMath\): shows "\[\][^"]*＿", expected "\[x\] x"\nafter step 5 \(typeMath\): shows "\[\][^"]*＿", expected "\[x\] x"$/,
                );
            });

            it.runIf(core === "js")(
                "a submit naming a matching clicks its own check-work button",
                async () => {
                    /** The matching `m`, with nothing matched, submitted,
                     * its submissions claimed `claimed`. A matching is
                     * graded as one, as an answer is: its button is its
                     * own. */
                    const submitted = (claimed: number): Promise<string> =>
                        failures(
                            {
                                doenetML:
                                    '<matching name="m"><premise>A</premise><response>1</response></matching>',
                                expect: {},
                                steps: [
                                    {
                                        do: "submit",
                                        name: "m",
                                        expect: {
                                            references: [
                                                {
                                                    ref: "$m.numSubmissions",
                                                    value: claimed,
                                                },
                                            ],
                                        },
                                    },
                                ],
                            },
                            core,
                        );
                    expect(await submitted(1)).eq("");
                    expect(await submitted(0)).toMatch(
                        /^after step 1 \(submit\): \$m\.numSubmissions is \[1\], expected 0$/,
                    );
                },
            );

            it("a submit naming a container clicks its check-work button", async () => {
                /** `x` typed into `a`, whose right response is `x`, then
                 * the check-work button of the section `s` clicked, with
                 * `a`'s credit claimed `claimed`. */
                const checked = (claimed: number): Promise<string> =>
                    failures(
                        {
                            doenetML:
                                '<section name="s" sectionWideCheckWork><answer name="a">x</answer><answer name="b">y</answer></section>',
                            expect: credit(0),
                            steps: [
                                {
                                    do: "typeMath",
                                    name: "a",
                                    value: "x",
                                    expect: credit(0),
                                },
                                {
                                    do: "submit",
                                    name: "s",
                                    expect: credit(claimed),
                                },
                            ],
                        },
                        core,
                    );
                expect(await checked(1)).eq("");
                expect(await checked(0)).toMatch(
                    /^after step 2 \(submit\): \$a\.creditAchieved is \[1\], expected 0$/,
                );
            });

            it("a step naming a component the document doesn't have", async () => {
                const step = (name: string) =>
                    failures(
                        {
                            doenetML: '<mathInput name="mi"/><p>$mi</p>',
                            expect: {},
                            steps: [
                                {
                                    do: "typeMath",
                                    name,
                                    value: "x",
                                    expect: {},
                                },
                            ],
                        },
                        core,
                    );
                expect(await step("mi")).eq("");
                expect(await step("nope")).toMatch(
                    /^after step 1 \(typeMath\): .*"nope" does not resolve/,
                );
            });

            it("a step's claim fails although the load's holds", async () => {
                const second = (coords: number[]) =>
                    failures(
                        {
                            doenetML: MOVABLE,
                            expect: { renders: { P: { coords: [1, 2] } } },
                            steps: [
                                {
                                    do: "drag",
                                    name: "P",
                                    to: [3, 4],
                                    expect: {
                                        renders: { P: { coords: [3, 4] } },
                                    },
                                },
                                {
                                    do: "drag",
                                    name: "P",
                                    to: [5, 6],
                                    expect: { renders: { P: { coords } } },
                                },
                            ],
                        },
                        core,
                    );
                expect(await second([5, 6])).eq("");
                // only the second step fails: not the load, not step 1
                expect(await second([3, 4])).toMatch(
                    /^after step 2 \(drag\): renders P: coords is [^\n]*$/,
                );
            });
        },
    );
}

describe("a drag step with a path", () => {
    const step = {
        do: "drag",
        name: "P",
        path: [
            [2, 5],
            [4, 5],
        ],
        to: [5, 5],
        expect: {},
    } as Extract<Step, { do: "drag" }>;
    it("is one drag: each core's moves on the way, then the one at the end", () => {
        expect(stepActions("js", step, 3, "point")).toEqual([
            {
                componentIdx: 3,
                actionName: "movePoint",
                args: { x: 2, y: 5, transient: true, skippable: true },
            },
            {
                componentIdx: 3,
                actionName: "movePoint",
                args: { x: 4, y: 5, transient: true, skippable: true },
            },
            {
                componentIdx: 3,
                actionName: "movePoint",
                args: { x: 5, y: 5, transient: true, skippable: true },
            },
            { componentIdx: 3, actionName: "movePoint", args: { x: 5, y: 5 } },
        ]);
        // The cells core's moves name their drag, one id for all of them,
        // and the last ends it (ADR 0120 A20).
        const cells = stepActions("cells", step, 3, "point");
        const id = (cells[0]?.args?.drag as { id: number } | undefined)?.id;
        expect(typeof id).toBe("number");
        expect(cells).toEqual([
            {
                componentIdx: 3,
                actionName: "move",
                args: { x: 2, y: 5, drag: { id } },
            },
            {
                componentIdx: 3,
                actionName: "move",
                args: { x: 4, y: 5, drag: { id } },
            },
            {
                componentIdx: 3,
                actionName: "move",
                args: { x: 5, y: 5, drag: { id, end: true } },
            },
        ]);
        // Each drag its own.
        const again = stepActions("cells", step, 3, "point");
        expect(again[0]?.args?.drag).not.toEqual({ id });
    });
    it("is for a point only", () => {
        for (const core of ["js", "cells"] as CoreName[]) {
            expect(() => stepActions(core, step, 3, "circle")).toThrow(
                /a drag passes through a path only for a point, not a <circle>/,
            );
        }
    });
    it("refuses a path that isn't places", () => {
        expect(() =>
            stepActions(
                "js",
                { ...step, path: [[2, 5, "x"]] as unknown as number[][] },
                3,
                "point",
            ),
        ).toThrow(/a drag's path is a list of the places it passes through/);
        expect(() =>
            stepActions("js", { ...step, path: [] }, 3, "point"),
        ).toThrow(/a drag's path is a list of the places it passes through/);
    });
});

describe("a drag step on a cobweb", () => {
    const drag = (part: number | undefined, to: number[] | number[][]) =>
        stepActions(
            "js",
            { do: "drag", name: "c", to, part, expect: {} },
            3,
            "cobwebPolyline",
        );
    it("sends one vertex, by its index from 0", () => {
        expect(drag(2, [4, 5])).toEqual([
            {
                componentIdx: 3,
                actionName: "movePolyline",
                args: {
                    pointCoords: { 1: [4, 5] },
                    sourceDetails: { vertex: 1 },
                },
            },
        ]);
    });
    it("refuses a drag of the whole, or to what isn't a point", () => {
        expect(() => drag(undefined, [[4, 5]])).toThrow(
            /is dragged by a vertex/,
        );
        expect(() => drag(2, [[4, 5]])).toThrow(/is dragged to a point/);
    });
});

describe("a navigate step", () => {
    const step = {
        do: "navigate",
        name: "g",
        to: [-5, 15, -8, 12],
        expect: {},
    } as Extract<Step, { do: "navigate" }>;
    it("is each core's own action for a pan or a zoom, with the new bounds", () => {
        const args = { xMin: -5, xMax: 15, yMin: -8, yMax: 12 };
        expect(stepActions("js", step, 3, "graph")).toEqual([
            { componentIdx: 3, actionName: "changeAxisLimits", args },
        ]);
        expect(stepActions("cells", step, 3, "graph")).toEqual([
            { componentIdx: 3, actionName: "changeBoundingBox", args },
        ]);
    });
    it("navigates only a graph", () => {
        expect(() => stepActions("js", step, 3, "point")).toThrow(
            /a <point> is not a graph to navigate/,
        );
    });
});

describe("a click step's action", () => {
    // What a renderer sends: a button's action with nothing, an object's
    // click naming the object (`componentIdx`), which the JavaScript core
    // needs to set off what waits on it.
    it.each([
        ["updateValue", "updateValue", {}],
        ["callAction", "callAction", {}],
        ["triggerSet", "triggerActions", {}],
        ["point", "pointClicked", { componentIdx: 7 }],
        ["polygon", "polygonClicked", { componentIdx: 7 }],
        ["triangle", "polygonClicked", { componentIdx: 7 }],
        ["rectangle", "polygonClicked", { componentIdx: 7 }],
        ["regularPolygon", "polygonClicked", { componentIdx: 7 }],
        ["lineSegment", "lineSegmentClicked", { componentIdx: 7 }],
        ["polyline", "polylineClicked", { componentIdx: 7 }],
        ["line", "lineClicked", { componentIdx: 7 }],
        ["circle", "circleClicked", { componentIdx: 7 }],
    ])("a <%s> clicked sends %s", (componentType, actionName, args) => {
        for (const core of ["js", "cells"] as CoreName[]) {
            expect(
                stepActions(
                    core,
                    { do: "click", name: "x", expect: {} },
                    7,
                    componentType,
                ),
            ).toEqual([{ componentIdx: 7, actionName, args }]);
        }
    });

    it("sends an equilibrium object's switch, then a point's or a line's click", () => {
        const clicked = (componentType: string) =>
            stepActions(
                "js",
                { do: "click", name: "x", expect: {} },
                7,
                componentType,
            ).map((action) => action.actionName);
        expect(clicked("equilibriumPoint")).toEqual([
            "switchPoint",
            "pointClicked",
        ]);
        expect(clicked("equilibriumLine")).toEqual([
            "switchLine",
            "lineClicked",
        ]);
        expect(clicked("equilibriumCurve")).toEqual(["switchCurve"]);
    });

    it("refuses an object it has no click for", () => {
        expect(() =>
            stepActions(
                "js",
                { do: "click", name: "x", expect: {} },
                7,
                "angle",
            ),
        ).toThrow("no click for a <angle>");
    });

    it("sends nothing for a click on an error box, on both cores", () => {
        for (const core of ["js", "cells"] as CoreName[]) {
            expect(
                stepActions(
                    core,
                    { do: "click", name: "x", expect: {} },
                    7,
                    "_error",
                ),
            ).toEqual([]);
        }
    });
});

describe("a focus step's action", () => {
    const focused = (core: CoreName, componentType: string) =>
        stepActions(
            core,
            { do: "focus", name: "x", expect: {} },
            7,
            componentType,
        );

    // What the JavaScript renderers send, on both cores: the focus naming
    // the object focused, as a click does.
    it.each([
        ["point", "pointFocused"],
        ["polygon", "polygonFocused"],
        ["triangle", "polygonFocused"],
        ["rectangle", "polygonFocused"],
        ["regularPolygon", "polygonFocused"],
        ["lineSegment", "lineSegmentFocused"],
        ["polyline", "polylineFocused"],
        ["line", "lineFocused"],
        ["circle", "circleFocused"],
        ["text", "textFocused"],
        ["number", "numberFocused"],
        ["label", "labelFocused"],
        ["image", "imageFocused"],
        // Not the switch a click sends first.
        ["equilibriumPoint", "pointFocused"],
        ["equilibriumLine", "lineFocused"],
        ["equilibriumCurve", "curveFocused"],
    ])("a <%s> focused sends %s", (componentType, actionName) => {
        for (const core of ["js", "cells"] as CoreName[]) {
            expect(focused(core, componentType)).toEqual([
                { componentIdx: 7, actionName, args: { componentIdx: 7 } },
            ]);
        }
    });

    it.each(["updateValue", "callAction", "triggerSet", "angle"])(
        "refuses a <%s>, which has no focus to send",
        (componentType) => {
            expect(() => focused("js", componentType)).toThrow(
                `no focus for a <${componentType}>`,
            );
        },
    );

    it("sends nothing for an error box, on both cores", () => {
        for (const core of ["js", "cells"] as CoreName[]) {
            expect(focused(core, "_error")).toEqual([]);
        }
    });
});

describe("an open or a close step on a hint the host hides", () => {
    it("fails on the JavaScript core, which sends the hint hidden by the host", async () => {
        const got = await failures(
            {
                doenetML: '<hint name="h"><p>y</p></hint>',
                flags: { showHints: false },
                expect: {},
                steps: [{ do: "open", name: "h", expect: {} }],
            },
            "js",
        );
        expect(got).toMatch(/can't open "h": the host hides hints/);
    });
});

describe("an open or a close step", () => {
    it("sends what each core's renderer sends for a click on the heading", () => {
        const step = (d: "open" | "close") =>
            ({ do: d, name: "x" }) as Extract<Step, { do: "open" | "close" }>;
        for (const core of ["js", "cells"] as const) {
            for (const type of ["solution", "givenAnswer"]) {
                expect(stepActions(core, step("open"), 3, type)).toEqual([
                    { componentIdx: 3, actionName: "revealSolution", args: {} },
                ]);
                expect(stepActions(core, step("close"), 3, type)).toEqual([
                    { componentIdx: 3, actionName: "closeSolution", args: {} },
                ]);
            }
            expect(stepActions(core, step("open"), 3, "section")).toEqual([
                { componentIdx: 3, actionName: "revealSection", args: {} },
            ]);
            expect(stepActions(core, step("close"), 3, "aside")).toEqual([
                { componentIdx: 3, actionName: "closeSection", args: {} },
            ]);
        }
        expect(stepActions("js", step("open"), 3, "hint")).toEqual([
            { componentIdx: 3, actionName: "revealHint", args: {} },
        ]);
        expect(stepActions("js", step("close"), 3, "hint")).toEqual([
            { componentIdx: 3, actionName: "closeHint", args: {} },
        ]);
        expect(stepActions("cells", step("open"), 3, "hint")).toEqual([
            { componentIdx: 3, actionName: "toggle", args: { open: true } },
        ]);
        expect(stepActions("cells", step("close"), 3, "hint")).toEqual([
            { componentIdx: 3, actionName: "toggle", args: { open: false } },
        ]);
    });
    it("is refused for what has no heading to click", () => {
        const open = { do: "open", name: "x" } as Extract<Step, { do: "open" }>;
        expect(() => stepActions("js", open, 3, "p")).toThrow(
            /no open for a <p>/,
        );
        expect(() => stepActions("cells", open, 3, "mathInput")).toThrow(
            /only a solution, a hint or a collapsible division/,
        );
    });
});

describe("a choose step driven outside runCase", () => {
    const step = { do: "choose", name: "ci", text: "dog" } as Extract<
        Step,
        { do: "choose" }
    >;
    it("is not sent without the places it chooses", () => {
        expect(() => stepActions("cells", step, 3, "choiceInput")).toThrow(
            /needs the places it chooses/,
        );
        expect(stepActions("cells", step, 3, "choiceInput", [2])).toEqual([
            {
                componentIdx: 3,
                actionName: "updateSelectedIndices",
                args: { selectedIndices: [2] },
            },
        ]);
    });
    it("reads the places from a flat DAST whose elements are keyed by id, as the cells bridge's are", () => {
        const element = {
            type: "element",
            name: "choiceInput",
            data: {
                id: 3,
                props: { choiceTexts: ["cat", "dog"], selectedIndices: [] },
            },
        };
        expect(
            placesChosenIn(
                { elements: { 3: element } },
                3,
                "choiceInput",
                step,
            ),
        ).toEqual([2]);
        expect(
            placesChosenIn(
                { elements: [, , , element] },
                3,
                "choiceInput",
                step,
            ),
        ).toEqual([2]);
    });
});

describe("the cells core's save and reload of an edit not entered", () => {
    const doenetML = '<textInput name="ti"/><p>$ti</p>';
    /** `doenetML` with `hello` typed into `ti` and not entered, saved and
     * loaded again; with `leave`, compared with the document after `ti` is
     * left (`enterEdits`), else with the document as it was. */
    async function reloaded(leave: boolean): Promise<string[]> {
        const made = await headlessFactory("cells");
        const core = await made.create({ doenetML });
        const ti = await core.resolvePath("ti");
        if (ti.status !== "resolved") throw Error("ti does not resolve");
        await core.dispatchAction({
            componentIdx: ti.component.componentIdx,
            actionName: "updateImmediateValue",
            args: { text: "hello" },
        });
        const savedState = await core.serializeState();
        const left = leave ? await enterEdits(core, [{ name: "ti" }]) : [];
        const before = await core.getFlatDast();
        const expected = leave ? await core.serializeState() : savedState;
        await core.terminate();
        const again = await made.create({ doenetML, savedState });
        try {
            return [
                ...left,
                ...(await roundTrip(again, before, expected, "at")),
            ];
        } finally {
            await again.terminate();
        }
    }
    it("enters the edit, so it differs from the document as it was", async () => {
        expect((await reloaded(false)).join("\n")).toMatch(
            /^at: .*"hello".*\nat: it saves /,
        );
    });
    it("is the document after the input is left", async () => {
        expect(await reloaded(true)).toEqual([]);
    });
    it("leaves a case that ends with the edit passing, its claims checked", async () => {
        const edited = (shows: string) =>
            failures(
                {
                    doenetML,
                    expect: {},
                    steps: [
                        {
                            do: "editText",
                            name: "ti",
                            value: "hello",
                            expect: { shows },
                        },
                    ],
                },
                "cells",
            );
        expect(await edited("[hello]")).eq("");
        expect(await edited("[hello] hello")).toMatch(
            /^after step 1 \(editText\): shows /,
        );
    });
});

describe("the save and reload round trip, on elements a reload numbers anew", () => {
    const element = (name: string, props: object, children: unknown[]) => ({
        type: "element",
        name,
        attributes: {},
        children,
        data: { props },
    });
    /** A section titled `text`, its title's element with the id `id`, which
     * no core sends among the section's children. */
    const section = (id: number, text: string, title: number | null = id) => ({
        children: [{ id: 0 }],
        elements: {
            0: element("division", { title }, ["x"]),
            [id]: element("title", {}, [text]),
        },
    });
    const trip = (before: unknown, after: unknown) =>
        roundTrip(
            {
                getFlatDast: async () => after,
                serializeState: async () => ({}),
            } as any,
            before as any,
            {},
            "at",
        );
    it("compares a title by what it holds, not by its id", async () => {
        expect(await trip(section(5, "A"), section(7, "A"))).toEqual([]);
        expect(await trip(section(5, "A"), section(5, "B"))).toHaveLength(1);
        expect(await trip(section(5, "A"), section(5, "A", null))).toHaveLength(
            1,
        );
    });
});

for (const core of ["js", "cells"] as CoreName[]) {
    describe(`an open or a close step a reader can't make, on the ${core} core`, () => {
        it("fails on a division that isn't collapsible", async () => {
            const got = await failures(
                {
                    doenetML: '<section name="s"><p>x</p></section>',
                    expect: {},
                    steps: [{ do: "open", name: "s", expect: {} }],
                },
                core,
            );
            expect(got).toMatch(
                /a division that isn't collapsible has no heading to click/,
            );
        });
        it("fails on what is open already, as a click would close it", async () => {
            const got = await failures(
                {
                    doenetML:
                        '<section name="s" collapsible><p>x</p></section>',
                    expect: {},
                    steps: [{ do: "open", name: "s", expect: {} }],
                },
                core,
            );
            expect(got).toMatch(/can't open "s": it is open already/);
        });
        it("fails on what is closed already, as a click would open it", async () => {
            const got = await failures(
                {
                    doenetML: '<hint name="h"><p>y</p></hint>',
                    expect: {},
                    steps: [{ do: "close", name: "h", expect: {} }],
                },
                core,
            );
            expect(got).toMatch(/can't close "h": it is closed already/);
        });
        it("fails on what isn't drawn", async () => {
            const got = await failures(
                {
                    doenetML:
                        '<section hide><solution name="sol"><p>x</p></solution></section>',
                    expect: {},
                    steps: [{ do: "open", name: "sol", expect: {} }],
                },
                core,
            );
            expect(got).toMatch(/can't open "sol": it isn't drawn/);
        });
        it("fails closing a solution that can't be closed", async () => {
            const got = await failures(
                {
                    doenetML: '<solution name="sol"><p>x</p></solution>',
                    flags: { solutionDisplayMode: "displayed" },
                    expect: {},
                    steps: [{ do: "close", name: "sol", expect: {} }],
                },
                core,
            );
            expect(got).toMatch(
                /can't close "sol": the solution can't be closed/,
            );
        });
    });
}

for (const core of ["js", "cells"] as CoreName[]) {
    describe(`renders a function's curve (${core})`, () => {
        it("passes a true claim and fails a false one", async () => {
            const doc = '<graph><function name="f">x^2</function></graph>';
            expect(
                await failures(
                    {
                        doenetML: doc,
                        expect: {
                            renders: {
                                f: { kind: "curve", passesThrough: [[2, 4]] },
                            },
                        },
                    },
                    core,
                ),
            ).toBe("");
            expect(
                await failures(
                    {
                        doenetML: doc,
                        expect: { renders: { f: { passesThrough: [[2, 5]] } } },
                    },
                    core,
                ),
            ).toMatch(/renders f: passesThrough: it is drawn at \(2, 4/);
        });
        it("finds no curve for a function that isn't drawn, though another with its formula is", async () => {
            const got = await failures(
                {
                    doenetML:
                        '<setup><function name="f">x^2</function></setup><graph><function name="g">x^2</function></graph>',
                    expect: { renders: { f: { kind: "curve" } } },
                },
                core,
            );
            expect(got).toMatch(/renders f: it is not drawn/);
        });
        it("finds a function's own curve though a reference draws it again in another graph", async () => {
            const got = await failures(
                {
                    doenetML:
                        '<graph><function name="f" domain="[0,2]">x^2</function></graph><graph>$f</graph>',
                    expect: {
                        renders: { f: { kind: "curve", extent: [0, 2] } },
                    },
                },
                core,
            );
            expect(got).toBe("");
        });
        it("gives the extent of a function whose domain is past the graph's edge as null", async () => {
            const claim = (extent: unknown) => ({
                doenetML:
                    '<graph xMin="-5" xMax="5"><function name="f" domain="[10,20]">x</function><function name="g" domain="[-20,-10]">2x</function></graph>',
                expect: {
                    renders: {
                        f: { extent, passesThrough: [[15, null]] },
                        g: { extent },
                    },
                },
            });
            expect(await failures(claim(null), core)).toBe("");
            expect(await failures(claim([10, null]), core)).toMatch(
                /renders f: extent is null, expected \[10,null\]/,
            );
        });
        it("reads no height at an end the domain leaves out, whatever kind of function it is", async () => {
            const got = await failures(
                {
                    doenetML: `
                        <setup><function name="k" domain="(0,2)">x+1</function></setup>
                        <graph>
                          <function name="f" domain="(0,2)">x+1</function>
                          <function name="g">$$k(x)</function>
                          <function name="h" domain="(0,2)" through="(0,1) (2,3)"/>
                          <piecewiseFunction name="p">$k</piecewiseFunction>
                          <clampFunction name="c" upperValue="9">$k</clampFunction>
                        </graph>`,
                    expect: {
                        renders: Object.fromEntries(
                            ["f", "g", "h", "p", "c"].map((name) => [
                                name,
                                {
                                    passesThrough: [
                                        [0, null],
                                        [1, 2],
                                        [2, null],
                                    ],
                                },
                            ]),
                        ),
                    },
                },
                core,
            );
            expect(got).toBe("");
        });
        it("finds no curve for a function in a graph that isn't drawn, though a reference or another tag draws its formula", async () => {
            for (const drawn of [
                "$f",
                "<group>$f</group>",
                '<function name="g">x^2</function>',
                "<function>x^2</function>",
            ]) {
                const got = await failures(
                    {
                        doenetML: `<setup><graph><function name="f">x^2</function></graph></setup><graph>${drawn}</graph>`,
                        expect: { renders: { f: { kind: "curve" } } },
                    },
                    core,
                );
                expect(got).toMatch(/renders f: it is not drawn/);
            }
        });
        it("describes each of two functions of one formula, an extend among them, in its own style", async () => {
            const claim = (fColor: string, gColor: string) => ({
                doenetML:
                    '<graph><function name="f" styleNumber="2">x^2</function><function name="g" extend="$f" styleNumber="3"/><group>$f</group><function extend="$f"/></graph>',
                expect: {
                    renders: {
                        f: { kind: "curve", style: { lineColor: fColor } },
                        g: { kind: "curve", style: { lineColor: gColor } },
                    },
                },
            });
            expect(await failures(claim("#d4042d", "#a6510c"), core)).toBe("");
            expect(await failures(claim("#a6510c", "#d4042d"), core)).toMatch(
                /renders f: style.lineColor is "#d4042d", expected "#a6510c"\nafter the load: renders g: style.lineColor is "#a6510c", expected "#d4042d"$/i,
            );
        });
        it("finds a function's curve after its formula changes to another function's", async () => {
            const got = await failures(
                {
                    doenetML:
                        '<mathInput name="m">1</mathInput><graph><function name="f" styleNumber="2">$m x</function><function name="g">2x</function></graph>',
                    expect: {
                        renders: { f: { passesThrough: [[1, 1]] } },
                    },
                    steps: [
                        {
                            do: "typeMath",
                            name: "m",
                            value: "2",
                            expect: {
                                renders: {
                                    f: {
                                        passesThrough: [[1, 2]],
                                        style: { lineColor: "#d4042d" },
                                    },
                                    g: { style: { lineColor: "#1f5dff" } },
                                },
                            },
                        },
                    ],
                },
                core,
            );
            expect(got).toBe("");
        });
        it("finds each function of a repeat's template by its own curve, though they have one formula and label", async () => {
            const got = await failures(
                {
                    doenetML:
                        '<graph><repeat name="r" for="1 2" valueName="v"><function name="f" styleNumber="$v">x^2</function></repeat></graph>',
                    expect: {
                        renders: {
                            "r[1].f": { kind: "curve" },
                            "r[2].f": { kind: "curve" },
                        },
                    },
                },
                core,
            );
            expect(got).toBe("");
        });
    });
}

// Where a function's curve is looked for by the link the JavaScript core
// records (`adapted_from`): forms that broke the runner's earlier lookup,
// which told curves apart by formula, label and where each is written.
const STYLE_COLOR: Record<number, string> = {
    1: "#1f5dff",
    2: "#d4042d",
    3: "#a6510c",
};
for (const core of ["js", "cells"] as CoreName[]) {
    describe(`renders an <odeSystem>'s solution (${core})`, () => {
        it("compares the points its curve is drawn through", async () => {
            const drawn = async (at: number) =>
                (
                    await runCase(
                        {
                            doenetML: `<odeSystem name="o" initialConditions="1"><rightHandSide>x</rightHandSide></odeSystem>
<graph xMin="-1" xMax="3"><function name="f" extend="$o.numericalSolution"/></graph>`,
                            expect: {
                                renders: { f: { passesThrough: [[1, at]] } },
                            },
                        },
                        core,
                    )
                ).join("\n");
            expect(await drawn(Math.E)).toBe("");
            expect(await drawn(3)).toMatch(
                /^after the load: renders f: passesThrough: /,
            );
        });
    });

    describe(`finds a function's curve by its own link (${core})`, () => {
        const drawn = (style: number) => ({
            kind: "curve",
            style: { lineColor: STYLE_COLOR[style] },
        });
        const notDrawn = (doenetML: string, name: string) =>
            failures(
                {
                    doenetML,
                    expect: { renders: { [name]: { kind: "curve" } } },
                },
                core,
            );
        const SECTIONS =
            '<section name="s1"><graph><function name="f" styleNumber="2">x^2</function></graph></section><section name="s2"><setup><graph><function name="f" styleNumber="3">x^2</function></graph></setup>';

        it("finds none for a function of the same name and formula in a setup graph, in another section", async () => {
            const doc = `${SECTIONS}</section>`;
            expect(await notDrawn(doc, "s2.f")).toMatch(
                /renders s2\.f: it is not drawn/,
            );
            expect(
                await failures(
                    {
                        doenetML: doc,
                        expect: { renders: { "s1.f": drawn(2) } },
                    },
                    core,
                ),
            ).toBe("");
        });
        it("finds none for it though a reference draws it again", async () => {
            expect(
                await notDrawn(
                    `${SECTIONS}<graph>$f</graph></section>`,
                    "s2.f",
                ),
            ).toMatch(/renders s2\.f: it is not drawn/);
        });
        it("finds none for a setup function beside a repeat's template of its name, and the template's own", async () => {
            const doc =
                '<setup><graph><function name="f" styleNumber="2">x^2</function></graph></setup><graph><repeat name="r" for="1" valueName="v"><function name="f" styleNumber="3">x^2</function></repeat></graph>';
            expect(await notDrawn(doc, "f")).toMatch(
                /renders f: it is not drawn/,
            );
            expect(
                await failures(
                    {
                        doenetML: doc,
                        expect: { renders: { "r[1].f": drawn(3) } },
                    },
                    core,
                ),
            ).toBe("");
        });
        it("finds none for a function in a setup graph that a reference shows", async () => {
            expect(
                await notDrawn(
                    '<setup><graph name="G"><function name="f" styleNumber="2">x^2</function></graph></setup>$G',
                    "f",
                ),
            ).toMatch(/renders f: it is not drawn/);
        });
        it("finds a function's own curve in a graph a reference shows again", async () => {
            expect(
                await failures(
                    {
                        doenetML:
                            '<graph name="G"><function name="f" styleNumber="2">x^2</function></graph>$G',
                        expect: { renders: { f: drawn(2) } },
                    },
                    core,
                ),
            ).toBe("");
        });
        it("finds each of two functions of one name and formula, in two sections, in its own style", async () => {
            expect(
                await failures(
                    {
                        doenetML:
                            '<section name="s1"><graph><function name="f" styleNumber="2">x^2</function></graph></section><section name="s2"><graph><function name="f" styleNumber="3">x^2</function></graph></section>',
                        expect: {
                            renders: { "s1.f": drawn(2), "s2.f": drawn(3) },
                        },
                    },
                    core,
                ),
            ).toBe("");
        });
    });
}

// The cells core refuses `hide` on a `<function>` (an error, made without
// it), so this is the JavaScript core's alone.
describe("renders a hidden function's curve (js)", () => {
    it("finds no curve for a hidden function, though a drawn one has its formula", async () => {
        const got = await failures(
            {
                doenetML:
                    '<graph><function name="f" hide>x^2</function><function name="g">x^2</function></graph>',
                expect: {
                    renders: { f: { kind: "curve" }, g: { kind: "curve" } },
                },
            },
            "js",
        );
        expect(got).toMatch(/renders f: it is not drawn/);
        expect(got).not.toMatch(/renders g/);
    });
    it("follows a condition that hides it", async () => {
        const got = await failures(
            {
                doenetML:
                    '<booleanInput name="b"/><graph><function name="f" hide="not $b">x^2</function><function name="g">x^2</function></graph>',
                expect: { renders: { f: { kind: "curve" } } },
                steps: [
                    {
                        do: "setBoolean",
                        name: "b",
                        value: true,
                        expect: { renders: { f: { kind: "curve" } } },
                    },
                ],
            },
            "js",
        );
        expect(got).toMatch(/after the load: renders f: it is not drawn/);
        expect(got).not.toMatch(/after step 1/);
    });
});

describe("a typeCell step", () => {
    const step = (cell: string, value: string): Step =>
        ({ do: "typeCell", name: "s", cell, value, expect: {} }) as Step;

    it("finds a cell's row and column, both from 1, from its address", () => {
        expect(cellPlace("A1")).toEqual({ row: 1, col: 1 });
        expect(cellPlace("B3")).toEqual({ row: 3, col: 2 });
        expect(cellPlace("Z9")).toEqual({ row: 9, col: 26 });
        expect(cellPlace("AA12")).toEqual({ row: 12, col: 27 });
        expect(() => cellPlace("3B")).toThrow(/not a cell's address/);
    });

    it("sends the change a reader's edit makes, row and column from 0, null to clear", () => {
        for (const core of ["js", "cells"] as CoreName[]) {
            expect(
                stepActions(core, step("B3", "5") as any, 7, "spreadsheet"),
            ).toEqual([
                {
                    componentIdx: 7,
                    actionName: "onChange",
                    args: { changes: [[2, 1, null, "5"]] },
                },
            ]);
            expect(
                stepActions(core, step("A1", "") as any, 7, "spreadsheet"),
            ).toEqual([
                {
                    componentIdx: 7,
                    actionName: "onChange",
                    args: { changes: [[0, 0, null, null]] },
                },
            ]);
        }
    });

    it("types into a cell on the JavaScript core", async () => {
        const got = await failures(
            {
                doenetML:
                    '<spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell name="c">1</cell></spreadsheet><p>[$c.text]</p>',
                expect: { shows: "[1]" },
                steps: [step("A1", "4"), step("A1", "")].map((st, i) => ({
                    ...st,
                    expect: { shows: i === 0 ? "[4]" : "[]" },
                })) as Step[],
            },
            "js",
        );
        expect(got).toBe("");
    });

    it("refuses a cell outside the grid drawn, or in a hidden row or column", async () => {
        const run = (cell: string) =>
            failures(
                {
                    doenetML:
                        '<spreadsheet name="s" minNumRows="2" minNumColumns="2" hiddenColumns="2"/>',
                    expect: {},
                    steps: [step(cell, "h")],
                },
                "js",
            );
        expect(await run("E9")).toMatch(
            /can't type into E9 of "s": the cell isn't drawn/,
        );
        expect(await run("B1")).toMatch(
            /can't type into B1 of "s": the cell isn't drawn/,
        );
        expect(await run("A2")).toBe("");
    });

    it("refuses what isn't a spreadsheet, and sends an edit to a fixed cell, which the core refuses", async () => {
        const run = (doenetML: string, steps: Step[]) =>
            failures({ doenetML, expect: {}, steps }, "js");
        expect(await run('<p name="s">x</p>', [step("A1", "4")])).toMatch(
            /can't type into a cell of "s": a <p> is not a spreadsheet/,
        );
        expect(
            await run(
                '<spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell name="c" fixed>a</cell></spreadsheet><p>[$c.text]</p>',
                [{ ...step("A1", "4"), expect: { shows: "[a]" } } as Step],
            ),
        ).toBe("");
    });
});

describe("an error that is the core's own fault", () => {
    it("fails a case that expects an error at its place", async () => {
        const made = await headlessFactory("cells");
        const create = made.create.bind(made);
        let code = "";
        const spy = vi
            .spyOn(made, "create")
            .mockImplementation(async (options) => {
                const core = await create(options);
                const read = core.getDiagnostics.bind(core);
                core.getDiagnostics = async () =>
                    (await read()).map((d) => ({ ...d, code }));
                return core;
            });
        try {
            const c: RunnableCase = {
                doenetML: "<foo />",
                expect: { diagnostics: [{ level: "error", marks: "<foo />" }] },
            };
            code = "doenet-e0001";
            expect(await failures(c, "cells")).toBe("");
            code = CORE_FAULT;
            expect(await failures(c, "cells")).toContain(
                `unexpected error ${CORE_FAULT} at "<foo />"`,
            );
        } finally {
            spy.mockRestore();
        }
    });
});
