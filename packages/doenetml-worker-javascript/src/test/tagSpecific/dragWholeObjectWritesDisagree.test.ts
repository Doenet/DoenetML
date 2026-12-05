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
        const stateVariables = await core.returnAllStateVariables(false, true);
        return { core, stateVariables, resolvePathToNodeIdx, o };
    }

    for (const tag of ["polyline", "polygon"]) {
        for (const rigid of ["", " rigid"]) {
            it(`a${rigid} ${tag} reading a tuple as $P and $P.x moves rigidly when the drag moves y`, async () => {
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
                        const { stateVariables, resolvePathToNodeIdx, o } =
                            await shapeDragged({
                                doenetML: `${setup}<graph><${tag} name="o" vertices="${authored}"${rigid}/></graph>`,
                                tag,
                                by,
                                transient,
                            });
                        const vertices: number[][] =
                            stateVariables[o].stateValues.numericalVertices;
                        [P, [P[0] + 0.1, P[1] + 2], A].forEach((vertex, i) =>
                            vertex.forEach((v, j) =>
                                expect(vertices[i][j]).toBeCloseTo(v, 10),
                            ),
                        );
                        const value =
                            stateVariables[await resolvePathToNodeIdx("P")]
                                .stateValues.value;
                        P.forEach((v, j) =>
                            expect(
                                value.get_component(j).evaluate_to_constant(),
                            ).toBeCloseTo(v, 10),
                        );
                    }
                }
            });

            it(`a${rigid} ${tag} reading a tuple's old x as its new y is a disagreement`, async () => {
                // `$P (3, $P.x)` dragged by (2, 0): `$P` asks P.x to be 3,
                // `$P.x` asks it to stay 1. That old x is written on purpose,
                // so the drag's writes disagree (the first wins, P = (3, 2)).
                // Then the follow-up moves the rest by how far the second
                // vertex missed, (-2, 2): `$P` writes P = (3, 4) and `$P.x`
                // P.x = 3, its y only carried, so those writes agree, and the
                // polyline moves rigidly by (2, 2), as before decision 5.
                for (const transient of [true, false]) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `<math name="P">(1, 2)</math><graph><${tag} name="o" vertices="$P (3, $P.x) (5, 5)"${rigid}/></graph>`,
                        },
                    );
                    const updateExecutor = (core as any).core.updateExecutor;
                    const performUpdate =
                        updateExecutor.performUpdate.bind(updateExecutor);
                    const writesDisagreed: boolean[] = [];
                    updateExecutor.performUpdate = async (args: any) => {
                        const result = await performUpdate(args);
                        writesDisagreed.push(result.writesDisagreed);
                        return result;
                    };
                    const o = await resolvePathToNodeIdx("o");
                    await core.requestAction({
                        componentIdx: o,
                        actionName:
                            tag === "polyline" ? "movePolyline" : "movePolygon",
                        args: {
                            pointCoords: { 0: [3, 2], 1: [5, 1], 2: [7, 5] },
                            transient,
                        },
                    });
                    expect(writesDisagreed).eqls([true, false]);
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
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
            });
        }

        it(`a rigid ${tag} that doesn't move leaves what its vertices read as it was written`, async () => {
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
        });

        for (const rigid of ["", " rigid"]) {
            it(`a${rigid} ${tag} reading a tuple through a math that reads it disagrees`, async () => {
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
            });
        }

        it(`a rigid ${tag} doesn't move when its writes disagree unseen`, async () => {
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
                expect(stateVariables[o].stateValues.numericalVertices).eqls([
                    [1, 1],
                    [2, 3],
                    [5, 5],
                ]);
            }
        });

        it(`a rigid ${tag} drag that is undone sets off no trigger`, async () => {
            // The triggers wait for the drag to be kept or undone: undone,
            // x never exceeded 1, so n stays 0 and no event says it changed.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<math name="x">1/3</math><number name="n">0</number><graph><${tag} name="o" vertices="($x, 1) (2$x, 3) (5, 5)" rigid/></graph>
                <updateValue triggerWhen="$x > 1" target="$n" newValue="$n+1" type="number"/>
                <mathInput name="mi" bindValueTo="$x"/>`,
            });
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
                        tag === "polyline" ? "movePolyline" : "movePolygon",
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
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value,
            ).eq(0);
            expect(
                events.filter((e) => e.object.componentType === "updateValue"),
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
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value,
            ).eq(1);
        });

        it(`a rigid ${tag} drag that is undone submits no answer`, async () => {
            // A submission set off during the drag would be saved at once.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<math name="x">1/3</math><graph><${tag} name="o" vertices="($x, 1) (2$x, 3) (5, 5)" rigid/></graph>
                <answer name="a"><award><when>$x > 1</when></award></answer>
                <callAction triggerWhen="$x > 1" target="$a" actionName="submitAnswer"/>`,
            });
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
                actionName: tag === "polyline" ? "movePolyline" : "movePolygon",
                args: {
                    pointCoords: { 0: [7 / 3, 1], 1: [8 / 3, 3], 2: [7, 5] },
                },
            });
            expect(submissionSaves).eqls([]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const a =
                stateVariables[await resolvePathToNodeIdx("a")].stateValues;
            expect(a.numSubmissions).eq(0);
            expect(a.creditAchieved).eq(0);
        });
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

    /**
     * A shape whose vertices are another polygon's, one of them a point on a
     * grid, dragged by (0.6, -0.2): the point snaps, and the follow-up moves
     * the rest with it, as the vertices' writes agree. Each coordinate of a
     * vertex written as text is written with the other as it was, which is
     * not a disagreement. With a fixed point instead, the shape doesn't move
     * (INT-4).
     */
    for (const tag of ["polygon", "polyline", "triangle"]) {
        for (const rigid of ["", " rigid"]) {
            it(`a ${tag}${rigid} of another polygon's vertices moves with its point on a grid`, async () => {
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
                            componentIdx: await resolvePathToNodeIdx("o"),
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
                            await core.returnAllStateVariables(false, true);
                        for (const name of ["o", "src"]) {
                            const vertices: number[][] =
                                stateVariables[await resolvePathToNodeIdx(name)]
                                    .stateValues.numericalVertices;
                            expect(
                                vertices.map((v) =>
                                    v.map((c) => Math.round(c * 1e9) / 1e9),
                                ),
                            ).eqls(expected);
                        }
                    }
                }
            });
        }
    }
});
