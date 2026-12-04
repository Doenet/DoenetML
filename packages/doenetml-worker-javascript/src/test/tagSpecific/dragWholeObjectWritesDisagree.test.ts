import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A whole object whose points read one value in different ways, dragged:
 * the writes of one drag disagree about the value. The first write wins
 * (D65 decision 2). The object moves rigidly when it can; otherwise it takes
 * what the writes give and deforms, with no follow-up moving the rest by how
 * far one point missed. `rigid` on a polyline or polygon enforces rigidity:
 * a drag that can't be rigid leaves it as it was (INT-4, #2781 decision 5).
 */
describe("A whole object whose writes disagree, dragged @group3", async () => {
    type Drag = {
        actionName: string;
        args: Record<string, any>;
        /** The state variable holding the object's points. */
        points: string;
    };

    const segment: Drag = {
        actionName: "moveLineSegment",
        args: { point1coords: [3, 1], point2coords: [4, 3] },
        points: "numericalEndpoints",
    };
    const vector: Drag = {
        actionName: "moveVector",
        args: { tailcoords: [3, 1], headcoords: [4, 3] },
        points: "numericalEndpointsAsArrays",
    };
    const shape = (actionName: string): Drag => ({
        actionName,
        args: { pointCoords: { 0: [3, 1], 1: [4, 3], 2: [7, 5] } },
        points: "numericalVertices",
    });

    /**
     * Load `doenetML`, drag `o` by (2, 0) from points (1, 1), (2, 3) and,
     * for a shape, (5, 5), and return `x` and the points.
     */
    async function dragged(doenetML: string, drag: Drag, transient: boolean) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const o = await resolvePathToNodeIdx("o");
        await core.requestAction({
            componentIdx: o,
            actionName: drag.actionName,
            args: { ...drag.args, transient },
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const x =
            stateVariables[await resolvePathToNodeIdx("x")].stateValues.value
                .tree;
        let points: number[][];
        if (drag.points === "numericalEndpointsAsArrays") {
            const { tail, head } = stateVariables[o].stateValues;
            points = [tail, head].map((p: any[]) =>
                p.map((v) => v.evaluate_to_constant()),
            );
        } else {
            points = stateVariables[o].stateValues[drag.points];
        }
        return { x, points };
    }

    const disagree: [string, string, Drag][] = [
        [
            "a line segment",
            `<lineSegment name="o" endpoints="($x, 1) (2$x, 3)"/>`,
            segment,
        ],
        [
            "a vector",
            `<vector name="o" tail="($x, 1)" head="(2$x, 3)"/>`,
            vector,
        ],
        [
            "a polyline",
            `<polyline name="o" vertices="($x, 1) (2$x, 3) (5, 5)"/>`,
            shape("movePolyline"),
        ],
        [
            "a polygon",
            `<polygon name="o" vertices="($x, 1) (2$x, 3) (5, 5)"/>`,
            shape("movePolygon"),
        ],
        [
            "a triangle",
            `<triangle name="o" vertices="($x, 1) (2$x, 3) (5, 5)"/>`,
            shape("movePolygon"),
        ],
    ];

    for (const [name, object, drag] of disagree) {
        it(`${name} deforms as the writes land, with no follow-up shift`, async () => {
            for (const transient of [true, false]) {
                const { x, points } = await dragged(
                    `<math name="x">1</math><graph>${object}</graph>`,
                    drag,
                    transient,
                );
                // the first point's write wins: x = 3, so the second point
                // is at (6, 3), not where it was dragged
                expect(x).eq(3);
                expect(points.slice(0, 2)).eqls([
                    [3, 1],
                    [6, 3],
                ]);
                if (points.length > 2) {
                    expect(points[2]).eqls([7, 5]);
                }
            }
        });
    }

    for (const tag of ["polyline", "polygon", "triangle"]) {
        const actionName = tag === "polyline" ? "movePolyline" : "movePolygon";

        it(`a rigid ${tag} whose writes disagree doesn't move`, async () => {
            for (const transient of [true, false]) {
                const { x, points } = await dragged(
                    `<math name="x">1</math><graph><${tag} name="o" vertices="($x, 1) (2$x, 3) (5, 5)" rigid/></graph>`,
                    shape(actionName),
                    transient,
                );
                expect(x).eq(1);
                expect(points).eqls([
                    [1, 1],
                    [2, 3],
                    [5, 5],
                ]);
            }
        });

        for (const rigid of ["", " rigid"]) {
            it(`a${rigid} ${tag} whose points agree moves rigidly`, async () => {
                for (const transient of [true, false]) {
                    const { x, points } = await dragged(
                        `<math name="x">1</math><graph><${tag} name="o" vertices="($x, 1) ($x+1, 3) (5, 5)"${rigid}/></graph>`,
                        shape(actionName),
                        transient,
                    );
                    expect(x).eq(3);
                    expect(points).eqls([
                        [3, 1],
                        [4, 3],
                        [7, 5],
                    ]);
                }
            });

            it(`a${rigid} ${tag} whose writes disagree moves rigidly when it can`, async () => {
                // The first vertex asks a to be 3 and 2, and gets 3: it
                // lands at (3, 3), one above where it was dragged. The others
                // move along with it, so the whole moves by (2, 2).
                for (const transient of [true, false]) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `<math name="a">1</math><graph><${tag} name="o" vertices="($a, $a) (4, 1) (5, 5)"${rigid}/></graph>`,
                        },
                    );
                    await core.requestAction({
                        componentIdx: await resolvePathToNodeIdx("o"),
                        actionName,
                        args: {
                            pointCoords: { 0: [3, 2], 1: [6, 2], 2: [7, 6] },
                            transient,
                        },
                    });
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    expect(
                        stateVariables[await resolvePathToNodeIdx("a")]
                            .stateValues.value.tree,
                    ).eq(3);
                    expect(
                        stateVariables[await resolvePathToNodeIdx("o")]
                            .stateValues.numericalVertices,
                    ).eqls([
                        [3, 3],
                        [6, 3],
                        [7, 7],
                    ]);
                }
            });
        }
    }

    for (const tag of ["polyline", "polygon"]) {
        for (const rigid of ["", " rigid"]) {
            it(`a${rigid} ${tag} whose writes agree up to rounding moves rigidly with a constrained vertex`, async () => {
                // The vertices write x as (0.1 + d) and as (0.2 + d) - 0.1,
                // which differ in the last bits: one value, not a
                // disagreement. A snaps to the grid, so the follow-up moves
                // the rest by as much as A moved: 1 for d = 0.6, 0 for
                // d = 0.33. A tuple's entry is written the same way, and
                // `$P.x` writes the whole of `P` with its old entry first.
                for (const [setup, authored] of [
                    [`<math name="x">0.1</math>`, `($x, 1) ($x+0.1, 3) $A`],
                    [`<math name="P">(0.1, 1)</math>`, `$P ($P.x+0.1, 3) $A`],
                ])
                    for (const [d, moved] of [
                        [0.6, 1],
                        [0.33, 0],
                    ]) {
                        for (const transient of [true, false]) {
                            const { core, resolvePathToNodeIdx } =
                                await createTestCore({
                                    doenetML: `${setup}<point name="A">(5, 5)<constrainToGrid/></point><graph><${tag} name="o" vertices="${authored}"${rigid}/></graph>`,
                                });
                            await core.requestAction({
                                componentIdx: await resolvePathToNodeIdx("o"),
                                actionName:
                                    tag === "polyline"
                                        ? "movePolyline"
                                        : "movePolygon",
                                args: {
                                    pointCoords: {
                                        0: [0.1 + d, 1],
                                        1: [0.2 + d, 3],
                                        2: [5 + d, 5],
                                    },
                                    transient,
                                },
                            });
                            const stateVariables =
                                await core.returnAllStateVariables(false, true);
                            const vertices: number[][] =
                                stateVariables[await resolvePathToNodeIdx("o")]
                                    .stateValues.numericalVertices;
                            [
                                [0.1 + moved, 1],
                                [0.2 + moved, 3],
                                [5 + moved, 5],
                            ].forEach((vertex, i) =>
                                vertex.forEach((v, j) =>
                                    expect(vertices[i][j]).toBeCloseTo(v, 10),
                                ),
                            );
                        }
                    }
            });

            it(`a${rigid} ${tag} whose writes agree close to zero moves rigidly with a constrained vertex`, async () => {
                // Dragged by -0.21, A snaps from 4.79 to 4.8, and the
                // follow-up moves the rest by 0.01, so x comes to 0, written
                // by the vertices as "7.2 * 10^(-16)" and "6.9 * 10^(-16)"
                // (LaTeX "… \cdot 10^{-16}" for a math written in LaTeX):
                // one value, not a disagreement.
                for (const [setup, authored] of [
                    [`<math name="x">0.2</math>`, `($x, 1) ($x+0.1, 3) $A`],
                    [
                        `<math name="x" format="latex">\\frac{1}{5}</math>`,
                        `($x, 1) ($x+0.1, 3) $A`,
                    ],
                    [`<math name="P">(0.2, 1)</math>`, `$P ($P.x+0.1, 3) $A`],
                ]) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `${setup}<point name="A">(5, 5)<constrainToGrid dx="0.1" dy="0.1"/></point><graph><${tag} name="o" vertices="${authored}"${rigid}/></graph>`,
                        },
                    );
                    await core.requestAction({
                        componentIdx: await resolvePathToNodeIdx("o"),
                        actionName:
                            tag === "polyline" ? "movePolyline" : "movePolygon",
                        args: {
                            pointCoords: {
                                0: [0.2 - 0.21, 1],
                                1: [0.30000000000000004 - 0.21, 3],
                                2: [5 - 0.21, 5],
                            },
                        },
                    });
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const vertices: number[][] =
                        stateVariables[await resolvePathToNodeIdx("o")]
                            .stateValues.numericalVertices;
                    [
                        [0, 1],
                        [0.1, 3],
                        [4.8, 5],
                    ].forEach((vertex, i) =>
                        vertex.forEach((v, j) =>
                            expect(vertices[i][j]).toBeCloseTo(v, 10),
                        ),
                    );
                }
            });
        }
    }

    it("a line segment whose points agree moves rigidly", async () => {
        for (const transient of [true, false]) {
            const { x, points } = await dragged(
                `<math name="x">1</math><graph><lineSegment name="o" endpoints="($x, 1) ($x+1, 3)"/></graph>`,
                segment,
                transient,
            );
            expect(x).eq(3);
            expect(points).eqls([
                [3, 1],
                [4, 3],
            ]);
        }
    });

    it("a line segment through a fixed point doesn't move (INT-4)", async () => {
        const { x, points } = await dragged(
            `<math name="x">1</math><point name="B" fixed>(2, 3)</point><graph><lineSegment name="o" endpoints="($x, 1) $B"/></graph>`,
            segment,
            false,
        );
        expect(x).eq(1);
        expect(points).eqls([
            [1, 1],
            [2, 3],
        ]);
    });
});
