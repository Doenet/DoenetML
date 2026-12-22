import { describe, expect, it, vi } from "vitest";
import me from "math-expressions";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Leftovers of the deforming drag and the shapes that keep their shape
 * (Doenet/DoenetML#2800): the first write wins across a drag's separate
 * update instructions (INTERACTION-2.4), a `<rectangle>` keeps its shape when
 * it is `rigid` or has `preserveSimilarity`, a drag that changes how many
 * vertices a `rigid` polygon has doesn't throw, a shape of one vertex is
 * moved by its vertex, a disagreement through a math that reads a point is
 * seen, and two `NaN`s written to one place agree (INTERACTION-1.4, DIAGNOSTICS-2.5).
 */
describe("Leftovers of the deforming drag @group3", async () => {
    /** Load `doenetML` and run `actionName` on `o` with `args`. */
    async function dragged(
        doenetML: string,
        actionName: string,
        args: Record<string, any>,
    ) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const o = await resolvePathToNodeIdx("o");
        await core.requestAction({ componentIdx: o, actionName, args });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        return { sv, o: stateVariables[o].stateValues };
    }

    /** Numbers of `points`, each rounded to 10 places. */
    function rounded(points: number[][]) {
        return points.map((p) => p.map((v) => Math.round(v * 1e10) / 1e10));
    }

    describe("the first write wins across a drag's separate instructions", () => {
        it(
            "a whole ray whose endpoint and through point read one value takes the endpoint's write (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                for (const transient of [false, true]) {
                    const { sv, o } = await dragged(
                        `<math name="x">1</math><graph><ray name="o" endpoint="($x, 1)" through="(2$x, 3)"/></graph>`,
                        "moveRay",
                        {
                            endpointcoords: [3, 1],
                            throughcoords: [4, 3],
                            transient,
                        },
                    );
                    // the endpoint's write, x = 3; the through point's
                    // would be 2
                    expect((await sv("x")).value.tree).eq(3);
                    expect(o.numericalEndpoint).eqls([3, 1]);
                    expect(o.numericalThroughpoint).eqls([6, 3]);
                }
            },
        );

        it(
            "a whole vector given by its tail and displacement takes the tail's write (INTERACTION-1.4)",
            { tags: principle("INTERACTION-1.4") },
            async () => {
                for (const transient of [false, true]) {
                    const { sv, o } = await dragged(
                        `<math name="x">1</math><graph><vector name="o" tail="($x, 1)" displacement="($x, 2)"/></graph>`,
                        "moveVector",
                        { tailcoords: [3, 1], headcoords: [4, 3], transient },
                    );
                    // the tail's write, x = 3; the displacement's would
                    // leave it where it was
                    expect((await sv("x")).value.tree).eq(3);
                    expect(
                        [o.tail, o.head].map((p: any[]) =>
                            p.map((v) => v.evaluate_to_constant()),
                        ),
                    ).eqls([
                        [3, 1],
                        [6, 3],
                    ]);
                }
            },
        );

        it(
            "a whole vector given by its head and displacement, or ray by its through point and direction, takes the first point's write, its displacement or direction (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                for (const transient of [false, true]) {
                    // The tail's write is the displacement, the head's x
                    // minus the tail's, 3; the head's own write would give
                    // x = 6. The tail can't land where it was dragged: its
                    // x doesn't depend on `x`.
                    const vector = await dragged(
                        `<math name="x">1</math><graph><vector name="o" head="($x, 1)" displacement="($x, 2)"/></graph>`,
                        "moveVector",
                        { tailcoords: [3, 1], headcoords: [6, 3], transient },
                    );
                    expect((await vector.sv("x")).value.tree).eq(3);
                    expect(
                        [vector.o.tail, vector.o.head].map((p: any[]) =>
                            p.map((v) => v.evaluate_to_constant()),
                        ),
                    ).eqls([
                        [0, 1],
                        [3, 3],
                    ]);

                    // The endpoint's write is the direction, 2; the
                    // through point's would give x = 5.
                    const ray = await dragged(
                        `<math name="x">1</math><graph><ray name="o" through="($x, 0)" direction="($x, 1)"/></graph>`,
                        "moveRay",
                        {
                            endpointcoords: [3, 1],
                            throughcoords: [5, 2],
                            transient,
                        },
                    );
                    expect((await ray.sv("x")).value.tree).eq(2);
                    expect(ray.o.numericalEndpoint).eqls([0, 1]);
                    expect(ray.o.numericalThroughpoint).eqls([2, 2]);
                }
            },
        );

        it(
            "a circle whose center and through point read one value takes the center's write, with no follow-up shift (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                for (const transient of [false, true]) {
                    const { sv, o } = await dragged(
                        `<math name="x">1</math><graph><circle name="o" center="($x, 1)" through="(2$x, 3)"/></graph>`,
                        "moveCircle",
                        { center: [3, 1], transient },
                    );
                    // the center's write, x = 3: not the through point's
                    // (3/2 after the follow-up), nor the follow-up's shift
                    // of the center by how far the through point missed (5)
                    expect((await sv("x")).value.tree).eq(3);
                    expect(o.numericalCenter).eqls([3, 1]);
                    expect(o.numericalThroughPoints).eqls([[6, 3]]);
                }
            },
        );
    });

    describe("a rectangle that keeps its shape", () => {
        const rectangles = [
            `vertices="(0,0) (2,1)"`,
            `vertices="(0,0)" width="2" height="1"`,
            `center="(1, 0.5)" width="2" height="1"`,
        ];
        const before = [
            [0, 0],
            [2, 0],
            [2, 1],
            [0, 1],
        ];

        it(
            "a rigid rectangle's vertex drag translates it (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                for (const rectangle of rectangles) {
                    for (const transient of [false, true]) {
                        const { o } = await dragged(
                            `<graph><rectangle name="o" ${rectangle} rigid/></graph>`,
                            "movePolygon",
                            { pointCoords: { 2: [3, 1.5] }, transient },
                        );
                        // it can't turn and may not scale, so it moves as
                        // far as its vertex was dragged
                        expect(rounded(o.numericalVertices)).eqls([
                            [1, 0.5],
                            [3, 0.5],
                            [3, 1.5],
                            [1, 1.5],
                        ]);
                    }
                }
            },
        );

        it(
            "a preserveSimilarity rectangle's vertex drag scales it about its center (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                for (const rectangle of rectangles) {
                    for (const transient of [false, true]) {
                        const { o } = await dragged(
                            `<graph><rectangle name="o" ${rectangle} preserveSimilarity/></graph>`,
                            "movePolygon",
                            { pointCoords: { 0: [-1, -0.2] }, transient },
                        );
                        // the scale about (1, 0.5) that brings (0, 0) nearest
                        // (-1, -0.2): 1.88
                        expect(rounded(o.numericalVertices)).eqls([
                            [-0.88, -0.44],
                            [2.88, -0.44],
                            [2.88, 1.44],
                            [-0.88, 1.44],
                        ]);
                    }
                }
            },
        );

        it(
            "a rigid rectangle that may not translate stays when its vertex is dragged (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                for (const rectangle of rectangles) {
                    const { o } = await dragged(
                        `<graph><rectangle name="o" ${rectangle} rigid allowTranslation="false"/></graph>`,
                        "movePolygon",
                        { pointCoords: { 0: [-1, -0.2] } },
                    );
                    expect(rounded(o.numericalVertices)).eqls(before);
                }
            },
        );

        it(
            "a rigid rectangle whose writes disagree doesn't move, and one that isn't rigid deforms (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                for (const rigid of [true, false]) {
                    const { sv, o } = await dragged(
                        `<math name="x">1</math><graph><rectangle name="o" vertices="($x, 0) (2$x, 1)"${rigid ? " rigid" : ""}/></graph>`,
                        "movePolygon",
                        {
                            pointCoords: {
                                0: [3, 0],
                                1: [4, 0],
                                2: [4, 1],
                                3: [3, 1],
                            },
                        },
                    );
                    if (rigid) {
                        expect((await sv("x")).value.tree).eq(1);
                        expect(rounded(o.numericalVertices)).eqls([
                            [1, 0],
                            [2, 0],
                            [2, 1],
                            [1, 1],
                        ]);
                    } else {
                        // the first vertex's write, x = 3
                        expect((await sv("x")).value.tree).eq(3);
                        expect(rounded(o.numericalVertices)).eqls([
                            [3, 0],
                            [6, 0],
                            [6, 1],
                            [3, 1],
                        ]);
                    }
                }
            },
        );
    });

    it(
        "a drag that changes how many vertices a rigid polygon has doesn't throw, and is refused (DIAGNOSTICS-2.5, INTERACTION-1.4)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.5", "INTERACTION-1.4"),
                "internal",
            ],
        },
        async () => {
            const errors = vi.spyOn(console, "error");
            try {
                // x of the first vertex is how many points the repeat makes
                const { sv, o } = await dragged(
                    `<math name="n">2</math><graph><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v, 0)</point></repeatForSequence><polygon name="o" vertices="($n, 5) (0, 6) $r" rigid/></graph>`,
                    "movePolygon",
                    {
                        pointCoords: {
                            0: [3, 6],
                            1: [1, 7],
                            2: [2, 1],
                            3: [3, 1],
                        },
                    },
                );
                expect(errors).not.toHaveBeenCalled();
                expect((await sv("n")).value.tree).eq(2);
                expect(o.numericalVertices).eqls([
                    [2, 5],
                    [0, 6],
                    [1, 0],
                    [2, 0],
                ]);
            } finally {
                errors.mockRestore();
            }
        },
    );

    it(
        "a shape of one vertex that keeps its shape is moved by its vertex (INTERACTION-1.4)",
        { tags: [...principle("INTERACTION-1.4"), "internal"] },
        async () => {
            for (const [tag, actionName] of [
                ["polyline", "movePolyline"],
                ["polygon", "movePolygon"],
            ]) {
                for (const attributes of ["preserveSimilarity", "rigid"]) {
                    for (const transient of [false, true]) {
                        const { o } = await dragged(
                            `<graph><${tag} name="o" vertices="(1, 2)" ${attributes}/></graph>`,
                            actionName,
                            { pointCoords: { 0: [3, 4] }, transient },
                        );
                        expect(o.numericalVertices).eqls([[3, 4]]);
                    }
                }
                // one that may not translate stays
                const { o } = await dragged(
                    `<graph><${tag} name="o" vertices="(1, 2)" rigid allowTranslation="false"/></graph>`,
                    actionName,
                    { pointCoords: { 0: [3, 4] } },
                );
                expect(o.numericalVertices).eqls([[1, 2]]);
            }
        },
    );

    describe("a disagreement through a math that reads a point", () => {
        const setup = `<point name="P">(1, 5)</point><math name="m">$P</math>`;

        it(
            "a whole segment or polygon whose writes disagree through the math deforms, with no follow-up shift (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                for (const [object, actionName, args, points] of [
                    [
                        `<lineSegment name="o" endpoints="($P.x, 1) (2$m.x, 3)"/>`,
                        "moveLineSegment",
                        { point1coords: [3, 1], point2coords: [4, 3] },
                        "numericalEndpoints",
                    ],
                    [
                        `<polygon name="o" vertices="($P.x, 1) (2$m.x, 3) (5, 5)"/>`,
                        "movePolygon",
                        { pointCoords: { 0: [3, 1], 1: [4, 3], 2: [7, 5] } },
                        "numericalVertices",
                    ],
                ] as const) {
                    for (const transient of [false, true]) {
                        const { sv, o } = await dragged(
                            `${setup}<graph>${object}</graph>`,
                            actionName,
                            { ...args, transient },
                        );
                        // P's x is the first point's write, 3, and the
                        // second point is at (6, 3): not shifted on by how
                        // far it missed (to x = 5)
                        expect((await sv("P")).xs.map((v: any) => v.tree)).eqls(
                            [3, 5],
                        );
                        expect(o[points].slice(0, 2)).eqls([
                            [3, 1],
                            [6, 3],
                        ]);
                    }
                }
            },
        );

        it(
            "a disagreement through the math is seen when the math writes a fraction or a negative number (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                // The math writes `x` as a fraction (`["/", 3, 2]`)
                // or a negative number (`["-", 4]`), not a plain number.
                for (const [P, shift] of [
                    [[1, 5], 0.5],
                    [[-3, 2], -0.5],
                ] as [number[], number][]) {
                    const x = P[0] + shift;
                    const { sv, o } = await dragged(
                        `<point name="P">(${P[0]}, ${P[1]})</point><math name="m">$P</math><graph><polygon name="o" vertices="($P.x, 1) (2$m.x, 3) (5, 5)"/></graph>`,
                        "movePolygon",
                        {
                            pointCoords: {
                                0: [x, 1],
                                1: [2 * P[0] + shift, 3],
                                2: [5 + shift, 5],
                            },
                        },
                    );
                    // the first vertex's write, not shifted on by how far
                    // the second vertex missed
                    expect((await sv("P")).xs.map((v: any) => v.tree)).eqls([
                        x,
                        P[1],
                    ]);
                    expect(o.numericalVertices).eqls([
                        [x, 1],
                        [2 * x, 3],
                        [5 + shift, 5],
                    ]);
                }
            },
        );

        it(
            "a whole polygon whose writes through the math agree moves rigidly (INTERACTION-1.4)",
            { tags: [...principle("INTERACTION-1.4"), "internal"] },
            async () => {
                // The math's x is written as it is asked; its y is only
                // carried from before, so it doesn't disagree with `$P`'s.
                for (const transient of [false, true]) {
                    const { sv, o } = await dragged(
                        `${setup}<graph><polygon name="o" vertices="$P ($m.x+1, 3) (5, 5)"/></graph>`,
                        "movePolygon",
                        {
                            pointCoords: { 0: [3, 6], 1: [4, 4], 2: [7, 6] },
                            transient,
                        },
                    );
                    expect((await sv("P")).xs.map((v: any) => v.tree)).eqls([
                        3, 6,
                    ]);
                    expect(o.numericalVertices).eqls([
                        [3, 6],
                        [4, 4],
                        [7, 6],
                    ]);
                }
            },
        );
    });

    it(
        "two writes of NaN to one place agree (INTERACTION-1.4)",
        { tags: [...principle("INTERACTION-1.4"), "internal"] },
        async () => {
            const { core } = await createTestCore({
                doenetML: `<math name="x">1</math>`,
            });
            const writer = core.core!.essentialValueWriter as any;
            for (const [a, b, disagree] of [
                [NaN, NaN, false],
                [me.fromAst(NaN), me.fromAst(NaN), false],
                [
                    me.fromAst(["tuple", NaN, 1]),
                    me.fromAst(["tuple", NaN, 1]),
                    false,
                ],
                [NaN, 1, true],
                [Infinity, -Infinity, true],
                [Infinity, Infinity, false],
            ] as [any, any, boolean][]) {
                const newStateVariableValues = {};
                for (const [path, value] of [
                    [[1], a],
                    [[2], b],
                ] as [number[], any][]) {
                    writer._writePath = path;
                    writer._noteWrite({
                        newStateVariableValues,
                        place: "1|value",
                        value,
                    });
                }
                writer._writePath = [];
                expect(writer.writesDisagreeIn(newStateVariableValues)).eq(
                    disagree,
                );
            }
        },
    );
});
