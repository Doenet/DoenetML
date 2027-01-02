import { describe, expect, it } from "vitest";
import type { HeadlessFlatDastElement } from "@doenet/utils";
import { describe as describeDrawn, rendersDifferences } from "./graphics";
import { headlessFactory } from "../utils/headless-cores";
import { placeInGraph } from "./graphics";

/**
 * Self-tests of the descriptions of a slope field, a vector field and a
 * pegboard (`./fields.ts`).
 */

function element(name: string, props: object): HeadlessFlatDastElement {
    return {
        type: "element",
        name,
        attributes: {},
        children: [],
        data: { id: 1, props: props as any },
    };
}

const formula = (tree: unknown, numInputs = 2, more: object = {}) => ({
    functionType: "formula",
    formula: tree,
    variables: ["x", "y"].slice(0, numInputs),
    numInputs,
    domain: null,
    component: "0",
    ...more,
});
const field = (name: string, fDefinitions: unknown[], props: object = {}) =>
    describeDrawn(
        element(name, {
            dx: 1,
            dy: 2,
            xOffset: 0,
            yOffset: 0,
            markLength: 20,
            maxMarks: 2500,
            haveFunction: true,
            fDefinitions,
            ...props,
        }),
    );
const marks = (got: ReturnType<typeof field>, want: unknown) =>
    rendersDifferences({ marks: want }, got);

describe("the description of a field", () => {
    it("gives the lattice, however a core spells the offsets, and a mark's length", () => {
        for (const offsets of [
            { xOffset: 0.5, yOffset: -1 },
            {
                xOffset: undefined,
                yOffset: undefined,
                xoffset: 0.5,
                yoffset: -1,
            },
        ]) {
            const got = field("slopeField", [formula("y")], offsets);
            expect(got).toMatchObject({
                kind: "slopeField",
                dx: 1,
                dy: 2,
                xOffset: 0.5,
                yOffset: -1,
                markLength: 20,
                maxMarks: 2500,
            });
            expect(got).not.toHaveProperty("normalize");
        }
        expect(
            field("vectorField", [], { normalize: true, dx: NaN }),
        ).toMatchObject({ kind: "vectorField", normalize: true, dx: null });
    });

    it("draws a slope at each point of the lattice, by the inputs' order", () => {
        const got = field("slopeField", [formula(["+", "y", ["-", "x"]])]);
        expect(
            marks(got, [
                [3, 2, -1],
                [0, 4, 4],
            ]),
        ).eqls([]);
        expect(
            marks(got, [
                [3, 2, 5],
                [3, 2, null],
                [3, 2, [3, 2]],
            ]),
        ).eqls([
            "marks: at (3, 2) it draws -1, expected 5",
            "marks: at (3, 2) it draws -1, expected none",
            "marks: at (3, 2) it draws -1, expected [3,2]",
        ]);
    });

    it("draws an upright mark where the slope is infinite, as the renderers do, and none at 0/0", () => {
        const got = field("slopeField", [formula(["/", "y", "x"])]);
        expect(
            marks(got, [
                [0, 2, "upright"],
                [0, -2, "upright"],
                [0, 0, null],
            ]),
        ).eqls([]);
        expect(
            marks(got, [
                [0, 2, null],
                [1, 2, "upright"],
            ]),
        ).eqls([
            "marks: at (0, 2) it draws an upright mark, expected none",
            "marks: at (1, 2) it draws 2, expected an upright mark",
        ]);
        expect(marks(got, [[1, 2, "vertical"]])).eqls([
            "marks is not a list of marks [x, y, mark]",
        ]);
        // No arrow of a vector field is an upright mark, not even one straight up.
        const arrows = field("vectorField", [
            formula(["/", 0, "x"]),
            formula("y"),
        ]);
        expect(
            marks(arrows, [
                [1, 2, "upright"],
                [0, 2, "upright"],
            ]),
        ).eqls([
            "marks: at (1, 2) it draws [0,2], expected an upright mark",
            "marks: at (0, 2) it draws none, expected an upright mark",
        ]);
    });

    it("has no mark to check off its lattice, and none where the lattice has no step", () => {
        const got = field("slopeField", [formula("y")]);
        expect(marks(got, [[0.5, 2, 2]])).eqls([
            "marks: at (0.5, 2): it isn't a point of its lattice",
        ]);
        expect(marks(got, [[0, 1, null]])).eqls([
            "marks: at (0, 1): it isn't a point of its lattice",
        ]);
        for (const dx of [0, NaN]) {
            expect(
                marks(field("slopeField", [formula("y")], { dx }), [
                    [0, 0, null],
                ]),
            ).eqls([]);
        }
    });

    it("ignores the second coordinate for a function of one input, and draws none outside its domain", () => {
        const got = field("slopeField", [
            formula(["/", "x", 2], 1, {
                domain: [
                    ["interval", ["tuple", -2, 2], ["tuple", false, false]],
                ],
            }),
        ]);
        expect(
            marks(got, [
                [1, 4, 0.5],
                [2, 4, null],
                [3, 4, null],
            ]),
        ).eqls([]);
    });

    it("draws a vector from its two outputs, none for one of no length", () => {
        const F = ["tuple", "y", ["-", "x"]];
        const got = field("vectorField", [
            formula(F),
            formula(F, 2, { component: "1" }),
        ]);
        expect(
            marks(got, [
                [3, 2, [2, -3]],
                [0, 0, null],
            ]),
        ).eqls([]);
        expect(marks(got, [[3, 2, [2, 3]]])).eqls([
            "marks: at (3, 2) it draws [2,-3], expected [2,3]",
        ]);
    });

    it("draws nothing with no function, one it can't evaluate, a value that isn't a number, or marks of no length", () => {
        for (const got of [
            field("slopeField", [{}], { haveFunction: false }),
            field("slopeField", [formula("y")], { haveFunction: false }),
            field("slopeField", [undefined]),
            field("slopeField", [formula(["*", "a", "x"])]),
            field("slopeField", [formula(["/", "y", "y"])]),
            field("vectorField", [formula("y")]),
            field("slopeField", [formula("x")], { markLength: 0 }),
            field("vectorField", [formula("x"), formula("x")], {
                markLength: NaN,
            }),
        ]) {
            expect(marks(got, [[1, 0, null]])).eqls([]);
        }
    });

    it("says a pegboard has a lattice and no marks", () => {
        const got = describeDrawn(
            element("pegboard", { dx: 1, dy: 2, xOffset: 0, yOffset: 0 }),
        );
        expect(got).eqls({
            kind: "pegboard",
            dx: 1,
            dy: 2,
            xOffset: 0,
            yOffset: 0,
        });
        expect(marks(got, [[0, 0, 1]])).eqls([
            "it is drawn as a pegboard, which has no marks",
        ]);
    });

    it.each(["js", "cells"] as const)(
        "reads what the %s core sends",
        async (name) => {
            const core = await (
                await headlessFactory(name)
            ).create({
                doenetML:
                    '<graph><slopeField name="s" dx="0.5">y - x</slopeField><vectorField name="v" normalize>(y,-x)</vectorField><pegboard name="p" dx="2"/></graph>',
            });
            try {
                const drawn = async (path: string) => {
                    const found = await core.resolvePath(path);
                    if (found.status !== "resolved") throw Error(path);
                    const place = placeInGraph(
                        await core.getFlatDast(),
                        found.component.componentIdx,
                    );
                    return describeDrawn(
                        place!.element,
                        () => "",
                        place!.graph,
                    );
                };
                expect(
                    rendersDifferences(
                        {
                            kind: "slopeField",
                            dx: 0.5,
                            marks: [[1.5, 3, 1.5]],
                        },
                        await drawn("s"),
                    ),
                ).eqls([]);
                expect(
                    rendersDifferences(
                        { normalize: true, marks: [[3, 5, [5, -3]]] },
                        await drawn("v"),
                    ),
                ).eqls([]);
                expect(
                    rendersDifferences({ dx: 2, dy: 1 }, await drawn("p")),
                ).eqls([]);
            } finally {
                await core.terminate();
            }
        },
    );
});
