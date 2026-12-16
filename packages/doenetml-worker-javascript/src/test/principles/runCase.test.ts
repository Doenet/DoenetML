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
import { runCase, type RunnableCase } from "./runCase";
import type { Expectation, Step } from "./specCases";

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

const credit = (value: number): Expectation => ({
    references: [{ ref: "$a.creditAchieved", value }],
});

for (const core of ["js", "cells"] as CoreName[]) {
    describe.skipIf(
        core === "cells" && process.env.DOENET_TEST_CORE === "rust",
    )(
        `The case runner catches what a case gets wrong, with steps (${core})`,
        () => {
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
