import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A whole object whose points read one value in different ways, dragged:
 * the writes of one drag disagree about the value. The first write wins
 * (INTERACTION-2.4). The object moves rigidly when it can; otherwise it takes
 * what the writes give and deforms, with no follow-up moving the rest by how
 * far one point missed. `rigid` on a polyline or polygon enforces rigidity:
 * a drag that can't be rigid leaves it as it was (INTERACTION-1.4, #2781 decision 5).
 */
describe(
    "A whole object whose writes disagree, dragged @group3",
    { tags: principle("INTERACTION-1.4") },
    async () => {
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
        async function dragged(
            doenetML: string,
            drag: Drag,
            transient: boolean,
        ) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const o = await resolvePathToNodeIdx("o");
            await core.requestAction({
                componentIdx: o,
                actionName: drag.actionName,
                args: { ...drag.args, transient },
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const x =
                stateVariables[await resolvePathToNodeIdx("x")].stateValues
                    .value.tree;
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
            it(
                `${name} deforms as the writes land, with no follow-up shift`,
                // A vector's displacement is read through a property; the
                // other shapes' points through `numericalVertices` or
                // `numericalEndpoints`, which are not properties.
                { tags: name === "a vector" ? [] : ["internal"] },
                async () => {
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
                },
            );
        }

        for (const tag of ["polyline", "polygon", "triangle"]) {
            const actionName =
                tag === "polyline" ? "movePolyline" : "movePolygon";

            it(
                `a rigid ${tag} whose writes disagree doesn't move`,
                { tags: ["internal"] },
                async () => {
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
                },
            );

            for (const rigid of ["", " rigid"]) {
                it(
                    `a${rigid} ${tag} whose points agree moves rigidly`,
                    { tags: ["internal"] },
                    async () => {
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
                    },
                );

                it(
                    `a${rigid} ${tag} whose writes disagree moves rigidly when it can`,
                    { tags: ["internal"] },
                    async () => {
                        // The first vertex asks a to be 3 and 2, and gets 3: it
                        // lands at (3, 3), one above where it was dragged. The others
                        // move along with it, so the whole moves by (2, 2).
                        for (const transient of [true, false]) {
                            const { core, resolvePathToNodeIdx } =
                                await createTestCore({
                                    doenetML: `<math name="a">1</math><graph><${tag} name="o" vertices="($a, $a) (4, 1) (5, 5)"${rigid}/></graph>`,
                                });
                            await core.requestAction({
                                componentIdx: await resolvePathToNodeIdx("o"),
                                actionName,
                                args: {
                                    pointCoords: {
                                        0: [3, 2],
                                        1: [6, 2],
                                        2: [7, 6],
                                    },
                                    transient,
                                },
                            });
                            const stateVariables =
                                await core.returnAllStateVariables(false, true);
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
                    },
                );
            }
        }

        for (const tag of ["polyline", "polygon"]) {
            for (const rigid of ["", " rigid"]) {
                it(
                    `a${rigid} ${tag} whose writes agree up to rounding moves rigidly with a constrained vertex`,
                    { tags: ["internal"] },
                    async () => {
                        // The vertices write x as (0.1 + d) and as (0.2 + d) - 0.1,
                        // which differ in the last bits: one value, not a
                        // disagreement. A snaps to the grid, so the follow-up moves
                        // the rest by as much as A moved: 1 for d = 0.6, 0 for
                        // d = 0.33. A tuple's entry is written the same way, and
                        // `$P.x` writes the whole of `P` with its old entry first.
                        for (const [setup, authored] of [
                            [
                                `<math name="x">0.1</math>`,
                                `($x, 1) ($x+0.1, 3) $A`,
                            ],
                            [
                                `<math name="P">(0.1, 1)</math>`,
                                `$P ($P.x+0.1, 3) $A`,
                            ],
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
                                        componentIdx:
                                            await resolvePathToNodeIdx("o"),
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
                                        await core.returnAllStateVariables(
                                            false,
                                            true,
                                        );
                                    const vertices: number[][] =
                                        stateVariables[
                                            await resolvePathToNodeIdx("o")
                                        ].stateValues.numericalVertices;
                                    [
                                        [0.1 + moved, 1],
                                        [0.2 + moved, 3],
                                        [5 + moved, 5],
                                    ].forEach((vertex, i) =>
                                        vertex.forEach((v, j) =>
                                            expect(vertices[i][j]).toBeCloseTo(
                                                v,
                                                10,
                                            ),
                                        ),
                                    );
                                }
                            }
                    },
                );

                it(
                    `a${rigid} ${tag} whose writes agree close to zero moves rigidly with a constrained vertex`,
                    { tags: ["internal"] },
                    async () => {
                        // Dragged by -0.21, A snaps from 4.79 to 4.8, and the
                        // follow-up moves the rest by 0.01, so x comes to 0, written
                        // by the vertices as "7.2 * 10^(-16)" and "6.9 * 10^(-16)"
                        // (LaTeX "… \cdot 10^{-16}" for a math written in LaTeX):
                        // one value, not a disagreement.
                        for (const [setup, authored] of [
                            [
                                `<math name="x">0.2</math>`,
                                `($x, 1) ($x+0.1, 3) $A`,
                            ],
                            [
                                `<math name="x" format="latex">\\frac{1}{5}</math>`,
                                `($x, 1) ($x+0.1, 3) $A`,
                            ],
                            [
                                `<math name="P">(0.2, 1)</math>`,
                                `$P ($P.x+0.1, 3) $A`,
                            ],
                        ]) {
                            const { core, resolvePathToNodeIdx } =
                                await createTestCore({
                                    doenetML: `${setup}<point name="A">(5, 5)<constrainToGrid dx="0.1" dy="0.1"/></point><graph><${tag} name="o" vertices="${authored}"${rigid}/></graph>`,
                                });
                            await core.requestAction({
                                componentIdx: await resolvePathToNodeIdx("o"),
                                actionName:
                                    tag === "polyline"
                                        ? "movePolyline"
                                        : "movePolygon",
                                args: {
                                    pointCoords: {
                                        0: [0.2 - 0.21, 1],
                                        1: [0.30000000000000004 - 0.21, 3],
                                        2: [5 - 0.21, 5],
                                    },
                                },
                            });
                            const stateVariables =
                                await core.returnAllStateVariables(false, true);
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
                    },
                );
            }
        }

        /**
         * Load `doenetML`, drag `o` (a polyline or polygon) so that each vertex
         * moves by `by`, and return the state variables and `o`'s index.
         */
        async function shapeDragged({
            doenetML,
            tag,
            by,
            transient,
        }: {
            doenetML: string;
            tag: string;
            by: number[];
            transient: boolean;
        }) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const o = await resolvePathToNodeIdx("o");
            const before = await core.returnAllStateVariables(false, true);
            const pointCoords: Record<number, number[]> = {};
            before[o].stateValues.numericalVertices.forEach(
                (vertex: number[], i: number) => {
                    pointCoords[i] = vertex.map((v, j) => v + by[j]);
                },
            );
            await core.requestAction({
                componentIdx: o,
                actionName: tag === "polyline" ? "movePolyline" : "movePolygon",
                args: { pointCoords, transient },
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return { core, stateVariables, resolvePathToNodeIdx, o };
        }

        for (const tag of ["polyline", "polygon"]) {
            for (const rigid of ["", " rigid"]) {
                it(
                    `a${rigid} ${tag} reading a tuple as $P and $P.x moves rigidly when the drag moves y`,
                    { tags: ["internal"] },
                    async () => {
                        // `$P.x` writes all of P, its y as it was, while `$P` writes
                        // the new y: the old y is only carried, not a write that
                        // disagrees. A is attracted to (5.4, 5.3), so the follow-up
                        // moves the rest by (0.07, 0.3); on a grid, dragged by
                        // (0.6, 0.33), by (0.4, -0.33).
                        for (const [setup, authored, by, P, A] of [
                            [
                                `<math name="P">(0, 1)</math><point name="A">(5, 5)<attractTo><point>(5.4, 5.3)</point></attractTo></point>`,
                                `$P ($P.x+0.1, 3) $A`,
                                [0.33, 0],
                                [0.4, 1.3],
                                [5.4, 5.3],
                            ],
                            [
                                `<math name="P" format="latex">\\left(0, 1\\right)</math><point name="A">(5, 5)<attractTo><point>(5.4, 5.3)</point></attractTo></point>`,
                                `$P ($P.x+0.1, 3) $A`,
                                [0.33, 0],
                                [0.4, 1.3],
                                [5.4, 5.3],
                            ],
                            [
                                `<math name="b">1</math><math name="P">(0, $b)</math><point name="A">(5, 5)<attractTo><point>(5.4, 5.3)</point></attractTo></point>`,
                                `$P ($P.x+0.1, 3) $A`,
                                [0.33, 0],
                                [0.4, 1.3],
                                [5.4, 5.3],
                            ],
                            [
                                `<math name="P">(0, 1)</math><point name="A">(5, 5)<constrainToGrid/></point>`,
                                `$P ($P.x+0.1, 3) $A`,
                                [0.6, 0.33],
                                [1, 1],
                                [6, 5],
                            ],
                        ] as [string, string, number[], number[], number[]][]) {
                            for (const transient of [true, false]) {
                                const {
                                    stateVariables,
                                    resolvePathToNodeIdx,
                                    o,
                                } = await shapeDragged({
                                    doenetML: `${setup}<graph><${tag} name="o" vertices="${authored}"${rigid}/></graph>`,
                                    tag,
                                    by,
                                    transient,
                                });
                                const vertices: number[][] =
                                    stateVariables[o].stateValues
                                        .numericalVertices;
                                [P, [P[0] + 0.1, P[1] + 2], A].forEach(
                                    (vertex, i) =>
                                        vertex.forEach((v, j) =>
                                            expect(vertices[i][j]).toBeCloseTo(
                                                v,
                                                10,
                                            ),
                                        ),
                                );
                                const value =
                                    stateVariables[
                                        await resolvePathToNodeIdx("P")
                                    ].stateValues.value;
                                P.forEach((v, j) =>
                                    expect(
                                        value
                                            .get_component(j)
                                            .evaluate_to_constant(),
                                    ).toBeCloseTo(v, 10),
                                );
                            }
                        }
                    },
                );

                it(
                    `a${rigid} ${tag} reading a tuple's old x as its new y is a disagreement`,
                    { tags: ["internal"] },
                    async () => {
                        // `$P (3, $P.x)` dragged by (2, 0): `$P` asks P.x to be 3,
                        // `$P.x` asks it to stay 1. That old x is written on purpose,
                        // so the drag's writes disagree (the first wins, P = (3, 2)).
                        // Then the follow-up moves the rest by how far the second
                        // vertex missed, (-2, 2): `$P` writes P = (3, 4) and `$P.x`
                        // P.x = 3, its y only carried, so those writes agree, and the
                        // polyline moves rigidly by (2, 2), as before decision 5.
                        for (const transient of [true, false]) {
                            const { core, resolvePathToNodeIdx } =
                                await createTestCore({
                                    doenetML: `<math name="P">(1, 2)</math><graph><${tag} name="o" vertices="$P (3, $P.x) (5, 5)"${rigid}/></graph>`,
                                });
                            const updateExecutor = (core as any).core
                                .updateExecutor;
                            const performUpdate =
                                updateExecutor.performUpdate.bind(
                                    updateExecutor,
                                );
                            const writesDisagreed: boolean[] = [];
                            updateExecutor.performUpdate = async (
                                args: any,
                            ) => {
                                const result = await performUpdate(args);
                                writesDisagreed.push(result.writesDisagreed);
                                return result;
                            };
                            const o = await resolvePathToNodeIdx("o");
                            await core.requestAction({
                                componentIdx: o,
                                actionName:
                                    tag === "polyline"
                                        ? "movePolyline"
                                        : "movePolygon",
                                args: {
                                    pointCoords: {
                                        0: [3, 2],
                                        1: [5, 1],
                                        2: [7, 5],
                                    },
                                    transient,
                                },
                            });
                            expect(writesDisagreed).eqls([true, false]);
                            const stateVariables =
                                await core.returnAllStateVariables(false, true);
                            expect(
                                stateVariables[await resolvePathToNodeIdx("P")]
                                    .stateValues.value.tree,
                            ).eqls(["vector", 3, 4]);
                            expect(
                                stateVariables[o].stateValues.numericalVertices,
                            ).eqls([
                                [3, 4],
                                [5, 3],
                                [7, 7],
                            ]);
                        }
                    },
                );
            }

            it(
                `a rigid ${tag} that doesn't move leaves what its vertices read as it was written`,
                { tags: ["internal"] },
                async () => {
                    // The drag is undone, not written back: x keeps its form.
                    for (const [setup, text, latex] of [
                        [`<math name="x">1/3</math>`, "1/3", "\\frac{1}{3}"],
                        [
                            `<math name="x" format="latex">\\frac{1}{3}</math>`,
                            "1/3",
                            "\\frac{1}{3}",
                        ],
                        [`<math name="x">1/3 + 0 y</math>`, "1/3 + 0 y", null],
                    ] as [string, string, string | null][]) {
                        for (const transient of [true, false]) {
                            const { stateVariables, resolvePathToNodeIdx, o } =
                                await shapeDragged({
                                    doenetML: `${setup}<graph><${tag} name="o" vertices="($x, 1) (2$x, 3) (5, 5)" rigid/></graph>`,
                                    tag,
                                    by: [2, 0],
                                    transient,
                                });
                            const x =
                                stateVariables[await resolvePathToNodeIdx("x")]
                                    .stateValues;
                            expect(x.text).eq(text);
                            if (latex !== null) {
                                expect(x.latex).eq(latex);
                            }
                            expect(x.value.tree).eqls(
                                text === "1/3"
                                    ? ["/", 1, 3]
                                    : ["+", ["/", 1, 3], ["*", 0, "y"]],
                            );
                            const vertices: number[][] =
                                stateVariables[o].stateValues.numericalVertices;
                            [
                                [1 / 3, 1],
                                [2 / 3, 3],
                                [5, 5],
                            ].forEach((vertex, i) =>
                                vertex.forEach((v, j) =>
                                    expect(vertices[i][j]).toBeCloseTo(v, 12),
                                ),
                            );
                        }
                    }
                },
            );

            for (const rigid of ["", " rigid"]) {
                it(
                    `a${rigid} ${tag} reading a tuple through a math that reads it disagrees`,
                    { tags: ["internal"] },
                    async () => {
                        // `2$R.x` writes R's x, carrying its y, and R writes its whole
                        // value to P: P.x = 2 there, while `$P.x` asks 3. The entries
                        // R carries are left out where it writes P, not the entries
                        // it sets.
                        for (const transient of [true, false]) {
                            const { stateVariables, resolvePathToNodeIdx, o } =
                                await shapeDragged({
                                    doenetML: `<math name="P">(1, 2)</math><math name="R">$P</math><graph><${tag} name="o" vertices="($P.x, 1) (2$R.x, 3) (5, 5)"${rigid}/></graph>`,
                                    tag,
                                    by: [2, 0],
                                    transient,
                                });
                            expect(
                                stateVariables[await resolvePathToNodeIdx("P")]
                                    .stateValues.value.tree,
                            ).eqls(rigid ? ["tuple", 1, 2] : ["tuple", 3, 2]);
                            expect(
                                stateVariables[o].stateValues.numericalVertices,
                            ).eqls(
                                rigid
                                    ? [
                                          [1, 1],
                                          [2, 3],
                                          [5, 5],
                                      ]
                                    : [
                                          [3, 1],
                                          [6, 3],
                                          [7, 5],
                                      ],
                            );
                        }
                    },
                );
            }

            it(
                `a rigid ${tag} doesn't move when its writes disagree unseen`,
                { tags: ["internal"] },
                async () => {
                    // P's x is read as `$P.x` and, through a math, as `$m.x`, which
                    // reaches P's coordinates one by one, where the entries m carries
                    // can't be told apart: the writes are taken to agree. The drag
                    // still can't be rigid, so the polygon stays.
                    for (const transient of [true, false]) {
                        const { stateVariables, resolvePathToNodeIdx, o } =
                            await shapeDragged({
                                doenetML: `<point name="P">(1, 2)</point><math name="m">$P</math><graph><${tag} name="o" vertices="($P.x, 1) (2$m.x, 3) (5, 5)" rigid/></graph>`,
                                tag,
                                by: [2, 0],
                                transient,
                            });
                        expect(
                            stateVariables[
                                await resolvePathToNodeIdx("P")
                            ].stateValues.xs.map((v: any) => v.tree),
                        ).eqls([1, 2]);
                        expect(
                            stateVariables[o].stateValues.numericalVertices,
                        ).eqls([
                            [1, 1],
                            [2, 3],
                            [5, 5],
                        ]);
                    }
                },
            );

            it(
                `a rigid ${tag} drag that is undone sets off no trigger`,
                { tags: ["internal"] },
                async () => {
                    // The triggers wait for the drag to be kept or undone: undone,
                    // x never exceeded 1, so n stays 0 and no event says it changed.
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `<math name="x">1/3</math><number name="n">0</number><graph><${tag} name="o" vertices="($x, 1) (2$x, 3) (5, 5)" rigid/></graph>
                <updateValue triggerWhen="$x > 1" target="$n" newValue="$n+1" type="number"/>
                <mathInput name="mi" bindValueTo="$x"/>`,
                        },
                    );
                    const events: any[] = [];
                    const inner = (core as any).core;
                    const recordEvent = inner.requestRecordEvent.bind(inner);
                    inner.requestRecordEvent = (event: any) => {
                        events.push(event);
                        return recordEvent(event);
                    };
                    const o = await resolvePathToNodeIdx("o");
                    for (const transient of [true, false]) {
                        await core.requestAction({
                            componentIdx: o,
                            actionName:
                                tag === "polyline"
                                    ? "movePolyline"
                                    : "movePolygon",
                            args: {
                                pointCoords: {
                                    0: [7 / 3, 1],
                                    1: [8 / 3, 3],
                                    2: [7, 5],
                                },
                                transient,
                            },
                        });
                    }
                    let stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    expect(
                        stateVariables[await resolvePathToNodeIdx("n")]
                            .stateValues.value,
                    ).eq(0);
                    expect(
                        events.filter(
                            (e) => e.object.componentType === "updateValue",
                        ),
                    ).eqls([]);

                    // a change that is kept still sets it off
                    const mi = await resolvePathToNodeIdx("mi");
                    await core.requestAction({
                        componentIdx: mi,
                        actionName: "updateRawValue",
                        args: { rawRendererValue: "2" },
                    });
                    await core.requestAction({
                        componentIdx: mi,
                        actionName: "updateValue",
                        args: {},
                    });
                    stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    expect(
                        stateVariables[await resolvePathToNodeIdx("n")]
                            .stateValues.value,
                    ).eq(1);
                },
            );

            it(
                `a rigid ${tag} drag that is undone submits no answer`,
                { tags: ["internal"] },
                async () => {
                    // A submission set off during the drag would be saved at once.
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `<math name="x">1/3</math><graph><${tag} name="o" vertices="($x, 1) (2$x, 3) (5, 5)" rigid/></graph>
                <answer name="a"><award><when>$x > 1</when></award></answer>
                <callAction triggerWhen="$x > 1" target="$a" actionName="submitAnswer"/>`,
                        },
                    );
                    const inner = (core as any).core;
                    const saveState = inner.saveState.bind(inner);
                    const submissionSaves: boolean[] = [];
                    inner.saveState = (
                        overrideThrottle: boolean,
                        onSubmission: boolean,
                    ) => {
                        submissionSaves.push(onSubmission);
                        return saveState(overrideThrottle, onSubmission);
                    };
                    await core.requestAction({
                        componentIdx: await resolvePathToNodeIdx("o"),
                        actionName:
                            tag === "polyline" ? "movePolyline" : "movePolygon",
                        args: {
                            pointCoords: {
                                0: [7 / 3, 1],
                                1: [8 / 3, 3],
                                2: [7, 5],
                            },
                        },
                    });
                    expect(submissionSaves).eqls([]);
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const a =
                        stateVariables[await resolvePathToNodeIdx("a")]
                            .stateValues;
                    expect(a.numSubmissions).eq(0);
                    expect(a.creditAchieved).eq(0);
                },
            );
        }

        it(
            "a line segment whose points agree moves rigidly",
            { tags: ["internal"] },
            async () => {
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
            },
        );

        it(
            "a line segment through a fixed point doesn't move (INTERACTION-1.4)",
            { tags: ["internal"] },
            async () => {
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
            },
        );

        /**
         * A shape whose vertices are another polygon's, one of them a point on a
         * grid, dragged by (0.6, -0.2): the point snaps, and the follow-up moves
         * the rest with it, as the vertices' writes agree. Each coordinate of a
         * vertex written as text is written with the other as it was, which is
         * not a disagreement. With a fixed point instead, the shape doesn't move
         * (INTERACTION-1.4).
         */
        for (const tag of ["polygon", "polyline", "triangle"]) {
            for (const rigid of ["", " rigid"]) {
                it(
                    `a ${tag}${rigid} of another polygon's vertices moves with its point on a grid`,
                    { tags: ["internal"] },
                    async () => {
                        for (const [point, expected] of [
                            [
                                `<point name="A">(1,2)<constrainToGrid/></point>`,
                                [
                                    [2, 2],
                                    [5, 1],
                                    [4, 5],
                                ],
                            ],
                            [
                                `<point name="A" fixed>(1,2)</point>`,
                                [
                                    [1, 2],
                                    [4, 1],
                                    [3, 5],
                                ],
                            ],
                        ] as const) {
                            for (const transient of [true, false]) {
                                const { core, resolvePathToNodeIdx } =
                                    await createTestCore({
                                        doenetML: `<graph>${point}<polygon name="src" vertices="$A (4,1) (3,5)"/>
                                <${tag} name="o" vertices="$src.vertices"${rigid}/></graph>`,
                                    });
                                await core.requestAction({
                                    componentIdx:
                                        await resolvePathToNodeIdx("o"),
                                    actionName:
                                        tag === "polyline"
                                            ? "movePolyline"
                                            : "movePolygon",
                                    args: {
                                        pointCoords: {
                                            0: [1.6, 1.8],
                                            1: [4.6, 0.8],
                                            2: [3.6, 4.8],
                                        },
                                        transient,
                                    },
                                });
                                const stateVariables =
                                    await core.returnAllStateVariables(
                                        false,
                                        true,
                                    );
                                for (const name of ["o", "src"]) {
                                    const vertices: number[][] =
                                        stateVariables[
                                            await resolvePathToNodeIdx(name)
                                        ].stateValues.numericalVertices;
                                    expect(
                                        vertices.map((v) =>
                                            v.map(
                                                (c) =>
                                                    Math.round(c * 1e9) / 1e9,
                                            ),
                                        ),
                                    ).eqls(expected);
                                }
                            }
                        }
                    },
                );
            }
        }
    },
);

/**
 * A drag of a polyline or polygon with `preserveSimilarity` (which `rigid`
 * turns on, with `allowDilation` off) always ends in a move its attributes
 * allow: a translation only with `allowTranslation`, a turn only with
 * `allowRotation` and about the chosen center, a uniform scale only with
 * `allowDilation` and not past `minShrink`, and never a flip. With
 * constrained vertices it snaps to the nearest allowed move every vertex's
 * constraint accepts; with none, the drag leaves it where it was (#2781
 * decision 5).
 */
describe("A shape that keeps its shape, dragged @group3", async () => {
    const distances = (vertices: number[][]) =>
        vertices.flatMap((p, i) =>
            vertices
                .slice(i + 1)
                .map((q) => Math.hypot(p[0] - q[0], p[1] - q[1])),
        );
    /** The orientation of each three vertices (sign of the turn). */
    const orientations = (vertices: number[][]) =>
        vertices.flatMap((p, i) =>
            vertices.slice(i + 1).flatMap((q, j) =>
                vertices.slice(i + j + 2).map((r) => {
                    const cross =
                        (q[0] - p[0]) * (r[1] - p[1]) -
                        (q[1] - p[1]) * (r[0] - p[0]);
                    return Math.abs(cross) < 1e-9 ? 0 : Math.sign(cross);
                }),
            ),
        );
    const centroid = (vertices: number[][]) =>
        [0, 1].map(
            (dim) =>
                vertices.reduce((sum, v) => sum + v[dim], 0) / vertices.length,
        );

    /**
     * Check `after` is `before` moved by a similarity keeping orientation
     * (ratios of distances and every turn's direction kept) and return the
     * scale; `rigid` checks every distance is kept.
     */
    function expectSimilar(
        before: number[][],
        after: number[][],
        rigid = false,
    ) {
        const d0 = distances(before);
        const d1 = distances(after);
        const scale = d1[0] / d0[0];
        d0.forEach((d, i) => expect(d1[i]).toBeCloseTo(scale * d, 9));
        if (rigid) {
            expect(scale).toBeCloseTo(1, 9);
        }
        expect(orientations(after)).eqls(orientations(before));
        return scale;
    }

    function expectVertices(actual: number[][], expected: number[][]) {
        expect(actual.length).eq(expected.length);
        expected.forEach((vertex, i) =>
            vertex.forEach((v, j) => expect(actual[i][j]).toBeCloseTo(v, 9)),
        );
    }

    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const o = await resolvePathToNodeIdx("o");
        const vertices = async (): Promise<number[][]> =>
            (await core.returnAllStateVariables(false, true))[
                o
            ].stateValues.numericalVertices.map((v: number[]) => [...v]);
        const drag = async (
            pointCoords: Record<number, number[]>,
            transient = false,
        ) =>
            core.requestAction({
                componentIdx: o,
                actionName: "movePolygon",
                args: { pointCoords, transient },
            });
        /** Drag every vertex by `by`. */
        const dragBy = async (by: number[], transient = false) => {
            const pointCoords: Record<number, number[]> = {};
            (await vertices()).forEach(
                (v, i) => (pointCoords[i] = [v[0] + by[0], v[1] + by[1]]),
            );
            await drag(pointCoords, transient);
        };
        return { core, resolvePathToNodeIdx, vertices, drag, dragBy };
    }

    const onGrid = (v: number, offset: number, step: number) =>
        expect(
            Math.abs((v - offset) / step - Math.round((v - offset) / step)),
        ).lessThan(1e-9);

    // the maintainer's example: P on the unit grid, Q on a grid offset by
    // (0.5, 0.5) with x step 1/3. Any whole translation keeps both on.
    const PQ = (attribute: string) => `<graph>
        <point name="P"><constrainToGrid /></point>
        <point name="Q"><constrainToGrid xOffset="0.5" yOffset="0.5" dx="1/3" /></point>
        <polygon name="o" vertices="$P $Q (-3,2) (-2, -1)" ${attribute} />
    </graph>`;
    const PQStart = [
        [0, 0],
        [1 / 6, 0.5],
        [-3, 2],
        [-2, -1],
    ];

    for (const attribute of ["rigid", "preserveSimilarity"]) {
        it(
            `a ${attribute} polygon with vertices on two grids moves by a translation both accept`,
            { tags: ["internal"] },
            async () => {
                // the translation each drag ends in: the snapped displacement of
                // a constrained vertex that every vertex's constraint accepts,
                // nearest to the one asked for (none moved: (0.4, 0.4) has none
                // but staying)
                for (const [by, moved] of [
                    [
                        [0.6, -0.2],
                        [1, 0],
                    ],
                    [
                        [1, 1],
                        [1, 1],
                    ],
                    [
                        [0.4, 0.4],
                        [0, 0],
                    ],
                    [
                        [2.3, -1.7],
                        [2, -2],
                    ],
                ]) {
                    for (const steps of [[1], [0.5, 1]]) {
                        for (const transient of [false, true]) {
                            const { vertices, dragBy } = await load(
                                PQ(attribute),
                            );
                            const before = await vertices();
                            expectVertices(before, PQStart);
                            let done = [0, 0];
                            for (const step of steps) {
                                await dragBy(
                                    [0, 1].map(
                                        (dim) => by[dim] * step - done[dim],
                                    ),
                                    transient,
                                );
                                const after = await vertices();
                                expectSimilar(before, after, true);
                                done = [0, 1].map(
                                    (dim) => after[0][dim] - before[0][dim],
                                );
                            }
                            const after = await vertices();
                            expectVertices(
                                after,
                                PQStart.map((v) => [
                                    v[0] + moved[0],
                                    v[1] + moved[1],
                                ]),
                            );
                            onGrid(after[0][0], 0, 1);
                            onGrid(after[0][1], 0, 1);
                            onGrid(after[1][0], 0.5, 1 / 3);
                            onGrid(after[1][1], 0.5, 1);
                        }
                    }
                }
            },
        );

        it(
            `a ${attribute} polygon with vertices on two grids doesn't turn off them`,
            { tags: ["internal"] },
            async () => {
                // a turn (or turn and scale) about the centroid leaves P or Q off
                // its grid, and none takes both to one: the drag is refused
                for (const [vertex, to] of [
                    [0, [1.2, 0.4]],
                    [0, [0.3, -2.6]],
                    [1, [1.7, 2.1]],
                    [1, [-0.4, 1.9]],
                ] as [number, number[]][]) {
                    for (const transient of [false, true]) {
                        const { vertices, drag } = await load(PQ(attribute));
                        await drag({ [vertex]: to }, transient);
                        expectVertices(await vertices(), PQStart);
                    }
                }
            },
        );
    }

    it(
        "a rigid polygon with vertices on grids of different spacing moves by a whole step of both",
        { tags: ["internal"] },
        async () => {
            // A on a grid of step 2, B on the unit grid. By (1.3, 0.2): A snaps
            // by (2, 0), B by (1, 0); (1, 0) leaves A between grid points, so
            // the polygon moves by (2, 0). By (0.6, -0.2): A snaps back, so it
            // stays.
            const doenetML = `<graph>
            <point name="A">(2,2)<constrainToGrid dx="2" dy="2"/></point>
            <point name="B">(4,1)<constrainToGrid/></point>
            <point name="C">(3,5)</point>
            <polygon name="o" vertices="$A $B $C" rigid/>
        </graph>`;
            for (const [by, moved] of [
                [
                    [1.3, 0.2],
                    [2, 0],
                ],
                [
                    [0.6, -0.2],
                    [0, 0],
                ],
            ]) {
                for (const transient of [false, true]) {
                    const { vertices, dragBy } = await load(doenetML);
                    const before = await vertices();
                    await dragBy(by, transient);
                    const after = await vertices();
                    expectSimilar(before, after, true);
                    expectVertices(
                        after,
                        before.map((v) => [v[0] + moved[0], v[1] + moved[1]]),
                    );
                }
            }
        },
    );

    it(
        "a rigid polygon with no move its constraints accept stays",
        { tags: ["internal"] },
        async () => {
            // A snaps to x = 1, B to x = 5: by (1, 0) B is between its points,
            // by (2, 0) A is
            const doenetML = `<graph>
            <point name="A">(0,0)<constrainTo><point>(0,0)</point><point>(1,0)</point></constrainTo></point>
            <point name="B">(3,0)<constrainTo><point>(3,0)</point><point>(5,0)</point></constrainTo></point>
            <polygon name="o" vertices="$A $B (2,2)" rigid/>
        </graph>`;
            for (const transient of [false, true]) {
                const { vertices, dragBy } = await load(doenetML);
                const before = await vertices();
                await dragBy([1.6, 0], transient);
                expectVertices(await vertices(), before);
            }
        },
    );

    it(
        "a drag that would flip a shape is refused",
        { tags: ["internal"] },
        async () => {
            // A and B on the same two points, C on one: turning about the
            // centroid by a half turn snaps A and B to each other's place and C
            // back, which is C's mirror image
            for (const attribute of ["rigid", "preserveSimilarity", ""]) {
                for (const transient of [false, true]) {
                    const { vertices, drag } = await load(`<graph>
                    <point name="A">(0,0)<constrainTo><point>(0,0)</point><point>(2,0)</point></constrainTo></point>
                    <point name="B">(2,0)<constrainTo><point>(0,0)</point><point>(2,0)</point></constrainTo></point>
                    <point name="C">(1,1)<constrainTo><point>(1,1)</point></constrainTo></point>
                    <polygon name="o" vertices="$A $B $C" ${attribute}/>
                </graph>`);
                    const before = await vertices();
                    await drag({ 2: [1, -1 / 3] }, transient);
                    // without either attribute, a vertex drag moves C alone,
                    // which C's constraint keeps
                    expectVertices(await vertices(), before);
                }
            }
        },
    );

    it(
        "a preserveSimilarity polygon's vertex drag turns and scales it about its centroid",
        { tags: ["internal"] },
        async () => {
            for (const transient of [false, true]) {
                const { vertices, drag } = await load(
                    `<graph><polygon name="o" vertices="(0,0) (4,0) (0,2)" preserveSimilarity/></graph>`,
                );
                const before = await vertices();
                await drag({ 1: [6, 0] }, transient);
                const after = await vertices();
                const scale = expectSimilar(before, after);
                expectVertices([after[1]], [[6, 0]]);
                const c = centroid(before);
                expectVertices([centroid(after)], [c]);
                expect(scale).toBeCloseTo(
                    Math.hypot(6 - c[0], 0 - c[1]) /
                        Math.hypot(4 - c[0], 0 - c[1]),
                    9,
                );
            }
        },
    );

    it(
        "a preserveSimilarity polygon that may not translate turns about its centroid onto a grid",
        { tags: ["internal"] },
        async () => {
            // P snaps to (1, 0); the shape turns and scales about its centroid
            // to take P there, rather than shifting with it
            const doenetML = `<graph>
            <point name="P">(0,0)<constrainToGrid/></point>
            <polygon name="o" vertices="$P (4,0) (0,3)" preserveSimilarity allowTranslation="false"/>
        </graph>`;
            for (const transient of [false, true]) {
                const { vertices, drag, dragBy } = await load(doenetML);
                const before = await vertices();
                await drag({ 1: [3.7, 1.3] }, transient);
                const after = await vertices();
                expectSimilar(before, after);
                expectVertices([centroid(after)], [centroid(before)]);
                expectVertices([after[0]], [[1, 0]]);

                // a whole drag doesn't move it
                await dragBy([1.4, 0.3], transient);
                expectVertices(await vertices(), after);
            }
        },
    );

    it(
        "a preserveSimilarity polygon that may not turn scales without turning",
        { tags: ["internal"] },
        async () => {
            // P snaps; the follow-up shifts the scaled shape with it
            const doenetML = `<graph>
            <point name="P">(0,0)<constrainToGrid/></point>
            <polygon name="o" vertices="$P (4,0) (0,3)" preserveSimilarity allowRotation="false"/>
        </graph>`;
            for (const transient of [false, true]) {
                const { vertices, drag } = await load(doenetML);
                const before = await vertices();
                await drag({ 1: [5.3, 0.4] }, transient);
                const after = await vertices();
                const scale = expectSimilar(before, after);
                expect(scale).greaterThan(1);
                // edges keep their directions
                expect(after[1][1] - after[0][1]).toBeCloseTo(0, 9);
                expect(after[2][0] - after[0][0]).toBeCloseTo(0, 9);
                onGrid(after[0][0], 0, 1);
                onGrid(after[0][1], 0, 1);
            }
        },
    );

    it(
        "a preserveSimilarity polygon shrinks no closer to its center than minShrink",
        { tags: ["internal"] },
        async () => {
            // dragging a vertex next to the centroid (4/3, 1): it stops
            // minShrink from it, turning or not
            for (const [allowRotation, to] of [
                ["", [1.36, 1.02]],
                [` allowRotation="false"`, [1.36, 1]],
            ]) {
                for (const minShrink of [0.1, 1]) {
                    for (const transient of [false, true]) {
                        const { vertices, drag } = await load(
                            `<graph><polygon name="o" vertices="(0,0) (4,0) (0,3)" preserveSimilarity minShrink="${minShrink}"${allowRotation}/></graph>`,
                        );
                        const before = await vertices();
                        await drag({ 1: to as number[] }, transient);
                        const after = await vertices();
                        expectSimilar(before, after);
                        const c = centroid(before);
                        expectVertices([centroid(after)], [c]);
                        expect(
                            Math.hypot(after[1][0] - c[0], after[1][1] - c[1]),
                        ).toBeCloseTo(minShrink, 9);
                    }
                }
            }
        },
    );
});
