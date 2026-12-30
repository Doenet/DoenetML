/**
 * Steps into the boxes of a matrix input and a fraction input, and presses of
 * a matrix input's size controls (`./inputBoxes.ts`), on both cores: each
 * reaches the box named, and one a reader can't take fails, saying why.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessCore } from "@doenet/utils";
import { CORES, headlessFactory, type CoreName } from "../utils/headless-cores";
import { boxProblem } from "./inputBoxes";
import { Edits, enterEdits, runCase, takeStep } from "./runCase";
import { caseProblems } from "./specCases";

async function load(core: CoreName, doenetML: string): Promise<HeadlessCore> {
    return (await headlessFactory(core)).create({ doenetML } as any);
}
/** The failure of `step`, `""` when it is taken. */
async function failure(made: HeadlessCore, core: CoreName, step: any) {
    try {
        await takeStep(made, core, { ...step, expect: {} });
        return "";
    } catch (e) {
        return (e as Error).message;
    }
}

describe("Steps into the boxes of an input", () => {
    for (const core of CORES) {
        describe(core, () => {
            it("types into the box named, enters it or not, and resizes", async () => {
                const type = (box: unknown, value: string, text: string) => ({
                    do: "typeMath",
                    name: "mi",
                    box,
                    value,
                    expect: { references: [{ ref: "$mi.text", value: text }] },
                });
                expect(
                    await runCase(
                        {
                            doenetML: `<matrixInput name="mi" numRows="2" numColumns="2"><label>L</label></matrixInput><fractionInput name="fi"/>`,
                            expect: {},
                            steps: [
                                type([1, 2], "b", "[[＿, b], [＿, ＿]]"),
                                type([2, 1], "c", "[[＿, b], [c, ＿]]"),
                                {
                                    do: "addColumn",
                                    name: "mi",
                                    expect: {
                                        references: [
                                            { ref: "$mi.numColumns", value: 3 },
                                        ],
                                    },
                                },
                                type([2, 3], "f", "[[＿, b, ＿], [c, ＿, f]]"),
                                {
                                    do: "removeRow",
                                    name: "mi",
                                    expect: {
                                        references: [
                                            {
                                                ref: "$mi.text",
                                                value: "[[＿, b, ＿]]",
                                            },
                                        ],
                                    },
                                },
                                {
                                    do: "typeMath",
                                    name: "fi",
                                    box: "denominator",
                                    value: "3",
                                    expect: {
                                        references: [
                                            {
                                                ref: "$fi.denominator",
                                                value: 3,
                                            },
                                        ],
                                    },
                                },
                            ],
                        } as any,
                        core,
                    ),
                ).toEqual([]);
            }, 60000);

            it("types into a box without entering it, and leaves it", async () => {
                const made = await load(core, `<fractionInput name="fi"/>`);
                const read = async (properties: string[]) => {
                    const fi = (await made.resolvePath("fi")) as any;
                    return made.readProperties(
                        fi.component.componentIdx,
                        properties,
                    );
                };
                const [name, box] = ["fi", "numerator"] as const;
                expect(
                    await failure(made, core, {
                        do: "editMath",
                        name,
                        box,
                        value: "2",
                    }),
                ).toBe("");
                expect(await read(["valueChanged"])).toEqual({
                    valueChanged: false,
                });
                expect(await enterEdits(made, [{ name, box }])).toEqual([]);
                expect(await read(["valueChanged"])).toEqual({
                    valueChanged: true,
                });
                await made.terminate();
            });

            it("leaves the box an edit is in, at the round trip a case ends with", async () => {
                // What the reload keeps of the edit is the core's (#5820).
                const found = await runCase(
                    {
                        doenetML: `<fractionInput name="fi"/>`,
                        expect: {},
                        steps: [
                            {
                                do: "editMath",
                                name: "fi",
                                box: "denominator",
                                value: "3",
                                expect: {},
                            },
                        ],
                    } as any,
                    core,
                );
                expect(found.filter((f) => f.includes("leaving"))).toEqual([]);
            });

            it("types into the box of an answer's own input", async () => {
                const made = await load(
                    core,
                    `<answer name="a"><fractionInput/><award><math>1/2</math></award></answer>`,
                );
                for (const [box, value] of [
                    ["numerator", "1"],
                    ["denominator", "2"],
                ]) {
                    expect(
                        await failure(made, core, {
                            do: "typeMath",
                            name: "a",
                            box,
                            value,
                        }),
                    ).toBe("");
                }
                await made.terminate();
            });

            it("fails where a reader finds no such box, or can't press the control", async () => {
                const made = await load(
                    core,
                    `<matrixInput name="mi" numRows="2"/><fractionInput name="fi"/><mathInput name="x"/><matrixInput name="none" showSizeControls="false"/><matrixInput name="off" disabled/><matrixInput name="hid" hide/><matrixInput name="zero" numRows="0"/><graph><matrixInput name="mg"/><fractionInput name="fg"/></graph>`,
                );
                const messages: [any, string][] = [
                    [
                        { do: "typeMath", name: "mi", box: [3, 1] },
                        `"mi" has no box [3,1]: it is 2 by 1`,
                    ],
                    [
                        { do: "typeMath", name: "mi", box: [1, 2] },
                        `"mi" has no box [1,2]: it is 2 by 1`,
                    ],
                    [
                        { do: "typeMath", name: "mi", box: "numerator" },
                        `"mi" is a <matrixInput>, which has no box "numerator": a <fractionInput> has`,
                    ],
                    [
                        { do: "editMath", name: "x", box: [1, 1] },
                        `"x" is a <mathInput>, which has no box [1,1]: a <matrixInput> has`,
                    ],
                    [
                        { do: "typeMath", name: "hid", box: [1, 1] },
                        `can't type into "hid": it isn't drawn`,
                    ],
                    [
                        { do: "typeMath", name: "mg", box: [1, 1] },
                        `can't type into "mg": it isn't drawn`,
                    ],
                    [
                        { do: "editMath", name: "fg", box: "numerator" },
                        `can't type into "fg": it isn't drawn`,
                    ],
                    [
                        { do: "addRow", name: "mg" },
                        `can't resize "mg": it isn't drawn`,
                    ],
                    [
                        { do: "addRow", name: "hid" },
                        `can't resize "hid": it isn't drawn`,
                    ],
                    [
                        { do: "typeMath", name: "zero", box: [1, 1] },
                        `"zero" has no box [1,1]: it is 0 by 1`,
                    ],
                    [
                        { do: "removeRow", name: "zero" },
                        `"zero" has 0 rows: a reader can't remove one`,
                    ],
                    [{ do: "addRow", name: "zero" }, ""],
                    [
                        { do: "typeMath", name: "mi" },
                        `"mi" is a <matrixInput>: a step that types into it needs a box`,
                    ],
                    [
                        { do: "removeColumn", name: "mi" },
                        `"mi" has 1 column: a reader can't remove one`,
                    ],
                    [
                        { do: "addRow", name: "none" },
                        `"none" is drawn with no size controls`,
                    ],
                    [
                        { do: "addRow", name: "off" },
                        `the size controls of "off" are disabled`,
                    ],
                    [
                        { do: "addRow", name: "fi" },
                        `can't resize "fi": a <fractionInput> has no size controls`,
                    ],
                ];
                for (const [step, message] of messages) {
                    expect(
                        await failure(made, core, { value: "1", ...step }),
                    ).toBe(message);
                }
                await made.terminate();
            });

            it("doesn't take an input in a description for a box", async () => {
                expect(
                    await runCase(
                        {
                            doenetML: `<matrixInput name="mi"><label>M</label><description>see <mathInput name="x"/></description></matrixInput>`,
                            expect: {
                                renders: {
                                    mi: {
                                        boxesNamed: true,
                                        boxCorrectness: ["none"],
                                    },
                                },
                            },
                        } as any,
                        core,
                    ),
                ).toEqual([]);
            });

            it("reads what each box shows, and its least width", async () => {
                expect(
                    await runCase(
                        {
                            doenetML: `<matrixInput name="mi" numColumns="2" minComponentWidth="30"/><matrixInput name="none" showSizeControls="false" minComponentWidth="-5"/><answer name="a"><fractionInput name="fi" prefillNumerator="1" prefillDenominator="2"/><award><math>1/2</math></award></answer>`,
                            expect: {
                                renders: {
                                    mi: {
                                        boxWidths: ["30px", "30px"],
                                        sizeControls: true,
                                        boxCorrectness: ["none", "none"],
                                    },
                                    fi: { boxCorrectness: ["none", "none"] },
                                    // None is drawn narrower than 0.
                                    none: {
                                        sizeControls: false,
                                        boxWidths: ["0px"],
                                    },
                                },
                            },
                            steps: [
                                {
                                    do: "submit",
                                    name: "a",
                                    expect: {
                                        renders: {
                                            fi: {
                                                boxCorrectness: [
                                                    "correct",
                                                    "correct",
                                                ],
                                            },
                                        },
                                    },
                                },
                            ],
                        } as any,
                        core,
                    ),
                ).toEqual([]);
            });
        });
    }

    it("keeps the edits of an input's boxes apart", () => {
        const edits = new Edits();
        edits.add("mi", [1, 1]);
        edits.add("mi", [1, 2]);
        edits.add("mi", [1, 2]);
        edits.add("x");
        edits.delete("mi", [1, 1]);
        edits.delete("mi");
        expect([...edits]).toEqual([
            { name: "mi", box: [1, 2] },
            { name: "x" },
        ]);
    });

    it("refuses a box of the wrong form, or on another step", () => {
        for (const box of [[1, 2], "numerator", "denominator"]) {
            expect(boxProblem(box)).toBeNull();
        }
        for (const box of [[0, 1], [1], [1.5, 1], "top", 3, null]) {
            expect(boxProblem(box)).toMatch(/^box is not/);
        }
        expect(
            caseProblems({
                name: "n",
                doenetML: "<p/>",
                expect: { shows: "" },
                steps: [
                    {
                        do: "click",
                        name: "a",
                        box: [1, 1],
                        expect: { shows: "" },
                    },
                ],
            }),
        ).toEqual([
            "step 1 (click): only a typeMath or an editMath step has a box",
        ]);
        expect(
            caseProblems({
                name: "n",
                doenetML: "<p/>",
                expect: { shows: "" },
                steps: [
                    {
                        do: "typeMath",
                        name: "a",
                        value: "1",
                        box: [0, 1],
                        expect: { shows: "" },
                    },
                ],
            }),
        ).toEqual([
            expect.stringContaining(
                "step 1 (typeMath): box is not [row, column]",
            ),
        ]);
    });
});
