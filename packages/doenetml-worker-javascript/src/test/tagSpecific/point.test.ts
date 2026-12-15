import { describe, expect, it, vi } from "vitest";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    clickPoint,
    focusPoint,
    movePoint,
    moveVector,
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputValue,
    updateSelectedIndices,
    updateTextInputValue,
} from "../utils/actions";
import { PublicDoenetMLCore } from "../../CoreWorker";
import me from "math-expressions";
import { superSubscriptsToUnicode } from "../../utils/math";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { componentOrListEntry } from "../utils/list-entries";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Point tag tests @group4", async () => {
    async function test_points_copy_y(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
        labels: string[] = ["", ""],
    ) {
        async function check_items({
            x1,
            y1,
            x2,
            labels = ["", ""],
        }: {
            x1: number;
            y1: number;
            x2: number;
            labels?: string[];
        }) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P1")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([x1, y1]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .coords.tree,
            ).eqls(["vector", x1, y1]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .label,
            ).eq(labels[0]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P2")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([x2, y1]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .coords.tree,
            ).eqls(["vector", x2, y1]);
            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .label,
            ).eq(labels[1]);
        }

        let x1 = 5,
            y1 = 6,
            x2 = 1;
        await check_items({ x1, y1, x2, labels });

        // move point P1 to (-1,-7)
        x1 = -1;
        y1 = -7;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P1"),
            x: x1,
            y: y1,
            core,
        });
        await check_items({ x1, y1, x2, labels });

        // move point P2 to (9,8)
        x2 = 9;
        y1 = 8;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P2"),
            x: x2,
            y: y1,
            core,
        });
        await check_items({ x1, y1, x2, labels });
    }

    it(
        "point sugar a copy",
        { tags: principle("point.coordinates", "point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P1">(5,6)</point>
      <point name="P2">(1, $P1.y)</point>
    </graph>
    `,
            });

            await test_points_copy_y(core, resolvePathToNodeIdx);
        },
    );

    it(
        "point sugar a copy, with labels",
        { tags: principle("point.coordinates", "point.drag", "point.label") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P1">(5,6)<label>P</label></point>
      <point name="P2"><label>Q</label>(1, $P1.y)</point>
    </graph>
    `,
            });

            let labels = ["P", "Q"];
            await test_points_copy_y(core, resolvePathToNodeIdx, labels);
        },
    );

    it(
        "coords use a copy",
        { tags: principle("point.attributes", "point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P1">(5,6)</point>
      <point name="P2" coords="(1, $P1.y)" />
    </graph>
    `,
            });

            await test_points_copy_y(core, resolvePathToNodeIdx);
        },
    );

    it(
        "coords use a copy with label",
        { tags: principle("point.attributes", "point.drag", "point.label") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P1"><label>P</label>(5,6)</point>
      <point name="P2" coords="(1, $P1.y)" ><label>Q</label></point>
    </graph>
    `,
            });

            let labels = ["P", "Q"];
            await test_points_copy_y(core, resolvePathToNodeIdx, labels);
        },
    );

    it("label uses a copy", { tags: principle("point.label") }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <graph>
    <point name="P1"><label>P</label>(5,6)</point>
    <point name="P2">
      (1,3)
      <label>$P1.label'</label>
    </point>
  </graph>
    `,
        });

        // Labels are P and P'
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1")].stateValues.xs.map(
                (v) => v.tree,
            ),
        ).eqls([5, 6]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1")].stateValues.label,
        ).eq("P");
        expect(
            stateVariables[await resolvePathToNodeIdx("P2")].stateValues.xs.map(
                (v) => v.tree,
            ),
        ).eqls([1, 3]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P2")].stateValues.label,
        ).eq(`P'`);
    });

    async function test_point_from_math_input_copied(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function check_values(xs: number[]) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (let P of [
                await resolvePathToNodeIdx("P"),
                await resolvePathToNodeIdx("Q"),
            ]) {
                if (xs.length === 0) {
                    expect(
                        stateVariables[P].stateValues.xs.map((v) => v.tree),
                    ).eqls(["\uff3f"]);
                    expect(stateVariables[P].stateValues.coords.tree).eqls(
                        "\uff3f",
                    );
                } else {
                    expect(
                        stateVariables[P].stateValues.xs.map((v) => v.tree),
                    ).eqls(xs);
                    if (xs.length > 1) {
                        expect(stateVariables[P].stateValues.coords.tree).eqls([
                            "vector",
                            ...xs,
                        ]);
                    } else {
                        expect(stateVariables[P].stateValues.coords.tree).eqls(
                            xs[0],
                        );
                    }
                }
            }
        }

        let xs: number[] = [];
        await check_values(xs);

        // create 2D point
        xs = [-1, -7];
        await updateMathInputValue({
            latex: `(${xs.join(",")})`,
            componentIdx: await resolvePathToNodeIdx("coords"),
            core,
        });
        await check_values(xs);

        // move point P to (3,5)
        xs = [3, 5];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: xs[0],
            y: xs[1],
            core,
        });
        await check_values(xs);

        // move point Q to (9,1)
        xs = [9, 1];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("Q"),
            x: xs[0],
            y: xs[1],
            core,
        });
        await check_values(xs);

        // make point undefined again
        xs = [];
        await updateMathInputValue({
            latex: ``,
            componentIdx: await resolvePathToNodeIdx("coords"),
            core,
        });
        await check_values(xs);

        // create 1D point
        xs = [-3];
        await updateMathInputValue({
            latex: `(${xs.join(",")})`,
            componentIdx: await resolvePathToNodeIdx("coords"),
            core,
        });
        await check_values(xs);

        // create 3D point
        xs = [6, 5, 4];
        await updateMathInputValue({
            latex: `(${xs.join(",")})`,
            componentIdx: await resolvePathToNodeIdx("coords"),
            core,
        });
        await check_values(xs);

        // create 2D point from altvector
        xs = [5, -2];
        await updateMathInputValue({
            latex: `\\langle${xs.join(",")}\\rangle`,
            componentIdx: await resolvePathToNodeIdx("coords"),
            core,
        });
        await check_values(xs);

        // move point P to (7,8)
        xs = [7, 8];
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 7,
            y: 8,
            core,
        });
        await check_values(xs);
    }

    it(
        "point sugar from single copied math, from mathInput, copied",
        {
            tags: principle(
                "VALUES-1.2",
                "INTERACTION-1.6",
                "point.coordinates",
                "point.drag",
                "point.reference",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="coords" />
    <graph>
      <point name="P">$coords</point>
    </graph>
    <graph>
      <point extend="$P" name="Q" />
    </graph>
    `,
            });

            await test_point_from_math_input_copied(core, resolvePathToNodeIdx);
        },
    );

    it(
        "point sugar from single math, from mathInput, copied",
        {
            tags: principle(
                "VALUES-1.2",
                "INTERACTION-1.6",
                "point.coordinates",
                "point.drag",
                "point.reference",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="coords" />
    <graph>
      <point name="P"><math>$coords</math></point>
    </graph>
    <graph>
      <point extend="$P" name="Q" />
    </graph>
    `,
            });

            await test_point_from_math_input_copied(core, resolvePathToNodeIdx);
        },
    );

    it(
        "point from vector, from mathInput, copied",
        {
            tags: principle(
                "VALUES-1.2",
                "INTERACTION-1.6",
                "point.coordinates",
                "point.drag",
                "point.reference",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="coords" />
    <graph>
      <point name="P"><vector><math>$coords</math></vector></point>
    </graph>
    <graph>
      <point extend="$P" name="Q" />
    </graph>
    `,
            });

            await test_point_from_math_input_copied(core, resolvePathToNodeIdx);
        },
    );

    it(
        "point from copied vector with single sugared math, from mathInput, copied",
        {
            tags: principle(
                "VALUES-1.2",
                "INTERACTION-1.6",
                "point.coordinates",
                "point.drag",
                "point.reference",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="coords" />
    <vector name="v"><math>$coords</math></vector>
    <graph>
      <point name="P">$v</point>
    </graph>
    <graph>
      <point extend="$P" name="Q" />
    </graph>
    `,
            });

            await test_point_from_math_input_copied(core, resolvePathToNodeIdx);
        },
    );

    async function test_invertible(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
        x_fixed = false,
    ) {
        async function check_items(x, y) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[0].tree,
            ).closeTo(x, 1e-12);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[1].tree,
            ).closeTo(y, 1e-12);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("m1")
                ].stateValues.value.evaluate_to_constant(),
            ).closeTo(x / 1.5, 1e-12);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .value.tree,
            ).closeTo(3, 1e-12);
            expect(
                stateVariables[await resolvePathToNodeIdx("y")].stateValues
                    .value.tree,
            ).closeTo(y, 1e-12);
        }

        await check_items(3, 1);

        // try to move point
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 7,
            y: -5,
            core,
        });
        if (x_fixed) {
            // x didn't change
            await check_items(3, -5);
        } else {
            // x did change
            await check_items(7, -5);
        }
    }

    it(
        "test invertible due to fixed",
        { tags: principle("INTERACTION-1.3", "point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P">
        (0.5<math name="m1">2</math><math name="m2" fixed>3</math>, <math name="y">1</math>)
    </point>
  </graph>
  `,
            });

            await test_invertible(core, resolvePathToNodeIdx);
        },
    );

    it(
        "test not invertible due to two non-fixed maths",
        { tags: principle("INTERACTION-2.2", "point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P">
        (0.5<math name="m1">2</math><math name="m2">3</math>, <math name="y">1</math>)
    </point>
  </graph>
  `,
            });

            await test_invertible(core, resolvePathToNodeIdx, true);
        },
    );

    async function test_2d_from_3d(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function check_items(x, y) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[0].tree,
            ).closeTo(x, 1e-12);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[1].tree,
            ).closeTo(y, 1e-12);
            expect(
                stateVariables[await resolvePathToNodeIdx("source")].stateValues
                    .xs[0].tree,
            ).eq("a");
            expect(
                stateVariables[await resolvePathToNodeIdx("source")].stateValues
                    .xs[1].tree,
            ).closeTo(x, 1e-12);
            expect(
                stateVariables[await resolvePathToNodeIdx("source")].stateValues
                    .xs[2].tree,
            ).closeTo(y, 1e-12);
        }

        // points are where they should be
        await check_items(2, 3);

        // move point P
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -4,
            y: -7,
            core,
        });
        await check_items(-4, -7);
    }

    it(
        "define 2D point from 3D point",
        {
            tags: principle(
                "point.coordinates",
                "point.properties",
                "point.drag",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
  <point name="P">
    ($source.y,$source.z)
  </point>
  </graph>

  <point name="source">
    (a,2,3)
  </point>
  `,
            });

            await test_2d_from_3d(core, resolvePathToNodeIdx);
        },
    );

    it(
        "define 2D point from 3D point, copying xj",
        { tags: principle("point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
  <point name="P">
    ($source.x2,$source.x3)
  </point>
  </graph>

  <point name="source">
    (a,2,3)
  </point>
  `,
            });

            await test_2d_from_3d(core, resolvePathToNodeIdx);
        },
    );

    it(
        "define 2D point from 3D point, separate coordinates",
        {
            tags: principle(
                "point.attributes",
                "point.properties",
                "point.drag",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P" x="$(source.y)" y = "$(source.z)" />
  </graph>

  <point name="source">
    (a,2,3)
  </point>
  `,
            });

            await test_2d_from_3d(core, resolvePathToNodeIdx);
        },
    );

    it(
        "define 2D point from double-copied 3D point, separate coordinates",
        {
            tags: principle(
                "point.attributes",
                "point.drag",
                "point.reference",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P" x="$(source3.y)" y = "$(source3.z)" />
  </graph>


  <point extend="$source" name="source2" />
  <math name="a">a</math>
  <point name="source" x="$a" y="2" z="3" />
  <point extend="$source2" name="source3" />
  `,
            });

            await test_2d_from_3d(core, resolvePathToNodeIdx);
        },
    );

    it(
        "point on graph that is copied in two ways",
        { tags: principle("point.reference") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph name="g1">
    <point name="P">(1,2)</point>
</graph>
<graph extend="$g1" name="g2" />
<graph>
    <point extend="$g1.P" name="P3" />
</graph>
  `,
            });

            async function check_items(x, y) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("g1.P")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([x, y]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("g2.P")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([x, y]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("P3")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([x, y]);
            }

            let x = 1,
                y = 2;
            await check_items(x, y);

            // move point 1 to (4,6)
            x = 4;
            y = 6;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g1.P"),
                x,
                y,
                core,
            });
            await check_items(x, y);

            // move point 2 to (-3,-7)
            x = -3;
            y = -7;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g2.P"),
                x,
                y,
                core,
            });
            await check_items(x, y);

            // move point 3 to (9,-2)
            x = 9;
            y = -2;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P3"),
                x,
                y,
                core,
            });
            await check_items(x, y);
        },
    );

    it(
        "point draggable but constrained to x = y^2/10",
        { tags: principle("point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P">
        ($y^2/10, <math name="y">1</math>)
    </point>
  </graph>
  `,
            });

            async function check_items(y) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[0].tree,
                ).eqls(me.fromText(`(${y})^2/10`).simplify().tree);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[1].tree,
                ).eq(y);
            }

            await check_items(1);

            // move point to (-9,6)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -9,
                y: 6,
                core,
            });
            await check_items(6);

            // move point to (9,-3)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 9,
                y: -3,
                core,
            });
            await check_items(-3);
        },
    );

    it(
        "point draggable but constrained to y = sin(x)",
        { tags: principle("point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P">
        (<math name="x">1</math>, sin($x))
    </point>
  </graph>
  `,
            });

            async function check_items(x) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[1].tree,
                ).eqls(["apply", "sin", x]);
            }

            await check_items(1);

            // move point1 to (-9,6)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -9,
                y: 6,
                core,
            });
            await check_items(-9);

            // move point1 to (9,-3)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 9,
                y: -3,
                core,
            });
            await check_items(9);
        },
    );

    it(
        "point reflected across line",
        { tags: principle("point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P1">(1,2)</point>
    <point name="P2">($P1.y, $P1.x)</point>
    <line draggable="false">x=y</line>
  </graph>
  `,
            });

            async function check_items(x, y) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[1].tree,
                ).eq(y);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                        .xs[0].tree,
                ).eq(y);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                        .xs[1].tree,
                ).eq(x);
            }

            await check_items(1, 2);

            // move point1 to (-9,6)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: -9,
                y: 6,
                core,
            });
            await check_items(-9, 6);

            // move point2 to (0,-3)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                x: 0,
                y: -3,
                core,
            });
            await check_items(-3, 0);
        },
    );

    it(
        "point not draggable",
        { tags: principle("INTERACTION-1.5", "point.fixed") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P" draggable="false">(1,2)</point>
  </graph>
  `,
            });

            let P = (await core.returnAllStateVariables(false, true))[
                await resolvePathToNodeIdx("P")
            ].stateValues;
            expect(P.xs.map((v) => v.tree)).eqls([1, 2]);

            // attempt to move point to (-9,6), but doesn't change
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -9,
                y: 6,
                core,
            });

            P = (await core.returnAllStateVariables(false, true))[
                await resolvePathToNodeIdx("P")
            ].stateValues;
            expect(P.xs.map((v) => v.tree)).eqls([1, 2]);
        },
    );

    it("point on line", { tags: principle("point.drag") }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <graph>
    <point name="P">($d,3-$d)</point>
  </graph>
  <math name="d">5</math>
  `,
        });

        let P = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("P")
        ].stateValues;
        expect(P.xs.map((v) => v.tree)).eqls([5, -2]);

        // move point to (8,8)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 8,
            y: 8,
            core,
        });
        P = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("P")
        ].stateValues;
        expect(P.xs.map((v) => v.tree)).eqls([8, -5]);
    });

    it(
        "points draggable even with complicated dependence",
        { tags: principle("point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P1">($P2.y,$a)</point>
    <point name="P2">(5,3)</point>
</graph>

<math name="a">$P2.x+1</math>
  `,
            });

            async function check_items(x, y) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                        .xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                        .xs[1].tree,
                ).eq(y);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
                ).eq(y);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[1].tree,
                ).eq(x + 1);
            }

            await check_items(5, 3);

            // move point 2 to (-4,-8)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                x: -4,
                y: -8,
                core,
            });
            await check_items(-4, -8);

            // move point 1 to (-9,10)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: -9,
                y: 10,
                core,
            });
            await check_items(9, -9);
        },
    );

    // The behavior of this test varies widely depending on update order
    // If we change the update order, then have to switch x and y
    // to get reasonable behavior.
    // Not a very robust test, but it at least will alert if we've
    // changed the order. (It's not clear which order is best, so not
    // necessarily bad if this test starts failing.)
    it(
        "points related through intermediate math",
        { tags: principle("INTERACTION-1.3", "INTERACTION-2.4", "point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
  <point name="P1">($P2.y,$a)</point>
  <point name="P2">(3-$d, $d)</point>
</graph>

<math name="a" simplify>$b+1</math>,
<math name="b" simplify>$P2.x$c</math>,
<math name="c" simplify fixed>$P2.y$d*0.01</math>,
<math name="d" simplify>5</math>
  `,
            });

            async function check_items(d) {
                const P2 = [3 - d, d];
                const c = P2[1] * d * 0.01;
                const b = P2[0] * c;
                const a = b + 1;
                const P1 = [P2[1], a];

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
                ).closeTo(P1[0], 1e-12);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[1].tree,
                ).closeTo(P1[1], 1e-12);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                        .xs[0].tree,
                ).closeTo(P2[0], 1e-12);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                        .xs[1].tree,
                ).closeTo(P2[1], 1e-12);
                expect(
                    stateVariables[await resolvePathToNodeIdx("d")].stateValues
                        .value.tree,
                ).closeTo(d, 1e-12);
                expect(
                    stateVariables[await resolvePathToNodeIdx("c")].stateValues
                        .value.tree,
                ).closeTo(c, 1e-12);
                expect(
                    stateVariables[await resolvePathToNodeIdx("b")].stateValues
                        .value.tree,
                ).closeTo(b, 1e-12);
                expect(
                    stateVariables[await resolvePathToNodeIdx("a")].stateValues
                        .value.tree,
                ).closeTo(a, 1e-12);
            }

            await check_items(5);

            // move point 2 along constrained line
            let d = -6;
            let P2 = [3 - d, d];

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                x: P2[0],
                y: P2[1],
                core,
            });
            await check_items(d);

            // move point 1 along constrained curve
            d = 7;
            P2 = [3 - d, d];
            let c = P2[1] * d * 0.01;
            let b = P2[0] * c;
            let a = b + 1;
            let P1 = [P2[1], a];

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: P1[0],
                y: P1[1],
                core,
            });
            await check_items(d);

            // move point2 to upper right
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                x: 9,
                y: 9,
                core,
            });
            d = -6;
            await check_items(d);

            // move point1 to upper left
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 4,
                y: -6,
                core,
            });
            d = 4;
            await check_items(d);
        },
    );

    it(
        "no dependence on update order",
        { tags: principle("INTERACTION-2.4", "point.drag") },
        async () => {
            let doenetML1 = `
<graph>
    <point name="P1">($P2.y, 3)</point>
    <point name="P2">($a,$a)</point>
</graph>

<number name="a">2</number>
  `;

            let doenetML2 = `
<graph>
    <point name="P1">($P2.x, 3)</point>
    <point name="P2">($a,$a)</point>
</graph>

<number name="a">3</number>
  `;

            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: doenetML1,
            });

            async function check_items(a, y) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const P1 =
                    stateVariables[await resolvePathToNodeIdx("P1")]
                        .stateValues;
                const P2 =
                    stateVariables[await resolvePathToNodeIdx("P2")]
                        .stateValues;
                expect(P1.xs[0].tree).closeTo(a, 1e-12);
                expect(P1.xs[1].tree).closeTo(y, 1e-12);
                expect(P2.xs[0].tree).closeTo(a, 1e-12);
                expect(P2.xs[1].tree).closeTo(a, 1e-12);
                expect(
                    stateVariables[await resolvePathToNodeIdx("a")].stateValues
                        .value,
                ).closeTo(a, 1e-12);
            }

            await check_items(2, 3);

            // point 2 is moveable, based on x component
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                x: -3,
                y: -7,
                core,
            });
            await check_items(-3, 3);

            // test zero as had a bug affect case when zero
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                x: 0,
                y: 5,
                core,
            });
            await check_items(0, 3);

            // point1 is free to move
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 9,
                y: -6,
                core,
            });
            await check_items(9, -6);

            // move to zero to make sure are testing the bug that occurred at zero
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 0,
                y: 0,
                core,
            });
            await check_items(0, 0);

            // Test other order
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: doenetML2,
            }));

            await check_items(3, 3);

            // point 2 is moveable, based on x component
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                x: -3,
                y: -7,
                core,
            });
            await check_items(-3, 3);

            // test zero as had a bug affect case when zero
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                x: 0,
                y: 5,
                core,
            });
            await check_items(0, 3);

            // point1 is free to move
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 9,
                y: -6,
                core,
            });
            await check_items(9, -6);

            // move to zero to make sure are testing the bug that occured at zero
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 0,
                y: 0,
                core,
            });
            await check_items(0, 0);
        },
    );

    async function test_constrained_to_grid(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
        dx = 1,
        dy = 1,
    ) {
        async function check_items(x, y) {
            const x2 = Math.round(x / dx) * dx;
            const y2 = Math.round(y / dy) * dy;
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[0].tree,
            ).eq(x2);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[1].tree,
            ).eq(y2);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .constraintUsed,
            ).eq(true);
        }

        await check_items(1, 2);

        // move point to (1.2,3.6)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1.2,
            y: 3.6,
            core,
        });
        await check_items(1.2, 3.6);

        // move point to (-9.8,-7.4)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -9.8,
            y: -7.4,
            core,
        });
        await check_items(-9.8, -7.4);

        // test bug with number in scientific notation
        // move point to (-1.3E-14,2.5E-12)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1.3e-14,
            y: 2.5e-12,
            core,
        });
        await check_items(-1.3e-14, 2.5e-12);
    }

    it(
        "point constrained to grid, default parameters",
        { tags: principle("point.constraints") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P" x="1" y="2">
        <constrainToGrid/>
    </point>
</graph>
  `,
            });

            await test_constrained_to_grid(core, resolvePathToNodeIdx);
        },
    );

    it(
        "point constrained to grid, default parameters, with sugared coordinates",
        { tags: principle("point.constraints") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P">
        (1,2)
        <constrainToGrid/>
    </point>
</graph>
  `,
            });

            await test_constrained_to_grid(core, resolvePathToNodeIdx);
        },
    );

    it(
        "point constrained to grid, non-integer grid",
        { tags: principle("point.constraints") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P" x="1" y="2">
        <constrainToGrid dx="1.04" dy="1.04"/>
    </point>
</graph>
  `,
            });

            await test_constrained_to_grid(
                core,
                resolvePathToNodeIdx,
                1.04,
                1.04,
            );
        },
    );

    it("point constrained to grid, default parameters, 3D", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <point name="P" x="1" y="2" z="3">
    <constrainToGrid/>
  </point>
  `,
        });

        async function check_items(x, y, z) {
            const x2 = Math.round(x);
            const y2 = Math.round(y);
            const z2 = Math.round(z);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[0].tree,
            ).eq(x2);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[1].tree,
            ).eq(y2);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[2].tree,
            ).eq(z2);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .constraintUsed,
            ).eq(true);
        }

        await check_items(1, 2, 3);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1.2,
            y: 3.6,
            z: 5.4,
            core,
        });
        await check_items(1.2, 3.6, 5.4);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -9.8,
            y: -7.4,
            z: -4.6,
            core,
        });
        await check_items(-9.8, -7.4, -4.6);

        // test bug with number in scientific notation
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1.3e-14,
            y: 2.5e-12,
            z: 7.1e-121,
            core,
        });
        await check_items(-1.3e-14, 2.5e-12, 7.1e-121);
    });

    it(
        "point constrained to two contradictory grids",
        { tags: principle("point.constraints", "point.drag-constrained") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>

  <point name="P" xs="1 3.1">
    <constrainToGrid dx="2" dy="2"/>
    <constrainToGrid dx="2" dy="2" xOffset="1" yOffset="1" />
  </point>

  </graph>

  `,
            });

            async function check_items(x, y) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[1].tree,
                ).eq(y);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .constraintUsed,
                ).eq(true);
            }

            // second constraint wins, but first constraint affects result
            await check_items(3, 5);

            // Unexpected results when moving since constraints applied twice

            // Note: the behavior isn't necessarily desired, but it is a consequence
            // of applying the constraints in the inverse direction, and then
            // again in the normal direction.
            // If one can find a way to avoid this strange behavior, we can change this test

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 3,
                y: 2.9,
                core,
            });
            await check_items(7, 5);
        },
    );

    it(
        "point constrained to grid and line",
        { tags: principle("point.constraints") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
  <line name="PhaseLine" equation="y=0" fixed styleNumber="3"/>
    <point name="P" x="-1.5" y="7.9">
      <constrainToGrid/>
      <constrainTo>$PhaseLine</constrainTo>
    </point>
  </graph>

  `,
            });

            async function check_items(x, y) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[1].tree,
                ).eq(y);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .constraintUsed,
                ).eq(true);
            }

            await check_items(-1, 0);

            // move point
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 8.5,
                y: -6.2,
                core,
            });
            await check_items(9, 0);
        },
    );

    async function test_constrained_to_graph(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
        buffer: number,
    ) {
        const buffer1 = 2 * 10 * buffer;
        const buffer2 = 2 * 20 * buffer;

        async function check_items(xs1: number[], xs2?: number[]) {
            if (xs2 === undefined) {
                xs2 = xs1;
            }
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("A")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls(xs1);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .constraintUsed,
            ).eq(true);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("B")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls(xs2);
            expect(
                stateVariables[await resolvePathToNodeIdx("B")].stateValues
                    .constraintUsed,
            ).eq(true);
        }

        await check_items([1, 2]);

        // move point A to (105,3)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 105,
            y: 3,
            core,
        });
        await check_items([10 - buffer1, 3]);

        // move point A to (-30,11)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -30,
            y: 11,
            core,
        });
        await check_items([-10 + buffer1, 10 - buffer1]);

        // move point A to (-3,1)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -3,
            y: 1,
            core,
        });
        await check_items([-3, 1]);

        // move point B to (-17,18)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("B"),
            x: -17,
            y: 18,
            core,
        });
        await check_items([-10 + buffer1, 10 - buffer1], [-17, 18]);

        // move point B to (56,-91)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("B"),
            x: 56,
            y: -91,
            core,
        });
        await check_items(
            [10 - buffer1, -10 + buffer1],
            [20 - buffer2, -20 + buffer2],
        );
    }

    it(
        "point constrained to graph",
        { tags: principle("point.constraints") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point x="1" y="2" name="A">
      <constrainToGraph/>
    </point>
    <point x="3" y="4" name="C">
      <constrainToGraph buffer="0.025" />
    </point>
  </graph>

  <graph xMin="-20" xMax="20" yMin="-20" yMax="20" >
    <point extend="$A" name="B" />
    <point extend="$C" name="D" />
  </graph>

  `,
            });

            await test_constrained_to_graph(core, resolvePathToNodeIdx, 0.01);
        },
    );

    it(
        "point constrained to graph 2",
        { tags: principle("point.constraints") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point x="1" y="2" name="A">
      <constrainToGraph buffer="0.025" />
    </point>
  </graph>

  <graph xMin="-20" xMax="20" yMin="-20" yMax="20" >
    <point extend="$A" name="B" />
  </graph>

  `,
            });

            await test_constrained_to_graph(core, resolvePathToNodeIdx, 0.025);
        },
    );

    it(
        "three points with one constrained to grid",
        { tags: principle("point.drag", "point.constraints") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="original">(1,2)</point>
    <point name="constrained" x="$(original.x)+1" y="$(original.y)+1" >
      <constrainToGrid/>
    </point>
    <point name="follower">
        ($constrained.x+1,
          $constrained.y+1)
    </point>
  </graph>
  `,
            });

            async function check_items(x, y) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("original")]
                        .stateValues.xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("original")]
                        .stateValues.xs[1].tree,
                ).eq(y);
                expect(
                    stateVariables[await resolvePathToNodeIdx("original")]
                        .stateValues.constraintUsed,
                ).eq(false);
                expect(
                    stateVariables[await resolvePathToNodeIdx("constrained")]
                        .stateValues.xs[0].tree,
                ).eq(Math.round(x + 1));
                expect(
                    stateVariables[await resolvePathToNodeIdx("constrained")]
                        .stateValues.xs[1].tree,
                ).eq(Math.round(y + 1));
                expect(
                    stateVariables[await resolvePathToNodeIdx("constrained")]
                        .stateValues.constraintUsed,
                ).eq(true);
                expect(
                    stateVariables[await resolvePathToNodeIdx("follower")]
                        .stateValues.xs[0].tree,
                ).eq(Math.round(x + 2));
                expect(
                    stateVariables[await resolvePathToNodeIdx("follower")]
                        .stateValues.xs[1].tree,
                ).eq(Math.round(y + 2));
                expect(
                    stateVariables[await resolvePathToNodeIdx("follower")]
                        .stateValues.constraintUsed,
                ).eq(false);
            }

            await check_items(1, 2);

            // move point1 to (1.2,3.6)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("original"),
                x: 1.2,
                y: 3.6,
                core,
            });
            await check_items(1.2, 3.6);

            // move point2 to (-3.4,6.7)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("constrained"),
                x: -3.4,
                y: 6.7,
                core,
            });
            await check_items(-4, 6);

            // move point3 to (5.3, -2.2)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("follower"),
                x: 5.3,
                y: -2.2,
                core,
            });
            await check_items(3, -4);
        },
    );

    it("points constrained to grid with dynamic parameters", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <mathInput name="dx"/>
  <mathInput name="dy"/>
  <mathInput name="xOffset"/>
  <mathInput name="yOffset"/>

  <graph>
    <point name="original">(1.2,3.6)</point>
    <point name="constrained" x="$(original.x)+1" y="$(original.y)+1">
      <constrainToGrid dx="$dx" dy="$dy" xOffset="$xOffset" yOffset="$yOffset" />
    </point>
    <point name="follower">
        ($constrained.x+1,
          $constrained.y+1)
    </point>
  </graph>
  `,
        });

        async function check_items({
            x,
            y,
            dx,
            dy,
            xOffset,
            yOffset,
        }: {
            x: number;
            y: number;
            dx?: number;
            dy?: number;
            xOffset?: number;
            yOffset?: number;
        }) {
            let x2 = x + 1;
            let y2 = y + 1;

            if (
                dx !== undefined &&
                dy !== undefined &&
                xOffset !== undefined &&
                yOffset !== undefined
            ) {
                x2 = Math.round((x2 - xOffset) / dx) * dx + xOffset;
                y2 = Math.round((y2 - yOffset) / dy) * dy + yOffset;
            }

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("original")]
                    .stateValues.xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("original")]
                    .stateValues.xs[1].tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("original")]
                    .stateValues.constraintUsed,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("constrained")]
                    .stateValues.xs[0].tree,
            ).eq(x2);
            expect(
                stateVariables[await resolvePathToNodeIdx("constrained")]
                    .stateValues.xs[1].tree,
            ).eq(y2);
            expect(
                stateVariables[await resolvePathToNodeIdx("constrained")]
                    .stateValues.constraintUsed,
            ).eq(dx !== undefined);
            expect(
                stateVariables[await resolvePathToNodeIdx("follower")]
                    .stateValues.xs[0].tree,
            ).eq(x2 + 1);
            expect(
                stateVariables[await resolvePathToNodeIdx("follower")]
                    .stateValues.xs[1].tree,
            ).eq(y2 + 1);
            expect(
                stateVariables[await resolvePathToNodeIdx("follower")]
                    .stateValues.constraintUsed,
            ).eq(false);
        }

        // no constraints with blanks
        await check_items({ x: 1.2, y: 3.6 });

        // constrain x and y to integers
        let dx = 1;
        let dy = 1;
        let xOffset = 0;
        let yOffset = 0;

        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("dx"),
            latex: dx.toString(),
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("dy"),
            latex: dy.toString(),
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("xOffset"),
            latex: xOffset.toString(),
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("yOffset"),
            latex: yOffset.toString(),
            core,
        });
        await check_items({ x: 1.2, y: 3.6, dx, dy, xOffset, yOffset });

        // move point2 to (5.3, -2.2)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("constrained"),
            x: 5.3,
            y: -2.2,
            core,
        });
        await check_items({ x: 4, y: -3, dx, dy, xOffset, yOffset });

        // change constraints
        dx = 3;
        dy = 0.5;
        xOffset = 1;
        yOffset = 0.1;

        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("dx"),
            latex: dx.toString(),
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("dy"),
            latex: dy.toString(),
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("xOffset"),
            latex: xOffset.toString(),
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("yOffset"),
            latex: yOffset.toString(),
            core,
        });
        await check_items({ x: 4, y: -3, dx, dy, xOffset, yOffset });

        // move point to (-2.2, -8.6)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("constrained"),
            x: -0.6,
            y: -8.6,
            core,
        });
        let x = Math.round((-0.6 - xOffset) / dx) * dx + xOffset - 1;
        let y = Math.round((-8.6 - yOffset) / dy) * dy + yOffset - 1;
        await check_items({ x, y, dx, dy, xOffset, yOffset });
    });

    async function test_attract_to_grid(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function check_items(
            x: number,
            y: number,
            constraintUsed: boolean,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[1].tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .constraintUsed,
            ).eq(constraintUsed);
        }

        await check_items(-7, 9, true);

        // move point to (1.1,3.6)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1.1,
            y: 3.6,
            core,
        });
        await check_items(1.1, 3.6, false);

        // move point to (1.1,3.9)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1.1,
            y: 3.9,
            core,
        });
        await check_items(1, 4, true);

        // test bug with number in scientific notation
        // move point to (-1.3E-14,2.5E-12)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1.3e-14,
            y: 2.5e-12,
            core,
        });
        await check_items(0, 0, true);
    }

    it(
        "point attracted to grid, default parameters",
        { tags: principle("point.attraction") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P" xs="-7.1 8.9">
        <attractToGrid/>
    </point>
</graph>
  `,
            });

            await test_attract_to_grid(core, resolvePathToNodeIdx);
        },
    );

    it("point attracted to grid, default parameters, 3D", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `

<graph>
    <point name="P" xs="-7.1 8.9 2.1">
        <attractToGrid/>
    </point>
</graph>
  `,
        });

        async function check_items(
            x: number,
            y: number,
            z: number,
            constraintUsed: boolean,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[1].tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[2].tree,
            ).eq(z);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .constraintUsed,
            ).eq(constraintUsed);
        }

        await check_items(-7, 9, 2, true);

        // move point to (1.1,3.9,5.4)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1.1,
            y: 3.9,
            z: 5.4,
            core,
        });
        await check_items(1.1, 3.9, 5.4, false);

        // move point to (1.1,3.9, 5.9)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 1.1,
            y: 3.9,
            z: 5.9,
            core,
        });
        await check_items(1, 4, 6, true);

        // test bug with number in scientific notation
        // move point to (-1.3E-14,2.5E-12,-2.3E-19)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -1.3e-14,
            y: 2.5e-12,
            z: -2.3e-19,
            core,
        });
        await check_items(0, 0, 0, true);
    });

    it(
        "point attracted to grid, including grid lines",
        { tags: principle("point.attraction") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P" xs="3.1 -3.4">
        <attractToGrid includeGridlines/>
    </point>
</graph>
  `,
            });

            async function check_items(
                x: number,
                y: number,
                constraintUsed: boolean,
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .xs[1].tree,
                ).eq(y);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .constraintUsed,
                ).eq(constraintUsed);
            }

            await check_items(3, -3.4, true);

            // move point to (1.3,3.9)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 1.3,
                y: 3.9,
                core,
            });
            await check_items(1.3, 4, true);

            // move point to (1.1,3.9)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 1.1,
                y: 3.9,
                core,
            });
            await check_items(1, 4, true);

            // move point to (1.3,3.7)
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 1.3,
                y: 3.7,
                core,
            });
            await check_items(1.3, 3.7, false);
        },
    );

    it("point attracted to grid with dynamic parameters", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<mathInput name="dx"/>
<mathInput name="dy"/>
<mathInput name="xOffset"/>
<mathInput name="yOffset"/>
<mathInput name="xThreshold"/>
<mathInput name="yThreshold"/>

<graph>
    <point name="P" xs="-7.1 8.9">
        <attractToGrid dx="$dx" dy="$dy" xOffset="$xOffset" yOffset="$yOffset" xThreshold="$xThreshold" yThreshold="$yThreshold" />
    </point>
</graph>

  `,
        });

        async function check_items(
            x: number,
            y: number,
            constraintUsed: boolean,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[1].tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .constraintUsed,
            ).eq(constraintUsed);
        }

        // no constraints with blanks
        await check_items(-7.1, 8.9, false);

        // constrain x and y to integers
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("dx"),
            latex: "1",
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("dy"),
            latex: "1",
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("xOffset"),
            latex: "0",
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("yOffset"),
            latex: "0",
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("xThreshold"),
            latex: "0.2",
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("yThreshold"),
            latex: "0.2",
            core,
        });
        await check_items(-7, 9, true);

        // change constraints
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("dx"),
            latex: "3",
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("dy"),
            latex: "0.5",
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("xOffset"),
            latex: "1",
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("yOffset"),
            latex: "0.1",
            core,
        });
        await check_items(-7.1, 8.9, false);

        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("xThreshold"),
            latex: "1.0",
            core,
        });
        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("yThreshold"),
            latex: "0.3",
            core,
        });
        await check_items(-8, 9.1, true);
    });

    it("point attracted to grid, dynamic including grid lines", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<p>include grid lines: <booleanInput name="includeGridLines" /></p>

<graph grid="3 3" xMin="-8.5" xMax="8.5" yMin="-8.5" yMax="8.5">
    <point name="P" xs="-3.5 6.6">
        <attractToGrid dx="3" dy="3" xThreshold="1" yThreshold="1" includeGridlines="$includeGridLines" />
    </point>
</graph>
  `,
        });

        async function check_items(
            x: number,
            y: number,
            constraintUsed: boolean,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .xs[1].tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .constraintUsed,
            ).eq(constraintUsed);
        }

        await check_items(-3, 6, true);

        // move point to (-8.5,-7.1)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -8.5,
            y: -7.1,
            core,
        });
        await check_items(-8.5, -7.1, false);

        // move point to (-8.5,-6.4)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -8.5,
            y: -6.4,
            core,
        });
        await check_items(-9, -6, true);

        // move point to (-3.2,7.5)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -3.2,
            y: 7.5,
            core,
        });
        await check_items(-3.2, 7.5, false);

        // start attracting to grid lines
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("includeGridLines"),
            core,
        });
        await check_items(-3, 7.5, true);

        // move point to (-8.5,-7.1)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -8.5,
            y: -7.1,
            core,
        });
        await check_items(-9, -7.1, true);

        // move point to (-8.5,-6.4)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -8.5,
            y: -6.4,
            core,
        });
        await check_items(-9, -6, true);

        // move point to (-4.2,7.5)
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -4.2,
            y: 7.5,
            core,
        });
        await check_items(-4.2, 7.5, false);
    });

    it(
        "point constrained to line",
        { tags: principle("point.constraints") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P1">(0,2)</point>
    <point name="P2">(2,0)</point>
    <line name="l" through="$P1 $P2"/>
    <point name="A" xs="-1 -5">
        <constrainTo>$l</constrainTo>
    </point>
</graph>
  `,
            });

            // point is on line
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[0].tree +
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .constraintUsed,
            ).eq(true);

            // move point
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("A"),
                x: 9,
                y: -3,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[0].tree +
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .constraintUsed,
            ).eq(true);

            // change line
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 3,
                y: 1,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[0].tree -
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .constraintUsed,
            ).eq(true);

            // move point
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("A"),
                x: 9,
                y: -3,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[0].tree -
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .constraintUsed,
            ).eq(true);
        },
    );

    it(
        "point attracted to line",
        { tags: principle("point.attraction") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P1">(0,2)</point>
    <point name="P2">(2,0)</point>
    <line name="l" through="$P1 $P2"/>
    <point name="A" xs="-1 -5">
        <attractTo>$l</attractTo>
    </point>
</graph>
  `,
            });

            // point is not on line
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[0].tree,
            ).eq(-1);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
            ).eq(-5);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .constraintUsed,
            ).eq(false);

            // move point near line
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("A"),
                x: 9.1,
                y: -6.8,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[0].tree +
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
            ).closeTo(2, 1e-14);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .constraintUsed,
            ).eq(true);

            // change line, point not on line
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 3,
                y: 1,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[0].tree +
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
            ).closeTo(2, 1e-14);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .constraintUsed,
            ).eq(false);

            // move point
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("A"),
                x: -5.1,
                y: -6.8,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[0].tree -
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
            ).closeTo(2, 1e-14);
            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .constraintUsed,
            ).eq(true);
        },
    );

    it(
        "point constrained to lines and points",
        { tags: principle("point.constraints") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <line name="l1" hide>y = x + 7</line>
    <line name="l2" hide>y = x - 3</line>
    <setup><sequence name="s" from="-10" to="10"/></setup>
    <repeat name="repeat" for="$s" valueName="n">
        <point hide>($n,$n+2)</point>
    </repeat>

    <point name="P1" xs="3 2">
        <constrainTo>$l1 $l2 $repeat</constrainTo>
    </point>
</graph>

  `,
            });

            // point is on line
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree -
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
            ).eq(-3);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(true);

            // move point to lower right
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 9,
                y: -5,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree -
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
            ).eq(-3);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(true);

            // move point near points
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 3.5,
                y: 5.5,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[0].tree,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree,
            ).eq(5);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(true);

            // move point to upper left
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: -9,
                y: 8,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree -
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
            ).eq(7);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(true);
        },
    );

    it(
        "point attracted to lines and points",
        { tags: principle("point.attraction") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <line name="l1" hide>y = x + 7</line>
    <line name="l2" hide>y = x - 3</line>
    <setup><sequence name="s" from="-10" to="10"/></setup>
    <repeat name="repeat" for="$s" valueName="n">
        <point hide>($n,$n+2)</point>
    </repeat>

    <point name="P1" xs="3 2">
        <attractTo threshold="1">$l1 $l2 $repeat</attractTo>
    </point>
</graph>
  `,
            });

            // point is in original location

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[0].tree,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(false);

            // point is on line
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 3.1,
                y: 0.5,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree -
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
            ).eq(-3);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(true);

            // move point to lower right
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 9,
                y: -5,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[0].tree,
            ).eq(9);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree,
            ).eq(-5);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(false);

            // move point near points
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: 3.1,
                y: 5.1,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[0].tree,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree,
            ).eq(5);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(true);

            // move point to upper left
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: -9,
                y: 8,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[0].tree,
            ).eq(-9);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree,
            ).eq(8);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(false);

            // move point near upper line
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: -8.8,
                y: -2.3,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree -
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
            ).eq(7);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .constraintUsed,
            ).eq(true);
        },
    );

    it("point constrained to union of lines and grid", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph>
    <line name="l1">x+y=0</line>
    <line name="l2">x=y</line>
    <line name="l3">x=2y+8</line>
    <line name="l4">x=-2y-8</line>
    <point name="A" xs="7 3">
        <constraintUnion>
            <constrainTo>$l1</constrainTo>
            <constrainTo>$l2$l3</constrainTo>
            <constrainTo>$l4</constrainTo>
            <constrainToGrid dx="2" dy="2"/>
        </constraintUnion>
    </point>
</graph>
  `,
        });

        // point on grid
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(4, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x+y=0
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -7.1,
            y: 8.2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=y
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 7.1,
            y: 8.2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 3.5,
            y: -2.5,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -3.5,
            y: -2.5,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);
    });

    it("point attracted to union of lines and grid", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph>
    <line name="l1">x+y=0</line>
    <line name="l2">x=y</line>
    <line name="l3">x=2y+8</line>
    <line name="l4">x=-2y-8</line>
    <point name="A" xs="7 3">
        <attractToConstraint>
            <constraintUnion>
                <constrainTo>$l1</constrainTo>
                <constrainTo>$l2$l3</constrainTo>
                <constrainTo>$l4</constrainTo>
                <constrainToGrid dx="2" dy="2"/>
            </constraintUnion>
        </attractToConstraint>
    </point>
</graph>
  `,
        });

        // point in original location
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(7, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(false);

        // move point near grid
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 0.2,
            y: -1.8,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-2, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move not close enough to line x+y=0
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -7.1,
            y: 8.2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(-7.1, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(8.2, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(false);

        // move close enough to line x+y=0
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -7.5,
            y: 7.8,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move not close enough to line x=y
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 7.1,
            y: 8.2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(7.1, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(8.2, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(false);

        // move close enough to line x=y
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 7.5,
            y: 7.8,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 3.5,
            y: -2.5,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -3.5,
            y: -2.5,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);
    });

    it("point attracted to union of lines and intersections", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph>
    <line name="l1">x+y=0</line>
    <line name="l2">x=y</line>
    <line name="l3">x=2y+8</line>
    <line name="l4">x=-2y-8</line>
    <point name="A" xs="7 3">
        <attractTo>$l1 $l2 $l3 $l4</attractTo>
        <attractTo>
            <intersection>$l1$l2</intersection>
            <intersection>$l1$l3</intersection>
            <intersection>$l1$l4</intersection>
            <intersection>$l2$l3</intersection>
            <intersection>$l2$l4</intersection>
            <intersection>$l3$l4</intersection>
        </attractTo>
    </point>
</graph>
  `,
        });

        // point in original location
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(7, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(false);

        // move not close enough to line x+y=0
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -7.1,
            y: 8.2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(-7.1, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(8.2, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(false);

        // move close enough to line x+y=0
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -7.5,
            y: 7.8,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move not close enough to line x=y
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 7.1,
            y: 8.2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(7.1, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(8.2, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(false);

        // move close enough to line x=y
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 7.5,
            y: 7.8,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 3.5,
            y: -2.5,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -3.5,
            y: -2.5,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=y
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -0.2,
            y: 0.1,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 2.6,
            y: -2.7,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 7.9,
            y: -8.2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x=y and x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -8.1,
            y: -7.8,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -2.5,
            y: -2.7,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(-8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x=2y+8 and x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 0.2,
            y: -3.9,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-4, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);
    });

    it("point constrained to union of lines and attracted to intersections", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph>
    <line name="l1">x+y=0</line>
    <line name="l2">x=y</line>
    <line name="l3">x=2y+8</line>
    <line name="l4">x=-2y-8</line>
    <point name="A" xs="7 3">
        <constrainTo>$l1 $l2 $l3 $l4</constrainTo>
        <attractTo>
            <intersection>$l1$l2</intersection>
            <intersection>$l1$l3</intersection>
            <intersection>$l1$l4</intersection>
            <intersection>$l2$l3</intersection>
            <intersection>$l2$l4</intersection>
            <intersection>$l3$l4</intersection>
        </attractTo>
    </point>
</graph>
  `,
        });

        // on x=y
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // attract to line x+y=0
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -7.1,
            y: 10,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 10,
            y: -3,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -10,
            y: -3,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=y
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -0.2,
            y: 0.1,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 2.6,
            y: -2.7,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 7.9,
            y: -8.2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x=y and x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -8.1,
            y: -7.8,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x=y and x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -2.5,
            y: -2.7,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(-8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x=2y+8 and x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 0.2,
            y: -3.9,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-4, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);
    });

    it("point constrained to union of lines and attracted to intersections", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph>
    <line name="l1">x+y=0</line>
    <line name="l2">x=y</line>
    <line name="l3">x=2y+8</line>
    <line name="l4">x=-2y-8</line>
    <point name="A" xs="7 3">
        <constrainTo>$l1 $l2 $l3 $l4</constrainTo>
        <attractTo>
            <intersection>$l1$l2</intersection>
            <intersection>$l1$l3</intersection>
            <intersection>$l1$l4</intersection>
            <intersection>$l2$l3</intersection>
            <intersection>$l2$l4</intersection>
            <intersection>$l3$l4</intersection>
        </attractTo>
    </point>
</graph>
  `,
        });

        // on x=y
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // attract to line x+y=0
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -7.1,
            y: 10,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .xs[1].tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 10,
            y: -3,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree -
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near line x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -10,
            y: -3,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree +
                2 *
                    stateVariables[await resolvePathToNodeIdx("A")].stateValues
                        .xs[1].tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=y
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -0.2,
            y: 0.1,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 2.6,
            y: -2.7,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x+y=0 and x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 7.9,
            y: -8.2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x=y and x=2y+8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -8.1,
            y: -7.8,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x=y and x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: -2.5,
            y: -2.7,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(-8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-8 / 3, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);

        // move near intersection of x=2y+8 and x=-2y-8
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: 0.2,
            y: -3.9,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[0]
                .tree,
        ).closeTo(0, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues.xs[1]
                .tree,
        ).closeTo(-4, 1e-12);
        expect(
            stateVariables[await resolvePathToNodeIdx("A")].stateValues
                .constraintUsed,
        ).eq(true);
    });

    // gap not so relevant any more with new sugar, but test still works
    it(
        "sugar coords with defining gap",
        { tags: principle("LISTS-1.7") },
        async () => {
            // A list written beside other values in a coordinate is a list in a
            // math outside brackets, a type mismatch for every count (LISTS-1.7, PR F decisions of #2509): a blank with `doenet-w0203`, which
            // the number of its items doesn't change.
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <mathInput name="n"/>

  <graph>
    <point name="P">(<math>5</math><sequence name="seq" from="2" to="$n" /><math>1</math>,4 )</point>
  </graph>
    `,
            });

            async function xs() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[
                    await resolvePathToNodeIdx("P")
                ].stateValues.xs.map((x: any) => x.tree);
            }
            expect(await xs()).eqls([["*", 5, "＿", 1], 4]);
            expect(
                core
                    .core!.diagnostics.filter(
                        (diagnostic: any) => diagnostic.type === "warning",
                    )
                    .map((diagnostic: any) => diagnostic.code),
            ).eqls(["doenet-w0203"]);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            expect(await xs()).eqls([["*", 5, "＿", 1], 4]);
        },
    );

    async function test_reciprocal_points(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function check_items(x: number, y: number) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree,
            ).eq(y);

            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .xs[0].tree,
            ).eq(y);
            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .xs[1].tree,
            ).eq(x);
        }

        let x = 1,
            y = 2;
        await check_items(x, y);

        // move point 1
        x = -4;
        y = 9;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P1"),
            x,
            y,
            core,
        });
        await check_items(x, y);

        // move point 2
        x = 5;
        y = -7;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P2"),
            x: y,
            y: x,
            core,
        });
        await check_items(x, y);
    }

    it("copying via x1 and x2", { tags: principle("point.drag") }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <graph>
    <point name="P1">(1,2)</point>
    <point name="P2">($P1.x2, $P1.x1)</point>
  </graph>
    `,
        });

        await test_reciprocal_points(core, resolvePathToNodeIdx);
    });

    it("updating via point children", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph>
    <point name="p1"><point name="p2">(1,2)</point></point>
</graph>

<graph>
    <point name="p3"><point extend="$p1" name="p4" /></point>
</graph>

<graph>
    <point name="p5"><point extend="$p2" name="p6" /></point>
</graph>

<graph>
    <point name="p7"><point extend="$p4" name="p8" /></point>
</graph>
  `,
        });

        let points = [
            await resolvePathToNodeIdx("p1"),
            await resolvePathToNodeIdx("p2"),
            await resolvePathToNodeIdx("p3"),
            await resolvePathToNodeIdx("p4"),
            await resolvePathToNodeIdx("p5"),
            await resolvePathToNodeIdx("p6"),
            await resolvePathToNodeIdx("p7"),
            await resolvePathToNodeIdx("p8"),
        ];
        let xs = [-10, 6, -4, 2, -9, -5, -2, 4];
        let ys = [8, 3, -3, -2, -6, 5, -9, 0];

        // initial positions

        let stateVariables = await core.returnAllStateVariables(false, true);
        let x = 1;
        let y = 2;
        for (let point of points) {
            expect(stateVariables[point].stateValues.xs[0].tree).eq(x);
            expect(stateVariables[point].stateValues.xs[1].tree).eq(y);
        }

        // move each point in turn
        for (let i = 0; i < 8; i++) {
            let x = xs[i];
            let y = ys[i];

            await movePoint({ componentIdx: points[i], x, y, core });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (let point of points) {
                expect(stateVariables[point].stateValues.xs[0].tree).eq(x);
                expect(stateVariables[point].stateValues.xs[1].tree).eq(y);
            }
        }
    });

    it(
        "combining different components through copies",
        { tags: principle("point.attributes", "point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P1">(1,2)</point>
    <point extend="$P1" name="pa" />
    <point extend="$P1" name="pb" />
    <point name="P2" x = "$pa.y" y="$pb.x" />
  </graph>
  `,
            });

            await test_reciprocal_points(core, resolvePathToNodeIdx);
        },
    );

    it(
        "copy prop of copies",
        { tags: principle("point.properties", "point.reference") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <math extend="$p1a.y" name="p1ay" />

    <graph>
      <point extend="$p1" name="p1a" />
    </graph>
    
    <graph>
      <point name="p1" x="3" y="7" />
    </graph>

  `,
            });

            async function check_items(x: number, y: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                        .xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                        .xs[1].tree,
                ).eq(y);

                expect(
                    stateVariables[await resolvePathToNodeIdx("p1a")]
                        .stateValues.xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p1a")]
                        .stateValues.xs[1].tree,
                ).eq(y);

                expect(
                    stateVariables[await resolvePathToNodeIdx("p1ay")]
                        .stateValues.value.tree,
                ).eq(y);
            }

            // initial values
            let x = 3;
            let y = 7;
            await check_items(x, y);

            // move point 1
            x = -3;
            y = 5;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("p1"),
                x,
                y,
                core,
            });
            await check_items(x, y);

            // move point 2
            x = 7;
            y = 9;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("p1a"),
                x,
                y,
                core,
            });
            await check_items(x, y);
        },
    );

    it("nested copies", { tags: principle("point.reference") }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <graph>
    <point extend="$p1a" name="p1b" />
  </graph>
  
  <graph>
    <point extend="$p1" name="p1a" />
  </graph>
  
  <graph>
    <point name="p1" x="3" y="7"/>
  </graph>
  `,
        });

        async function check_items(x: number, y: number) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .xs[1].tree,
            ).eq(y);

            expect(
                stateVariables[await resolvePathToNodeIdx("p1a")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("p1a")].stateValues
                    .xs[1].tree,
            ).eq(y);

            expect(
                stateVariables[await resolvePathToNodeIdx("p1b")].stateValues
                    .xs[0].tree,
            ).eq(x);
            expect(
                stateVariables[await resolvePathToNodeIdx("p1b")].stateValues
                    .xs[1].tree,
            ).eq(y);
        }

        // initial values
        let x = 3;
        let y = 7;
        await check_items(x, y);

        // move point 1
        x = -3;
        y = 5;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("p1"),
            x,
            y,
            core,
        });
        await check_items(x, y);

        // move point 2
        x = 7;
        y = 9;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("p1a"),
            x,
            y,
            core,
        });
        await check_items(x, y);

        // move point 3
        x = -4;
        y = 0;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("p1b"),
            x,
            y,
            core,
        });
        await check_items(x, y);
    });

    it(
        "points depending on each other",
        { tags: principle("point.written-from-each-other") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P1" x="$(P2.y)" y="2" />
    <point name="P2" x="$(P1.y)" y="1" />
</graph>

`,
            });

            await test_reciprocal_points(core, resolvePathToNodeIdx);
        },
    );

    it(
        "points depending on each other 2",
        { tags: principle("point.written-from-each-other") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P1">($P2.y, 2)</point>
    <point name="P2">($P1.y, 1)</point>
</graph>
  `,
            });

            await test_reciprocal_points(core, resolvePathToNodeIdx);
        },
    );

    it(
        "points depending on each other through intermediaries",
        { tags: principle("point.written-from-each-other") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P1" x="$(P2a.y)" y="2" />
    <point name="P2" x="$(P1a.y)" y="1" />
</graph>
  
<graph>
    <point extend="$P1" name="P1a" />
    <point extend="$P2" name="P2a" />
</graph>

  `,
            });

            await test_reciprocal_points(core, resolvePathToNodeIdx);
        },
    );

    it(
        "points depending on each other through intermediaries 2",
        { tags: principle("point.written-from-each-other") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P1">($P2a.y, 2)</point>
    <point name="P2">($P1a.y, 1)</point>
</graph>
  
<graph>
    <point name="P1a" extend="$P1" />
    <point name="P2a" extend="$P2" />
</graph>


  `,
            });

            await test_reciprocal_points(core, resolvePathToNodeIdx);
        },
    );

    it(
        "points depending on each other, one using coords",
        { tags: principle("point.written-from-each-other") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P1" coords="($(P2.y), 2)" />
    <point name="P2" x="$(P1.y)" y="1" />
</graph>


  `,
            });

            await test_reciprocal_points(core, resolvePathToNodeIdx);
        },
    );

    it(
        "points depending on themselves",
        { tags: principle("point.written-from-each-other") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
    <point name="P1">(3, 2$P1.x+1)</point>
    <point name="P2">(2$P2.y+1, 3)</point>
</graph>
  `,
            });

            async function check_items(x1: number, y2: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const y1 = 2 * x1 + 1;
                const x2 = 2 * y2 + 1;

                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
                ).eq(x1);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[1].tree,
                ).eq(y1);

                expect(
                    stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                        .xs[0].tree,
                ).eq(x2);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                        .xs[1].tree,
                ).eq(y2);
            }

            // initial values
            await check_items(3, 3);

            // move points
            let x1 = -3;
            let y1try = 5;

            let x2 = 9;
            let y2try = -7;

            let y2 = (x2 - 1) / 2;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x: x1,
                y: y1try,
                core,
            });
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P2"),
                x: x2,
                y: y2try,
                core,
            });

            await check_items(x1, y2);
        },
    );

    it("points depending original graph axis limit", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <graph name="graph1">
    <setup><number extend="$graph1.yMax" fixed="true" name="yMaxFixed" /></setup>
    <point name="P1" x="3" y="$yMaxFixed" />
    <point name="P2">
      (<number extend="$graph1.xMin" fixed="true" />,5)
    </point>
  </graph>

  `,
        });

        async function check_items(x1: number, y2: number) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[0].tree,
            ).eq(x1);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree,
            ).eq(10);

            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .xs[0].tree,
            ).eq(-10);
            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .xs[1].tree,
            ).eq(y2);
        }

        // initial values
        await check_items(3, 5);

        // move points
        let x1 = 1;
        let y1 = 5;
        let x2 = 8;
        let y2 = -3;

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P1"),
            x: x1,
            y: y1,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P2"),
            x: x2,
            y: y2,
            core,
        });
        await check_items(x1, y2);
    });

    async function test_label_points_other_coords(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
        math_in_labels?: boolean,
    ) {
        async function check_items(
            x1: number,
            y1: number,
            x2: number,
            y2: number,
        ) {
            let x1round = me.fromAst(x1).round_numbers_to_precision(3);
            let y1round = me.fromAst(y1).round_numbers_to_precision(3);
            let x2round = me.fromAst(x2).round_numbers_to_precision(3);
            let y2round = me.fromAst(y2).round_numbers_to_precision(3);

            let label1: string, label2: string;

            if (math_in_labels) {
                label1 = `\\(${x1round}\\), \\(${x2round}\\)`;
                label2 = `\\(${y1round}\\), \\(${y2round}\\)`;
            } else {
                label1 = `${x1round}, ${x2round}`;
                label2 = `${y1round}, ${y2round}`;
            }

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[0].tree,
            ).eq(x1);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .xs[1].tree,
            ).eq(y1);

            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .xs[0].tree,
            ).eq(x2);
            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .xs[1].tree,
            ).eq(y2);

            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .label,
            ).eq(label1);
            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .label,
            ).eq(label2);
        }

        // initial values
        let x1 = 1;
        let y1 = 2;
        let x2 = 3;
        let y2 = 4;

        await check_items(x1, y1, x2, y2);

        // move points
        x1 = 1;
        y1 = 5;
        x2 = 8;
        y2 = -3;

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P1"),
            x: x1,
            y: y1,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P2"),
            x: x2,
            y: y2,
            core,
        });
        await check_items(x1, y1, x2, y2);

        // move points to fractional coordinates
        x1 = 3.12552502;
        y1 = -3.4815436398;
        x2 = 0.36193540738;
        y2 = 7.813395519475;

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P1"),
            x: x1,
            y: y1,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P2"),
            x: x2,
            y: y2,
            core,
        });
        await check_items(x1, y1, x2, y2);
    }

    it(
        "label points by combining coordinates with other point",
        { tags: principle("point.label") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P1">
      <label><text>$P1.x, $P2.x</text></label>
      (1,2)
    </point>
    <point name="P2">
      (3,4)
      <label><text>$P1.y, $P2.y</text></label>
    </point>
  </graph>

  <p>Label 1: $P1.label</p>
  <p>Label 2: $P2.label</p>
  `,
            });

            await test_label_points_other_coords(core, resolvePathToNodeIdx);
        },
    );

    it(
        "label points by combining coordinates with other point 2",
        { tags: principle("point.label") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <graph>
    <point name="P1">
      <label>$P1.x, $P2.x</label>
      (1,2)
    </point>
    <point name="P2">
      (3,4)
      <label>$P1.y, $P2.y</label>
    </point>
  </graph>

  <p>Label 1: $P1.label</p>
  <p>Label 2: $P2.label</p>
  `,
            });

            await test_label_points_other_coords(
                core,
                resolvePathToNodeIdx,
                true,
            );
        },
    );

    it(
        "update point with constraints",
        { tags: principle("point.drag", "point.attraction") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <math hide name="fixed0" fixed>0</math>
    <graph>
      <point name="P1" x="-4" y="1">
        <attractTo><point>(1,-7)</point></attractTo>
      </point>
      <point name="P3" x="$(P1.x)" y="$fixed0" />
      <point name="P4" y="$(P1.y)" x="$fixed0" />
    </graph>

  `,
            });

            async function check_items(x: number, y: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                        .xs[1].tree,
                ).eq(y);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P3")].stateValues
                        .xs[0].tree,
                ).eq(x);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P3")].stateValues
                        .xs[1].tree,
                ).eq(0);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P4")].stateValues
                        .xs[0].tree,
                ).eq(0);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P4")].stateValues
                        .xs[1].tree,
                ).eq(y);
            }

            let x = -4;
            let y = 1;
            await check_items(x, y);

            // move first point
            x = 3;
            y = -2;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P1"),
                x,
                y,
                core,
            });
            await check_items(x, y);

            // move x-axis point
            x = 9;
            y = -2;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P3"),
                x,
                y: -3,
                core,
            });
            await check_items(x, y);

            // move y-axis point
            x = 9;
            y = -7.1;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P4"),
                x: -10,
                y: y,
                core,
            });
            await check_items(x, y);

            // move near attractor
            x = 1;
            y = -7;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P3"),
                x: 0.9,
                y: 6,
                core,
            });
            await check_items(x, y);

            // move again near attractor to make sure doesn't change
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P3"),
                x: 1.1,
                y: 7,
                core,
            });
            await check_items(x, y);
        },
    );

    it(
        "change point dimensions",
        {
            tags: [
                ...principle("INTERACTION-1.1", "INTERACTION-1.6"),
                "internal",
            ],
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p>Specify point coordinates: <mathInput name="originalCoords" /></p>

    <section name="thePoints"><title>The points</title>
    <p>The point: <point name="point1" coords="$originalCoords"/></p>
    <p>The point copied: <point extend="$point1" name="point2" /></p>
    <p>The point copied again: <point name="point3" extend="$point2"/></p>
    </section>

    <section><title>From point 1</title>
    <p>Number of dimensions: <number name="numDimensions1" extend="$point1.numDimensions" /></p>
    <p name="p1x">x-coordinate: $point1.x1</p>
    <p name="p1y">y-coordinate: $point1.x2</p>
    <p name="p1z">z-coordinate: $point1.x3</p>
    <p name="p1all">All individual coordinates: $point1.xs</p>
    <p>Coordinates: <coords extend="$point1.coords" name="coords1" /></p>
    </section>

    <section><title>From point 2</title>
    <p>Number of dimensions: <number name="numDimensions2" extend="$point2.numDimensions" /></p>
    <p name="p2x">x-coordinate: $point2.x1</p>
    <p name="p2y">y-coordinate: $point2.x2</p>
    <p name="p2z">z-coordinate: $point2.x3</p>
    <p name="p2all">All individual coordinates: $point2.xs</p>
    <p>Coordinates: <coords extend="$point2.coords" name="coords2" /></p>
    </section>

    <section><title>From point 3</title>
    <p>Number of dimensions: <number name="numDimensions3" extend="$point3.numDimensions" /></p>
    <p name="p3x">x-coordinate: $point3.x1</p>
    <p name="p3y">y-coordinate: $point3.x2</p>
    <p name="p3z">z-coordinate: $point3.x3</p>
    <p name="p3all">All individual coordinates: $point3.xs</p>
    <p>Coordinates: <coords extend="$point3.coords" name="coords3" /></p>
    </section>

    <section><title>For point 1</title>
    <p>Change coords: <mathInput name="coords1b" bindValueTo="$(point1.coords)" /></p>
    <p>Change x-coordinate: <mathInput name="point1x1b" bindValueTo="$(point1.x1)" /></p>
    <p>Change y-coordinate: <mathInput name="point1x2b" bindValueTo="$(point1.x2)" /></p>
    <p>Change z-coordinate: <mathInput name="point1x3b" bindValueTo="$(point1.x3)" /></p>    
    </section>

    <section><title>For point 2</title>
    <p>Change coords: <mathInput name="coords2b" bindValueTo="$(point2.coords)" /></p>
    <p>Change x-coordinate: <mathInput name="point2x1b" bindValueTo="$(point2.x1)" /></p>
    <p>Change y-coordinate: <mathInput name="point2x2b" bindValueTo="$(point2.x2)" /></p>
    <p>Change z-coordinate: <mathInput name="point2x3b" bindValueTo="$(point2.x3)" /></p>    
    </section>

    <section><title>For point 3</title>
    <p>Change coords: <mathInput name="coords3b" bindValueTo="$(point3.coords)" /></p>
    <p>Change x-coordinate: <mathInput name="point3x1b" bindValueTo="$(point3.x1)" /></p>
    <p>Change y-coordinate: <mathInput name="point3x2b" bindValueTo="$(point3.x2)" /></p>
    <p>Change z-coordinate: <mathInput name="point3x3b" bindValueTo="$(point3.x3)" /></p>    
    </section>

    <section><title>collecting</title>
      <setup>
        <collect componentType="point" from="$thePoints" name="colAllPoints" />
      </setup>
    <p name="pAllX">x-coordinates: <mathList><repeat for="$colAllPoints" valueName="cItem">$cItem.x1</repeat></mathList></p>
    <p name="pAllY">y-coordinates: <mathList><repeat for="$colAllPoints" valueName="cItem">$cItem.x2</repeat></mathList></p>
    <p name="pAllZ">z-coordinates: <mathList><repeat for="$colAllPoints" valueName="cItem">$cItem.x3</repeat></mathList></p>
    <p name="pAllAll">All individual coordinates: <mathList><repeat for="$colAllPoints" valueName="cItem">$cItem.xs</repeat></mathList></p>
    <p>Coordinates: <mathList name="coordsAll"><repeat for="$colAllPoints" valueName="cItem">$cItem.coords</repeat></mathList></p>
    </section>

    <section><title>Extracting from point 3</title>
    <p name="p3ex">x-coordinate: $point3.x1</p>
    <p name="p3ey">y-coordinate: $point3.x2</p>
    <p name="p3ez">z-coordinate: $point3.x3</p>
    <p name="p3eall">All individual coordinates: $point3.xs</p>
    <p>Coordinates: <math extend="$point3.coords" name="coords3e" /></p>
    </section>
 
  `,
            });

            async function check_items(xs: any[]) {
                let nDim = xs.length;

                let xString = xs.map((v) =>
                    superSubscriptsToUnicode(me.fromAst(v).toString()),
                );
                let coordsString = xString.join(", ");
                if (nDim > 1) {
                    coordsString = `(${coordsString})`;
                }

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                for (let i = 1; i <= 3; i++) {
                    let point =
                        stateVariables[await resolvePathToNodeIdx(`point${i}`)]
                            .stateValues;
                    expect(point.numDimensions).eq(nDim);
                    expect(point.xs.map((v) => v.tree)).eqls(xs);

                    expect(point.x1.tree).eqls(xs[0]);
                    if (nDim > 1) {
                        expect(point.x2.tree).eqls(xs[1]);
                    } else {
                        expect(point.x2).eq(undefined);
                    }
                    if (nDim > 2) {
                        expect(point.x3.tree).eqls(xs[2]);
                    } else {
                        expect(point.x3).eq(undefined);
                    }

                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(`numDimensions${i}`)
                        ].stateValues.value,
                    ).eq(nDim);

                    expect(
                        (
                            await componentOrListEntry(
                                core,
                                stateVariables,
                                resolvePathToNodeIdx,
                                `coordsAll[${i}]`,
                            )
                        ).stateValues.text,
                    ).eq(coordsString);
                }

                for (let i of ["1", "2", "3", "3e"]) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`p${i}x`)]
                            .stateValues.text,
                    ).eq(`x-coordinate: ${xString[0]}`);
                    if (nDim > 1) {
                        expect(
                            stateVariables[await resolvePathToNodeIdx(`p${i}y`)]
                                .stateValues.text,
                        ).eq(`y-coordinate: ${xString[1]}`);
                    } else {
                        expect(
                            stateVariables[await resolvePathToNodeIdx(`p${i}y`)]
                                .stateValues.text,
                        ).eq(`y-coordinate: ＿`);
                    }
                    if (nDim > 2) {
                        expect(
                            stateVariables[await resolvePathToNodeIdx(`p${i}z`)]
                                .stateValues.text,
                        ).eq(`z-coordinate: ${xString[2]}`);
                    } else {
                        expect(
                            stateVariables[await resolvePathToNodeIdx(`p${i}z`)]
                                .stateValues.text,
                        ).eq(`z-coordinate: ＿`);
                    }

                    expect(
                        stateVariables[await resolvePathToNodeIdx(`p${i}all`)]
                            .stateValues.text,
                    ).eq(`All individual coordinates: ${xString.join(", ")}`);

                    expect(
                        stateVariables[await resolvePathToNodeIdx(`coords${i}`)]
                            .stateValues.text,
                    ).eq(coordsString);
                }

                expect(
                    stateVariables[await resolvePathToNodeIdx(`pAllX`)]
                        .stateValues.text,
                ).eq(`x-coordinates: ${Array(3).fill(xString[0]).join(", ")}`);
                if (nDim > 1) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`pAllY`)]
                            .stateValues.text,
                    ).eq(
                        `y-coordinates: ${Array(3).fill(xString[1]).join(", ")}`,
                    );
                } else {
                    // Collected as a list of points, which share one number of
                    // dimensions, a coordinate past them is blank (#2162).
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`pAllY`)]
                            .stateValues.text,
                    ).eq(`y-coordinates: ${Array(3).fill("＿").join(", ")}`);
                }
                if (nDim > 2) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`pAllZ`)]
                            .stateValues.text,
                    ).eq(
                        `z-coordinates: ${Array(3).fill(xString[2]).join(", ")}`,
                    );
                } else {
                    // Collected as a list of points, which share one number of
                    // dimensions, a coordinate past them is blank (#2162).
                    expect(
                        stateVariables[await resolvePathToNodeIdx(`pAllZ`)]
                            .stateValues.text,
                    ).eq(`z-coordinates: ${Array(3).fill("＿").join(", ")}`);
                }

                expect(
                    stateVariables[await resolvePathToNodeIdx(`pAllAll`)]
                        .stateValues.text,
                ).eq(
                    `All individual coordinates: ${Array(3).fill(xString.join(", ")).join(", ")}`,
                );
            }

            await check_items(["＿"]);

            // Create 2D point
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("originalCoords"),
                latex: "(a,b)",
                core,
            });

            await check_items(["a", "b"]);

            // Back to 1D point
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("originalCoords"),
                latex: "q",
                core,
            });

            await check_items(["q"]);

            // Create 3D point
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("originalCoords"),
                latex: "\\langle 2x,u/v,w^2\\rangle ",
                core,
            });

            await check_items([
                ["*", 2, "x"],
                ["/", "u", "v"],
                ["^", "w", 2],
            ]);

            // change the coordinates from point 1 coords
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords1b"),
                latex: "(7,8,9)",
                core,
            });

            await check_items([7, 8, 9]);

            // change the coordinates from point 2 coords
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords2b"),
                latex: "\\langle i,j,k\\rangle ",
                core,
            });

            await check_items(["i", "j", "k"]);

            // change the coordinates from point 3 coords
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords3b"),
                latex: "(l,m,n)",
                core,
            });

            await check_items(["l", "m", "n"]);

            // change the coordinates from point 1 individual components
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("point1x1b"),
                latex: "r",
                core,
            });
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("point1x2b"),
                latex: "s",
                core,
            });
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("point1x3b"),
                latex: "t",
                core,
            });

            await check_items(["r", "s", "t"]);

            // change the coordinates from point 2 individual components
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("point2x1b"),
                latex: "f",
                core,
            });
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("point2x2b"),
                latex: "g",
                core,
            });
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("point2x3b"),
                latex: "h",
                core,
            });

            await check_items(["f", "g", "h"]);

            // change the coordinates from point 3 individual components
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("point3x1b"),
                latex: "x",
                core,
            });
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("point3x2b"),
                latex: "y",
                core,
            });
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("point3x3b"),
                latex: "z",
                core,
            });

            await check_items(["x", "y", "z"]);

            // can't decrease dimension from inverse direction: the edit snaps
            // back, rather than keeping the coordinates past those typed
            // (INTERACTION-1.6)
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords1b"),
                latex: "(u,v)",
                core,
            });

            await check_items(["x", "y", "z"]);

            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords2b"),
                latex: "(s,t)",
                core,
            });

            await check_items(["x", "y", "z"]);

            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords3b"),
                latex: "(q,r)",
                core,
            });

            await check_items(["x", "y", "z"]);

            // Back to 2D point
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("originalCoords"),
                latex: "(p,q)",
                core,
            });

            await check_items(["p", "q"]);

            // can't increase dimension from inverse direction: the edit snaps
            // back, rather than keeping the first coordinates typed (INTERACTION-1.6)
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords1b"),
                latex: "(a,b,c)",
                core,
            });

            await check_items(["p", "q"]);

            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords2b"),
                latex: "(d,e,f)",
                core,
            });

            await check_items(["p", "q"]);

            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords3b"),
                latex: "(g,h,i)",
                core,
            });

            await check_items(["p", "q"]);

            // the same dimension is still written
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("coords3b"),
                latex: "(g,h)",
                core,
            });

            await check_items(["g", "h"]);
        },
    );

    // have this abbreviated test, at it was triggering an error
    // that wasn't caught with full test
    it(
        "change point dimensions, abbreviated",
        { tags: principle("INTERACTION-1.6", "point.properties") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p>Specify point coordinates: <mathInput name="originalCoords" /></p>

    <section name="thePoints"><title>The points</title>
    <p>The point: <point name="point1" coords="$originalCoords"/></p>
    <p>The point copied: <point extend="$point1" name="point2" /></p>
    <p>The point copied again: <point name="point3" extend="$point2"/></p>
    </section>

  `,
            });

            async function check_items(xs: any[]) {
                let nDim = xs.length;

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                for (let i = 1; i <= 3; i++) {
                    let point =
                        stateVariables[await resolvePathToNodeIdx(`point${i}`)]
                            .stateValues;
                    expect(point.numDimensions).eq(nDim);
                    expect(point.xs.map((v) => v.tree)).eqls(xs);
                }
            }

            await check_items(["＿"]);

            // Create 2D point 2
            await updateMathInputValue({
                latex: "(a,b)",
                componentIdx: await resolvePathToNodeIdx("originalCoords"),
                core,
            });
            await check_items(["a", "b"]);

            // Back to 1D point
            await updateMathInputValue({
                latex: "q",
                componentIdx: await resolvePathToNodeIdx("originalCoords"),
                core,
            });
            await check_items(["q"]);

            // Create 3D point
            await updateMathInputValue({
                latex: "(2x,u/v,w^2)",
                componentIdx: await resolvePathToNodeIdx("originalCoords"),
                core,
            });
            await check_items([
                ["*", 2, "x"],
                ["/", "u", "v"],
                ["^", "w", 2],
            ]);

            // Back to 2D point 2
            await updateMathInputValue({
                latex: "(p,q)",
                componentIdx: await resolvePathToNodeIdx("originalCoords"),
                core,
            });
            await check_items(["p", "q"]);
        },
    );

    it("label positioning", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph name="g">
      <point name="P" labelPosition="$labelPos">
        <label>$label</label>
        (1,2)
      </point>
    </graph>

    <p>label: <textInput name="label" prefill="A" /></p>
    <p>position:
    <choiceInput inline preselectChoice="1" name="labelPos">
      <choice>upperRight</choice>
      <choice>upperLeft</choice>
      <choice>lowerRight</choice>
      <choice>lowerLeft</choice>
    </choiceInput>
    </p>

    `,
        });

        async function check_items(label: string, position: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .label,
            ).eq(label);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .labelPosition,
            ).eq(position.toLowerCase());
            expect(
                stateVariables[await resolvePathToNodeIdx("labelPos")]
                    .stateValues.selectedValues,
            ).eqls([position]);
        }

        await check_items("A", "upperRight");

        await updateTextInputValue({
            text: "B",
            componentIdx: await resolvePathToNodeIdx("label"),
            core,
        });
        await check_items("B", "upperRight");

        await updateSelectedIndices({
            componentIdx: await resolvePathToNodeIdx("labelPos"),
            selectedIndices: [2],
            core,
        });
        await check_items("B", "upperLeft");

        await updateSelectedIndices({
            componentIdx: await resolvePathToNodeIdx("labelPos"),
            selectedIndices: [3],
            core,
        });
        await check_items("B", "lowerRight");

        await updateSelectedIndices({
            componentIdx: await resolvePathToNodeIdx("labelPos"),
            selectedIndices: [4],
            core,
        });
        await check_items("B", "lowerLeft");
    });

    async function test_copy_overwrite_coordinates(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function check({
            Ax,
            Ay,
            Bx,
            By,
            Cy,
            A1x,
            B1y,
            A2z,
            C3z,
            n,
            Al,
            Bl,
            Cl,
        }: {
            Ax: number;
            Ay: number;
            Bx: number;
            By: number;
            Cy: number;
            A1x: number;
            B1y: number;
            A2z: number;
            C3z: number;
            n: number;
            Al: string;
            Bl: string;
            Cl: string;
        }) {
            let Cx = 2 * n + 1;
            let C1x = 2 * n - 1;
            let C2y = 2 * n - 2;

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("A")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([Ax, Ay]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("B")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([Bx, By]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("C")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([Cx, Cy]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("A1")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([A1x, Ay]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("B1")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([Bx, B1y]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("C1")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([C1x, Cy]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("C2")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([Cx, C2y]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("A2")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([Ax, Ay, A2z]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("C3")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([Cx, C2y, C3z]);

            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value,
            ).eq(n);

            expect(
                stateVariables[await resolvePathToNodeIdx("A")].stateValues
                    .label,
            ).eq(Al);
            expect(
                stateVariables[await resolvePathToNodeIdx("A1")].stateValues
                    .label,
            ).eq(Al);
            expect(
                stateVariables[await resolvePathToNodeIdx("B")].stateValues
                    .label,
            ).eq(Bl);
            expect(
                stateVariables[await resolvePathToNodeIdx("B1")].stateValues
                    .label,
            ).eq(Bl);
            expect(
                stateVariables[await resolvePathToNodeIdx("C")].stateValues
                    .label,
            ).eq(Cl);
            expect(
                stateVariables[await resolvePathToNodeIdx("C1")].stateValues
                    .label,
            ).eq(Cl);
            expect(
                stateVariables[await resolvePathToNodeIdx("C2")].stateValues
                    .label,
            ).eq(Cl);
        }

        // initial values
        let Ax = 1;
        let Ay = 2;
        let Bx = 3;
        let By = 4;
        let Cy = 1;
        let A1x = -1;
        let B1y = -2;
        let A2z = 4;
        let C3z = 1;
        let n = 1;
        let Al = "A";
        let Bl = "B";
        let Cl = "C";

        await check({ Ax, Ay, Bx, By, Cy, A1x, B1y, A2z, C3z, n, Al, Bl, Cl });

        // move original points
        Ax = -2;
        Ay = -7;
        Bx = 5;
        By = 9;
        n = -2;
        Cy = -8;

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A"),
            x: Ax,
            y: Ay,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("B"),
            x: Bx + 0.1,
            y: By - 0.1,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("C"),
            x: 2 * n + 1,
            y: Cy,
            core,
        });
        await check({ Ax, Ay, Bx, By, Cy, A1x, B1y, A2z, C3z, n, Al, Bl, Cl });

        // move copied points
        A1x = 8;
        Ay = -5;
        Bx = -6;
        B1y = 6;
        n = -3;
        Cy = 4;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A1"),
            x: A1x,
            y: Ay,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("B1"),
            x: Bx + 0.4,
            y: B1y + 0.3,
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("C1"),
            x: 2 * n - 1,
            y: Cy,
            core,
        });
        await check({ Ax, Ay, Bx, By, Cy, A1x, B1y, A2z, C3z, n, Al, Bl, Cl });

        // move copied 3D points
        Ax = 0;
        Ay = -1;
        A2z = -2;
        n = 2;
        C3z = 8;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("A2"),
            x: Ax,
            y: Ay,
            z: A2z,
            core,
        });
        // Note: for current update order, C3y is changed before C3x,
        // so the value for C3y (20) ends up being ignored.
        // If we change update order, C3y might end up superseding C3x
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("C3"),
            x: 2 * n + 1,
            y: 20,
            z: C3z,
            core,
        });
        await check({ Ax, Ay, Bx, By, Cy, A1x, B1y, A2z, C3z, n, Al, Bl, Cl });
    }

    it(
        "copy and overwrite coordinates, initial individual components",
        {
            tags: principle(
                "INHERITANCE-1.9",
                "INTERACTION-2.4",
                "point.reference",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="g">
      <point name="A" labelIsName x="1" y="2" />
      <point name="B" labelIsName x="3" y="4">
        <constrainToGrid />
      </point>
      <point name="C" labelIsName x="2$n+1" y="1" />
    </graph>

    <graph name="g1">
      <point extend="$A" name="A1" x="-1" />
      <point extend="$B" name="B1" y="-2" />
      <point extend="$C" name="C1" x="2$n-1" />
      <point extend="$C" name="C2" y="2$n-2" />
    </graph>

    <point extend="$A" name="A2" z="4" />
    <point extend="$C2" name="C3" z="1" />

    <number name="n">1</number>

    `,
            });

            await test_copy_overwrite_coordinates(core, resolvePathToNodeIdx);
        },
    );

    it(
        "copy and overwrite coordinates, initial xs",
        {
            tags: principle(
                "INHERITANCE-1.9",
                "INTERACTION-2.4",
                "point.reference",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="g">
      <point name="A" labelIsName xs="1 2" />
      <point name="B" labelIsName xs="3 4">
        <constrainToGrid />
      </point>
      <point name="C" labelIsName xs="2$n+1 1" />
    </graph>

    <graph name="g1">
      <point extend="$A" name="A1" x="-1" />
      <point extend="$B" name="B1" y="-2" />
      <point extend="$C" name="C1" x="2$n-1" />
      <point extend="$C" name="C2" y="2$n-2" />
    </graph>

    <point extend="$A" name="A2" z="4" />
    <point extend="$C2" name="C3" z="1" />

    <number name="n">1</number>

    `,
            });

            await test_copy_overwrite_coordinates(core, resolvePathToNodeIdx);
        },
    );

    it(
        "copy and overwrite coordinates, initial coords",
        {
            tags: principle(
                "INHERITANCE-1.9",
                "INTERACTION-2.4",
                "point.reference",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="g">
      <point name="A" labelIsName coords="(1,2)" />
      <point name="B" labelIsName coords="(3,4)">
        <constrainToGrid />
      </point>
      <point name="C" labelIsName coords="(2$n+1,1)" />
    </graph>

    <graph name="g1">
      <point extend="$A" name="A1" x="-1" />
      <point extend="$B" name="B1" y="-2" />
      <point extend="$C" name="C1" x="2$n-1" />
      <point extend="$C" name="C2" y="2$n-2" />
    </graph>

    <point extend="$A" name="A2" z="4" />
    <point extend="$C2" name="C3" z="1" />

    <number name="n">1</number>

    `,
            });

            await test_copy_overwrite_coordinates(core, resolvePathToNodeIdx);
        },
    );

    it(
        "copy and overwrite each coordinate in sequence, initial sugar",
        { tags: principle("point.reference") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="g1">
      <point name="P">(3,2)</point>
    </graph>
    
    <graph name="g2">
      <point extend="$g1.P" x="-1" name="P" />
    </graph>
    
    <graph extend="$g2" name="g3" />
    
    <graph name="g4">
      <point extend="$g3.P" y="-5" name="P" />
    </graph>
    `,
            });

            async function check_items({
                P1x,
                P1y,
                P2x,
                P4y,
            }: {
                P1x: number;
                P1y: number;
                P2x: number;
                P4y: number;
            }) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("g1.P")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([P1x, P1y]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("g2.P")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([P2x, P1y]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("g3.P")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([P2x, P1y]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("g4.P")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([P2x, P4y]);
            }

            // initial values
            let P1x = 3;
            let P1y = 2;
            let P2x = -1;
            let P4y = -5;
            await check_items({ P1x, P1y, P2x, P4y });

            // move first point
            P1x = -2;
            P1y = -7;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g1.P"),
                x: P1x,
                y: P1y,
                core,
            });
            await check_items({ P1x, P1y, P2x, P4y });

            // move second point
            P2x = 8;
            P1y = -6;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g2.P"),
                x: P2x,
                y: P1y,
                core,
            });
            await check_items({ P1x, P1y, P2x, P4y });

            // move third point
            P2x = 1;
            P1y = 0;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g3.P"),
                x: 1,
                y: 0,
                core,
            });
            await check_items({ P1x, P1y, P2x, P4y });

            // move fourth point
            P2x = 3;
            P4y = 4;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g4.P"),
                x: P2x,
                y: P4y,
                core,
            });
            await check_items({ P1x, P1y, P2x, P4y });
        },
    );

    it("1D point with 2D constraint does not crash", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P1" xs="1">
        <constrainTo><function>x^2</function></constrainTo>
      </point>
      <point name="P2" xs="2">
        <constrainTo>
          <curve><function>x^2</function><function>x^3</function></curve>
        </constrainTo>
      </point>
      <point name="P3" xs="3">
        <constrainTo><circle/></constrainTo>
      </point>
      <point name="P4" xs="4">
        <constrainTo><line>y=2x</line></constrainTo>
      </point>
      <point name="P5" xs="5">
        <constrainTo><polygon vertices="(1,2) (3,4) (5,-6)" /></constrainTo>
      </point>
      <point name="P6" xs="6">
        <constrainTo><polyline vertices="(1,2) (3,4) (5,-6)" /></constrainTo>
      </point>
      <point name="P7" xs="7">
        <constrainTo><parabola/></constrainTo>
      </point>
    </graph>

    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("P1")].stateValues.xs.map(
                (v) => v.tree,
            ),
        ).eqls([1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P2")].stateValues.xs.map(
                (v) => v.tree,
            ),
        ).eqls([2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P3")].stateValues.xs.map(
                (v) => v.tree,
            ),
        ).eqls([3]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P4")].stateValues.xs.map(
                (v) => v.tree,
            ),
        ).eqls([4]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P5")].stateValues.xs.map(
                (v) => v.tree,
            ),
        ).eqls([5]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P6")].stateValues.xs.map(
                (v) => v.tree,
            ),
        ).eqls([6]);
        expect(
            stateVariables[await resolvePathToNodeIdx("P7")].stateValues.xs.map(
                (v) => v.tree,
            ),
        ).eqls([7]);
    });

    it(
        "display digits propagates",
        { tags: principle("INHERITANCE-1.8", "VALUES-2.1") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="pP"><point displayDigits="2" name="P">(32.252609, 0.0672854, 5)</point></p>
    <p name="pQ"><point displayDecimals="2" name="Q" x="32.252609" y="0.0672854" z="5" /></p>
    <p name="pR"><point padZeros name="R" x="32.252609" y="0.0672854" z="5" /></p>

    <math extend="$P.coords" name="Pcoords" />
    <math extend="$Q.coords" name="Qcoords" />
    <math extend="$R.coords" name="Rcoords" />

    <math extend="$P.coords" name="PcoordsDec4" displayDecimals="4" />
    <math extend="$Q.coords" name="QcoordsDig4" displayDigits="4" />
    <math extend="$R.coords" name="RcoordsDig2" displayDigits="2" />

    <math extend="$P.coords" name="PcoordsPad" padZeros />
    <math extend="$Q.coords" name="QcoordsPad" padZeros />
    <math extend="$R.coords" name="RcoordsNoPad" padZeros="false" />

    <mathList extend="$P.xs" name="Pxs" />
    <math extend="$Q.x1" name="Qx1" />
    <math extend="$Q.y" name="Qx2" />
    <math extend="$R.z" name="Rx3" />

    <math name="Pmath">$P</math>
    <math name="Qmath">$Q</math>
    <math name="Rmath">$R</math>

    <math name="PmathDec4" displayDecimals="4">$P</math>
    <math name="QmathDig4" displayDigits="4">$Q</math>
    <math name="RmathDig2" displayDigits="2">$R</math>

    <number name="Px1number">$P.x</number>
    <number name="Px2number">$P.y</number>

    <number name="Px1numberDec4" displayDecimals="4">$P.x</number>
    <number name="Px2numberDig4" displayDigits="4">$P.y</number>


    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("pP")].stateValues
                    .text,
            ).eq("(32, 0.067, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("pQ")].stateValues
                    .text,
            ).eq("(32.25, 0.07, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("pR")].stateValues
                    .text,
            ).eq("(32.25, 0.0673, 5.00)");
            expect(
                stateVariables[await resolvePathToNodeIdx("Pcoords")]
                    .stateValues.text,
            ).eq("(32, 0.067, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("Qcoords")]
                    .stateValues.text,
            ).eq("(32.25, 0.07, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("Rcoords")]
                    .stateValues.text,
            ).eq("(32.25, 0.0673, 5.00)");
            expect(
                stateVariables[await resolvePathToNodeIdx("PcoordsDec4")]
                    .stateValues.text,
            ).eq("(32.2526, 0.0673, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("QcoordsDig4")]
                    .stateValues.text,
            ).eq("(32.25, 0.06729, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("RcoordsDig2")]
                    .stateValues.text,
            ).eq("(32, 0.067, 5.0)");
            expect(
                stateVariables[await resolvePathToNodeIdx("PcoordsPad")]
                    .stateValues.text,
            ).eq("(32, 0.067, 5.0)");
            expect(
                stateVariables[await resolvePathToNodeIdx("QcoordsPad")]
                    .stateValues.text,
            ).eq("(32.25, 0.07, 5.00)");
            expect(
                stateVariables[await resolvePathToNodeIdx("RcoordsNoPad")]
                    .stateValues.text,
            ).eq("(32.25, 0.0673, 5)");
            // TODO: fix display digits propagation for math lists
            // expect(
            //     (await componentOrListEntry(core, stateVariables, resolvePathToNodeIdx, "Pxs[1]")).stateValues.text,
            // ).eq("32");
            // expect(
            //     (await componentOrListEntry(core, stateVariables, resolvePathToNodeIdx, "Pxs[2]")).stateValues.text,
            // ).eq("0.067");
            // expect(
            //     (await componentOrListEntry(core, stateVariables, resolvePathToNodeIdx, "Pxs[3]")).stateValues.text,
            // ).eq("5");
            expect(
                stateVariables[await resolvePathToNodeIdx("Qx1")].stateValues
                    .text,
            ).eq("32.25");
            expect(
                stateVariables[await resolvePathToNodeIdx("Qx2")].stateValues
                    .text,
            ).eq("0.07");
            expect(
                stateVariables[await resolvePathToNodeIdx("Rx3")].stateValues
                    .text,
            ).eq("5.00");
            expect(
                stateVariables[await resolvePathToNodeIdx("Pmath")].stateValues
                    .text,
            ).eq("(32, 0.067, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("Qmath")].stateValues
                    .text,
            ).eq("(32.25, 0.07, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("Rmath")].stateValues
                    .text,
            ).eq("(32.25, 0.0673, 5.00)");
            expect(
                stateVariables[await resolvePathToNodeIdx("PmathDec4")]
                    .stateValues.text,
            ).eq("(32.2526, 0.0673, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("QmathDig4")]
                    .stateValues.text,
            ).eq("(32.25, 0.06729, 5)");
            expect(
                stateVariables[await resolvePathToNodeIdx("RmathDig2")]
                    .stateValues.text,
            ).eq("(32, 0.067, 5.0)");
            expect(
                stateVariables[await resolvePathToNodeIdx("Px1number")]
                    .stateValues.text,
            ).eq("32");
            expect(
                stateVariables[await resolvePathToNodeIdx("Px2number")]
                    .stateValues.text,
            ).eq("0.067");
            expect(
                stateVariables[await resolvePathToNodeIdx("Px1numberDec4")]
                    .stateValues.text,
            ).eq("32.2526");
            expect(
                stateVariables[await resolvePathToNodeIdx("Px2numberDig4")]
                    .stateValues.text,
            ).eq("0.06729");
        },
    );

    it(
        "rounding, copy and override",
        { tags: principle("REFERENCES-1.5", "REFERENCES-2.5") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="pp1"><point name="p1" displayDigits="10">(34.245023482352345, 245.23823402358234234)</point></p>
    <p name="pp1Dig4"><point name="p1Dig4" extend="$p1" displayDigits="4" /></p>
    <p name="pp1Dec6"><point name="p1Dec6" extend="$p1" displayDecimals="5" /></p>
    <p name="pp1Dig4a"><point name="p1Dig4a" extend="$p1Dec6" displayDigits="4" /></p>
    <p name="pp1Dec6a"><point name="p1Dec6a" extend="$p1Dig4" displayDecimals="5" /></p>
    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("pp1")].stateValues
                    .text,
            ).eq("(34.24502348, 245.238234)");

            expect(
                stateVariables[await resolvePathToNodeIdx("pp1Dig4")]
                    .stateValues.text,
            ).eq("(34.25, 245.2)");
            expect(
                stateVariables[await resolvePathToNodeIdx("pp1Dig4a")]
                    .stateValues.text,
            ).eq("(34.25, 245.2)");

            expect(
                stateVariables[await resolvePathToNodeIdx("pp1Dec6")]
                    .stateValues.text,
            ).eq("(34.24502, 245.23823)");
            expect(
                stateVariables[await resolvePathToNodeIdx("pp1Dec6a")]
                    .stateValues.text,
            ).eq("(34.24502, 245.23823)");
        },
    );

    it("warnings from attractTo and constrainTo", async () => {
        let { core } = await createTestCore({
            doenetML: `
<graph name="g"><shortDescription>A graph with warnings</shortDescription>
  <legend name="lg"><label>point</label></legend>
  <point>
    <attractTo>$lg</attractTo>
  </point>
</graph>

<graph extend="$g"><shortDescription>Another graph with warnings</shortDescription>
  <point>(3,4)
    <constrainTo>$lg</constrainTo>
  </point>
</graph>
    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(2);

        expect(diagnosticsByType.warnings[0].message).contain(
            "Cannot attract to a `<legend>` as it doesn't have a nearestPoint state variable",
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(5);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(16);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(5);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(19);

        expect(diagnosticsByType.warnings[1].message).contain(
            "Cannot constrain to a `<legend>` as it doesn't have a nearestPoint state variable",
        );
        expect(diagnosticsByType.warnings[1].position.start.line).eq(11);
        expect(diagnosticsByType.warnings[1].position.start.column).eq(18);
        expect(diagnosticsByType.warnings[1].position.end.line).eq(11);
        expect(diagnosticsByType.warnings[1].position.end.column).eq(21);
    });

    it(
        "copy point with no arguments, specify individual coordinates",
        { tags: principle("point.coordinates", "point.reference") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph name="g">
      <point name="A" labelIsName />
      <point extend="$A" name="B" labelIsName x="1" />
      <point extend="$A" name="C" labelIsName y="1" />
      <point extend="$B" name="D" labelIsName y="2" />
    </graph>

    <graph extend="$g" name="g2" />
    `,
            });

            async function check_items({
                Ax,
                Ay,
                Bx,
                Cy,
                Dy,
            }: {
                Ax: number;
                Ay: number;
                Bx: number;
                Cy: number;
                Dy: number;
            }) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("A")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([Ax, Ay]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("B")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([Bx, Ay]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("C")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([Ax, Cy]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("D")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([Bx, Dy]);
            }

            let Ax = 0,
                Ay = 0,
                Bx = 1,
                Cy = 1,
                Dy = 2;

            await check_items({ Ax, Ay, Bx, Cy, Dy });

            Ax = 3;
            Ay = 4;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("A"),
                x: Ax,
                y: Ay,
                core,
            });
            await check_items({ Ax, Ay, Bx, Cy, Dy });

            Bx = 5;
            Ay = 6;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("B"),
                x: Bx,
                y: Ay,
                core,
            });
            await check_items({ Ax, Ay, Bx, Cy, Dy });

            Ax = 7;
            Cy = 8;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("C"),
                x: Ax,
                y: Cy,
                core,
            });
            await check_items({ Ax, Ay, Bx, Cy, Dy });

            Bx = 9;
            Dy = 10;

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("D"),
                x: Bx,
                y: Dy,
                core,
            });
            await check_items({ Ax, Ay, Bx, Cy, Dy });

            Bx = -1;
            Dy = -2;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g2.D"),
                x: Bx,
                y: Dy,
                core,
            });
            await check_items({ Ax, Ay, Bx, Cy, Dy });

            Ax = -3;
            Cy = -4;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g2.C"),
                x: Ax,
                y: Cy,
                core,
            });
            await check_items({ Ax, Ay, Bx, Cy, Dy });

            Bx = -5;
            Ay = -6;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g2.B"),
                x: Bx,
                y: Ay,
                core,
            });
            await check_items({ Ax, Ay, Bx, Cy, Dy });

            Ax = -7;
            Ay = -8;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("g2.A"),
                x: Ax,
                y: Ay,
                core,
            });
            await check_items({ Ax, Ay, Bx, Cy, Dy });
        },
    );

    it(
        "1D point from string, xs, coords, not x",
        {
            tags: principle(
                "point.coordinates",
                "point.attributes",
                "point.properties",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <point name="oneDa">1</point>
    <point name="oneDb" xs="1"/>
    <point name="oneDc" coords="1"/>
    <point name="twoD" x="1" />

    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("oneDa")].stateValues
                    .numDimensions,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("oneDb")].stateValues
                    .numDimensions,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("oneDc")].stateValues
                    .numDimensions,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("twoD")].stateValues
                    .numDimensions,
            ).eq(2);

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("oneDa")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("oneDb")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("oneDc")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("twoD")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([1, 0]);
        },
    );

    it(
        "points from vector operations",
        { tags: principle("point.coordinates", "point.drag") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <math name="m" fixed>(6,3)</math>
    <graph>
      <point name="P">(3,4) + 2(1,-1)</point>
      <point name="Q">2$m - 3$P</point>
    </graph>

    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([5, 2]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("Q")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([-3, 0]);

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 1,
                y: 4,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([1, 4]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("Q")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([9, -6]);

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("Q"),
                x: -9,
                y: 9,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("P")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([7, -1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("Q")
                ].stateValues.xs.map((v) => v.tree),
            ).eqls([-9, 9]);
        },
    );

    it("handle invalid layer", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P" layer="$l">(3,4)</point>
    </graph>
    <mathInput name="l" />
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("P")].stateValues.layer,
        ).eq(0);

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("l"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("P")].stateValues.layer,
        ).eq(1);
    });

    it("color point text via style", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <setup>
        <styleDefinition styleNumber="2" textColor="green" />
        <styleDefinition styleNumber="3" textColor="red" backgroundColor="blue" />
    </setup>

    <p>Style number: <mathInput prefill="1" name="sn" /></p>

    <p><point name="no_style">(0,0)</point> is <text name="tsd_no_style">$no_style.textStyleDescription</text>, i.e., the text color is <text name="tc_no_style">$no_style.textColor</text> and the background color is <text name="bc_no_style">$no_style.backgroundColor</text>.</p>
    <p><point name="fixed_style" styleNumber="2">(1,1)</point> is <text name="tsd_fixed_style">$fixed_style.textStyleDescription</text>, i.e., the text color is <text name="tc_fixed_style">$fixed_style.textColor</text> and the background color is <text name="bc_fixed_style">$fixed_style.backgroundColor</text>.</p>
    <p><point name="variable_style" styleNumber="$sn">(2,2)</point> is <text name="tsd_variable_style">$variable_style.textStyleDescription</text>, i.e., the text color is <text name="tc_variable_style">$variable_style.textColor</text> and the background color is <text name="bc_variable_style">$variable_style.backgroundColor</text>.</p>

    <graph>
      $no_style
      $fixed_style
      $variable_style
    </graph>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_no_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_fixed_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_variable_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_variable_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_variable_style")]
                .stateValues.text,
        ).eq("none");

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("sn"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_variable_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_variable_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_variable_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_no_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_fixed_style")]
                .stateValues.text,
        ).eq("none");

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("sn"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_variable_style")]
                .stateValues.text,
        ).eq("red with a blue background");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_variable_style")]
                .stateValues.text,
        ).eq("red");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_variable_style")]
                .stateValues.text,
        ).eq("blue");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_no_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_fixed_style")]
                .stateValues.text,
        ).eq("none");
    });

    it(
        "fix location versus fixed",
        {
            tags: principle(
                "INTERACTION-1.5",
                "INHERITANCE-1.1",
                "INHERITANCE-1.2",
                "point.fixed",
            ),
        },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P" />
    </graph>

    <mathInput name="miP" bindValueTo="$P" />

    <p>Fix location: <booleanInput name="fl" bindValueTo="$P.fixLocation" /></p>
    <p>Fixed: <booleanInput name="fx" bindValueTo="$P.fixed" /></p>
    <p>Draggable: <booleanInput name="dg" bindValueTo="$P.draggable" /></p>
    <p>nClicks: <number name="nClicks">0</number><updateValue triggerWhenObjectsClicked="$P" target="$nClicks" newValue="$nClicks+1" /></p>
    <p>nFocused: <number name="nFocused">0</number><updateValue triggerWhenObjectsFocused="$P" target="$nFocused" newValue="$nFocused+1" /></p>

    `,
            });

            async function check_items({
                nClicks,
                nFocused,
                fixLocation,
                fixed,
                draggable,
                x,
                y,
            }: {
                nClicks: number;
                nFocused: number;
                fixLocation: boolean;
                fixed: boolean;
                draggable: boolean;
                x: number;
                y: number;
            }) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("P")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([x, y]);
                expect(
                    stateVariables[await resolvePathToNodeIdx("nClicks")]
                        .stateValues.value,
                ).eq(nClicks);
                expect(
                    stateVariables[await resolvePathToNodeIdx("nFocused")]
                        .stateValues.value,
                ).eq(nFocused);

                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .fixLocation,
                ).eqls(fixLocation);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .fixed,
                ).eqls(fixed);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .draggable,
                ).eqls(draggable);
            }

            let params = {
                nClicks: 0,
                nFocused: 0,
                fixLocation: false,
                fixed: false,
                draggable: true,
                x: 0,
                y: 0,
            };

            await check_items(params);

            // move point by dragging
            params.x = 3;
            params.y = 5;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: params.x,
                y: params.y,
                core,
            });
            await check_items(params);

            // focus point
            params.nFocused++;
            await focusPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });
            await check_items(params);

            params.nClicks++;
            await clickPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });
            await check_items(params);

            // Make not draggable
            params.draggable = false;
            await updateBooleanInputValue({
                boolean: params.draggable,
                componentIdx: await resolvePathToNodeIdx("dg"),
                core,
            });

            // can't move point by dragging
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 9,
                y: 0,
                core,
            });
            await check_items(params);

            // can move entering coordinates
            params.x = 8;
            params.y = 7;
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("miP"),
                latex: `(${params.x},${params.y})`,
                core,
            });
            await check_items(params);

            // focus point
            params.nFocused++;
            await focusPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });
            await check_items(params);

            // click point
            params.nClicks++;
            await clickPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });
            await check_items(params);

            // fix location
            params.fixLocation = true;
            updateBooleanInputValue({
                boolean: params.fixLocation,
                componentIdx: await resolvePathToNodeIdx("fl"),
                core,
            });

            // can still change draggable
            params.draggable = true;
            await updateBooleanInputValue({
                boolean: params.draggable,
                componentIdx: await resolvePathToNodeIdx("dg"),
                core,
            });
            await check_items(params);

            // still can't move point by dragging
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -4,
                y: 10,
                core,
            });
            await check_items(params);

            // can't move entering coordinates
            await updateMathInputValue({
                componentIdx: await resolvePathToNodeIdx("miP"),
                latex: "(-5,-9)",
                core,
            });
            await check_items(params);

            // focus point
            params.nFocused++;
            await focusPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });
            await check_items(params);

            // click point
            params.nClicks++;
            await clickPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });
            await check_items(params);

            // fix point
            params.fixed = true;
            await updateBooleanInputValue({
                boolean: params.fixed,
                componentIdx: await resolvePathToNodeIdx("fx"),
                core,
            });

            // cannot change draggable or fix location

            await updateBooleanInputValue({
                boolean: !params.fixLocation,
                componentIdx: await resolvePathToNodeIdx("fl"),
                core,
            });

            await updateBooleanInputValue({
                boolean: !params.draggable,
                componentIdx: await resolvePathToNodeIdx("dg"),
                core,
            });

            await check_items(params);

            // trying to focus point or click point does not increment counters
            await focusPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });
            await clickPoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                core,
            });

            await check_items(params);

            // can still change fixed
            params.fixed = false;
            await updateBooleanInputValue({
                boolean: params.fixed,
                componentIdx: await resolvePathToNodeIdx("fx"),
                core,
            });
            await check_items(params);
        },
    );

    it(
        "fixLocation written on an extend or copy of a point takes precedence",
        { tags: principle("INHERITANCE-1.2") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="F" fixLocation>(5,6)</point>
      <point name="H">(1,1)</point>
    </graph>
    <graph>
      <point name="XF" extend="$F" fixLocation="false" />
      <point name="CF" copy="$F" fixLocation="false" />
      <point name="XH" extend="$H" fixLocation />
      <point name="XF2" extend="$F" />
      <point name="CF2" copy="$F" />
    </graph>
    `,
            });

            async function check_items(positions: Record<string, number[]>) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (const [name, xs] of Object.entries(positions)) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.xs.map((v) => v.tree),
                        name,
                    ).eqls(xs);
                }
            }

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const fixLocations: Record<string, boolean> = {};
            for (const name of ["F", "H", "XF", "CF", "XH", "XF2", "CF2"]) {
                fixLocations[name] =
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.fixLocation;
            }
            expect(fixLocations).eqls({
                F: true,
                H: false,
                XF: false,
                CF: false,
                XH: true,
                XF2: true,
                CF2: true,
            });

            const positions = {
                F: [5, 6],
                H: [1, 1],
                XF: [5, 6],
                CF: [5, 6],
                XH: [1, 1],
                XF2: [5, 6],
                CF2: [5, 6],
            };
            await check_items(positions);

            // The unlinked copy is its own point, so it moves.
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("CF"),
                x: 9,
                y: 9,
                core,
            });
            positions.CF = [9, 9];
            await check_items(positions);

            // A drag of the extend lands on `F`, whose `fixLocation` refuses it,
            // as `fixed="false"` on an extend of a fixed point does.
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("XF"),
                x: 9,
                y: 9,
                core,
            });
            await check_items(positions);

            // The extend of `H` has its own `fixLocation`.
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("XH"),
                x: 9,
                y: 9,
                core,
            });
            await check_items(positions);
        },
    );

    it(
        "fixLocation written on a copy or extend takes precedence over an enclosing group's",
        { tags: principle("INHERITANCE-1.2") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="Q">(1,2)</point>
    </graph>
    <group fixLocation>
      <graph>
        <point name="GC" copy="$Q" fixLocation="false" />
        <point name="GX" extend="$Q" fixLocation="false" />
        <point name="GP" copy="$Q" />
        <point name="GD" fixLocation="false">(3,4)</point>
      </graph>
    </group>
    `,
            });

            async function check_items(positions: Record<string, number[]>) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (const [name, xs] of Object.entries(positions)) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.xs.map((v) => v.tree),
                        name,
                    ).eqls(xs);
                }
            }

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const fixLocations: Record<string, boolean> = {};
            for (const name of ["Q", "GC", "GX", "GP", "GD"]) {
                fixLocations[name] =
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.fixLocation;
            }
            // As on `GD`, written directly, the copy's and extend's own
            // `fixLocation="false"` wins over the group's. A copy with none
            // inherits the group's.
            expect(fixLocations).eqls({
                Q: false,
                GC: false,
                GX: false,
                GP: true,
                GD: false,
            });

            const positions = {
                Q: [1, 2],
                GC: [1, 2],
                GX: [1, 2],
                GP: [1, 2],
                GD: [3, 4],
            };
            await check_items(positions);

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("GC"),
                x: 5,
                y: 6,
                core,
            });
            positions.GC = [5, 6];
            await check_items(positions);

            // A drag of the extend lands on `Q`, which is not location-fixed.
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("GX"),
                x: 7,
                y: 8,
                core,
            });
            positions.Q = [7, 8];
            positions.GX = [7, 8];
            await check_items(positions);

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("GP"),
                x: 9,
                y: 9,
                core,
            });
            await check_items(positions);
        },
    );

    it(
        "fixLocation written on an extend or copy of a list entry takes precedence",
        { tags: principle("INHERITANCE-1.2") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <pointList name="L" fixLocation>(1,2) (3,4)</pointList>
      <point name="E" extend="$L[1]" />
    </graph>
    <graph>
      <point name="CE" copy="$E" fixLocation="false" />
      <point name="XE" extend="$E" fixLocation="false" />
      <point name="CL" copy="$L[1]" fixLocation="false" />
      <point name="XL" extend="$L[1]" fixLocation="false" />
      <point name="CE2" copy="$E" />
      <point name="XL2" extend="$L[1]" />
    </graph>
    `,
            });

            async function check_items(positions: Record<string, number[]>) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (const [name, xs] of Object.entries(positions)) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.xs.map((v) => v.tree),
                        name,
                    ).eqls(xs);
                }
            }

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const fixLocations: Record<string, boolean> = {};
            for (const name of ["E", "CE", "XE", "CL", "XL", "CE2", "XL2"]) {
                fixLocations[name] =
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.fixLocation;
            }
            expect(fixLocations).eqls({
                E: true,
                CE: false,
                XE: false,
                CL: false,
                XL: false,
                CE2: true,
                XL2: true,
            });

            const positions = {
                E: [1, 2],
                CE: [1, 2],
                XE: [1, 2],
                CL: [1, 2],
                XL: [1, 2],
                CE2: [1, 2],
                XL2: [1, 2],
            };
            await check_items(positions);

            // The unlinked copies are their own points, so they move.
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("CE"),
                x: 9,
                y: 9,
                core,
            });
            positions.CE = [9, 9];
            await check_items(positions);

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("CL"),
                x: 8,
                y: 8,
                core,
            });
            positions.CL = [8, 8];
            await check_items(positions);

            // A drag of an extend lands on the list's entry, whose
            // `fixLocation` refuses it.
            for (const name of ["XE", "XL"]) {
                await movePoint({
                    componentIdx: await resolvePathToNodeIdx(name),
                    x: 7,
                    y: 7,
                    core,
                });
                await check_items(positions);
            }

            // A copy with no `fixLocation` of its own keeps the list's.
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("CE2"),
                x: 7,
                y: 7,
                core,
            });
            await check_items(positions);
        },
    );

    it(
        "fix location or fixed is communicated so know math from point can't be changed",
        { tags: principle("INHERITANCE-1.1") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P" fixLocation="$fl" fixed="$fx" draggable="$dg">(3,4)</point>
      <point name="Q">(5,6)</point>
      <point name="M">($P+$Q)/2</point>
    </graph>

    <p>Fix location: <booleanInput name="fl"/></p>
    <p>Fixed: <booleanInput name="fx" /></p>
    <p>Draggable: <booleanInput name="dg" prefill="true" /></p>
    <p>Midpoint: <math name="Ma" extend="$M" /></p>
    `,
            });

            async function check_items(
                P: number[],
                Q: number[],
                fixLocation: boolean,
                fixed: boolean,
                draggable: boolean,
            ) {
                let M = P.map((v, i) => (v + Q[i]) / 2);

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("P")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls(P);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("Q")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls(Q);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("M")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls(M);

                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .fixLocation,
                ).eq(fixLocation);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .fixed,
                ).eq(fixed);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .draggable,
                ).eq(draggable);
            }

            let P = [3, 4];
            let Q = [5, 6];
            let fixLocation = false;
            let fixed = false;
            let draggable = true;

            await check_items(P, Q, fixLocation, fixed, draggable);

            // cannot move midpoint point by dragging
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("M"),
                x: 5,
                y: 6,
                core,
            });
            await check_items(P, Q, fixLocation, fixed, draggable);

            // fix location of P
            fixLocation = true;
            await updateBooleanInputValue({
                boolean: fixLocation,
                componentIdx: await resolvePathToNodeIdx("fl"),
                core,
            });

            // now can move midpoint point by dragging
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("M"),
                x: 5,
                y: 6,
                core,
            });
            Q = [7, 8];
            await check_items(P, Q, fixLocation, fixed, draggable);

            // unfix location of P and make not draggable
            fixLocation = false;
            await updateBooleanInputValue({
                boolean: fixLocation,
                componentIdx: await resolvePathToNodeIdx("fl"),
                core,
            });
            draggable = false;
            await updateBooleanInputValue({
                boolean: draggable,
                componentIdx: await resolvePathToNodeIdx("dg"),
                core,
            });

            // cannot move midpoint point by dragging again
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("M"),
                x: -1,
                y: -2,
                core,
            });
            await check_items(P, Q, fixLocation, fixed, draggable);

            // fix P and make draggable
            fixed = true;
            await updateBooleanInputValue({
                boolean: fixed,
                componentIdx: await resolvePathToNodeIdx("fx"),
                core,
            });
            draggable = true;
            await updateBooleanInputValue({
                boolean: draggable,
                componentIdx: await resolvePathToNodeIdx("dg"),
                core,
            });

            // now can move midpoint point by dragging again
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("M"),
                x: 4,
                y: 3,
                core,
            });
            Q = [5, 2];
            await check_items(P, Q, fixLocation, fixed, draggable);
        },
    );

    it("hideOffGraphIndicator", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P1">(12,3)</point>
      <point name="Q1" hideOffGraphIndicator>(-2,14)</point>
      <point name="R1" hideOffGraphIndicator="false">(6,-14)</point>
    </graph>

    <graph hideOffGraphIndicators>
      <point name="P2" extend="$P1" />
      <point name="Q2" extend="$Q1" />
      <point name="R2" extend="$R1" />
    </graph>

    <graph hideOffGraphIndicators="false" >
      <point name="P3" extend="$P1" />
      <point name="Q3" extend="$Q1" />
      <point name="R3" extend="$R1" />
    </graph>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                .hideOffGraphIndicator,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("Q1")].stateValues
                .hideOffGraphIndicator,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues
                .hideOffGraphIndicator,
        ).eq(false);

        expect(
            stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                .hideOffGraphIndicator,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("Q2")].stateValues
                .hideOffGraphIndicator,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues
                .hideOffGraphIndicator,
        ).eq(false);

        expect(
            stateVariables[await resolvePathToNodeIdx("P3")].stateValues
                .hideOffGraphIndicator,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("Q3")].stateValues
                .hideOffGraphIndicator,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues
                .hideOffGraphIndicator,
        ).eq(false);
    });

    it(
        "point can handle matrix-vector multiplication",
        { tags: principle("point.coordinates") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <matrix name="A">
      <row>3 -1</row>
      <row>1 2</row>
    </matrix>
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q">$A$P</point>
    </graph>
    `,
            });

            async function check_items(Px: number, Py: number) {
                let Qx = 3 * Px - Py;
                let Qy = Px + 2 * Py;

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("P")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([Px, Py]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("Q")
                    ].stateValues.xs.map((v) => v.tree),
                ).eqls([Qx, Qy]);
            }

            let Px = 1,
                Py = 2;
            await check_items(Px, Py);

            Px = 4;
            Py = -3;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: Px,
                y: Py,
                core,
            });
            await check_items(Px, Py);
        },
    );

    it(
        "point with matrix for coords correctly gives NaN numerical xs",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P"><matrix>
        <row>0 -1</row>
        <row>1 0</row>
      </matrix></point>
    </graph>

    `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .numericalXs,
            ).eqls([NaN]);
        },
    );

    it("handle complex point values in graph", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="C1">(sqrt(-1), 1)</point>
      <point name="C2">(1, sqrt(-1))</point>
    </graph>

    <p><mathInput name="mi1">$C1</mathInput>
    <mathInput name="mi2">$C2</mathInput></p>

    `,
        });

        async function check_items(x1, y1, x2, y2) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("C1")].stateValues
                    .xs[0].tree,
            ).eqls(x1);
            expect(
                stateVariables[await resolvePathToNodeIdx("C1")].stateValues
                    .xs[1].tree,
            ).eqls(y1);
            expect(
                stateVariables[await resolvePathToNodeIdx("C2")].stateValues
                    .xs[0].tree,
            ).eqls(x2);
            expect(
                stateVariables[await resolvePathToNodeIdx("C2")].stateValues
                    .xs[1].tree,
            ).eqls(y2);
        }

        // The engine folds a numeric radicand to its principal value, so the
        // stored coordinate is `i` rather than the unevaluated `sqrt(-1)` the
        // author typed. Spelled out rather than taken from
        // `me.fromText("sqrt(-1)").simplify()`, which would put the engine on
        // both sides of the comparison and pass for any answer it gave.
        let x1 = "i";
        let y1 = 1;
        let x2 = 1;
        let y2 = x1;

        await check_items(x1, y1, x2, y2);

        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("mi1"),
            latex: "(\\sqrt{-1}, 2)",
            core,
        });

        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("mi2"),
            latex: "(2, \\sqrt{-1})",
            core,
        });

        y1 = 2;
        x2 = 2;
        await check_items(x1, y1, x2, y2);

        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("mi1"),
            latex: "(-1,2)",
            core,
        });

        await updateMathInputValue({
            componentIdx: await resolvePathToNodeIdx("mi2"),
            latex: "(2,-1)",
            core,
        });
        x1 = -1;
        y2 = -1;
        await check_items(x1, y1, x2, y2);
    });

    it("style description changes with theme", async () => {
        const doenetML = `
    <setup>
        <styleDefinition styleNumber="1" markerColor="brown" markerColorDarkMode="yellow" />
        <styleDefinition styleNumber="2" markerColor="#540907" markerColorWord="dark red" markerColorDarkMode="#f0c6c5" markerColorWordDarkMode="light red" />
    </setup>
    <graph>
      <point name="A" styleNumber="1" labelIsName>(1,2)</point>
      <point name="B" styleNumber="2" labelIsName>(3,4)</point>
      <point name="C" styleNumber="5" labelIsName>(5,6)</point>
    </graph>
    <p name="ADescription">Point A is $A.styleDescription.</p>
    <p name="BDescription">B is a $B.styleDescriptionWithNoun.</p>
    <p name="CDescription">C is a $C.styleDescriptionWithNoun.</p>
    `;

        async function test_items(theme: "dark" | "light") {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                theme,
            });

            const AColor = theme === "dark" ? "yellow" : "brown";
            const BShade = theme === "dark" ? "light" : "dark";
            const CColor = theme === "dark" ? "white" : "black";

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("ADescription")]
                    .stateValues.text,
            ).eq(`Point A is ${AColor}.`);
            expect(
                stateVariables[await resolvePathToNodeIdx("BDescription")]
                    .stateValues.text,
            ).eq(`B is a ${BShade} red square.`);
            expect(
                stateVariables[await resolvePathToNodeIdx("CDescription")]
                    .stateValues.text,
            ).eq(`C is a ${CColor} point.`);
        }

        await test_items("light");
        await test_items("dark");
    });

    it("labelPosition handles extra spaces", async () => {
        const doenetML = `

        <graph>
          <point name="P" labelPosition="  upperLeft   " />
        </graph>
    `;

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("P")].stateValues
                .labelPosition,
        ).eq(`upperleft`);
    });

    it("avoidScientificNotation in point latex", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <point name="p1" x="0.000000000007" y="2000000000000000000000" />
  <point
    name="p2"
    x="0.000000000007"
    y="2000000000000000000000"
    avoidScientificNotation
  />
    `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        const p1Latex =
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.latex;
        const p2Latex =
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.latex;

        expect(p1Latex).match(/10\^{-12}|10\^\{21\}|10\^21/);
        expect(p2Latex).contain("0.000000000007");
        expect(p2Latex).contain("2000000000000000000000");
    });

    it(
        "referencing a point directly in its own label works",
        { tags: principle("NAMES-1.7") },
        async () => {
            // Regression test for: https://github.com/Doenet/DoenetML/issues/1333
            // `<label>$a</label>` inside point `a` should display the point's
            // coordinates (same as `$a.coords`), not an error.
            // Also covers context-aware fallback selection:
            // - $a directly in <label>
            // - $a via transparent <group> inside <label>
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
  <point name="a">(2,3)
    <label>$a</label>
  </point>
  <point name="ref">(2,3)
    <label>$ref.coords</label>
  </point>
  <point name="viaGroup">(2,3)
    <label><group>$viaGroup</group></label>
  </point>
</graph>
`,
            });

            const aIdx = await resolvePathToNodeIdx("a");
            const refIdx = await resolvePathToNodeIdx("ref");
            const viaGroupIdx = await resolvePathToNodeIdx("viaGroup");

            async function check_labels(x: number, y: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const aLabel = stateVariables[aIdx].stateValues.label;
                const refLabel = stateVariables[refIdx].stateValues.label;
                const viaGroupLabel =
                    stateVariables[viaGroupIdx].stateValues.label;

                // $a (self-reference) should give same result as $ref.coords
                expect(aLabel).eq(refLabel);
                // $viaGroup inside a transparent <group> should also match
                expect(viaGroupLabel).eq(refLabel);

                expect(
                    stateVariables[aIdx].stateValues.xs.map((v: any) => v.tree),
                ).eqls([x, y]);
                expect(
                    stateVariables[refIdx].stateValues.xs.map(
                        (v: any) => v.tree,
                    ),
                ).eqls([x, y]);
                expect(
                    stateVariables[viaGroupIdx].stateValues.xs.map(
                        (v: any) => v.tree,
                    ),
                ).eqls([x, y]);
            }

            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors.length).eq(0);

            // Initial state: all points at (2, 3), labels non-empty
            const initialStateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const initialLabel = initialStateVariables[aIdx].stateValues.label;
            expect(typeof initialLabel).eq("string");
            expect(initialLabel.length).greaterThan(0);
            await check_labels(2, 3);

            // Move point a and verify its label updates
            await movePoint({ componentIdx: aIdx, x: -4, y: 7, core });
            await movePoint({ componentIdx: refIdx, x: -4, y: 7, core });
            await movePoint({ componentIdx: viaGroupIdx, x: -4, y: 7, core });
            await check_labels(-4, 7);

            // Move again
            await movePoint({ componentIdx: aIdx, x: 0, y: -1, core });
            await movePoint({ componentIdx: refIdx, x: 0, y: -1, core });
            await movePoint({ componentIdx: viaGroupIdx, x: 0, y: -1, core });
            await check_labels(0, -1);
        },
    );

    it(
        "self-referential point in label works via m, math, boolean contexts",
        { tags: principle("NAMES-1.7") },
        async () => {
            // <m>, <math>, and <boolean> are all recognized contexts, so a
            // self-referential $a inside them within a <label> should resolve
            // to the point's coordinates rather than error.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
  <point name="viaM">(2,3)
    <label><m>$viaM</m></label>
  </point>
  <point name="viaMath">(2,3)
    <label><math>$viaMath</math></label>
  </point>
  <point name="viaBoolean">(2,3)
    <label><boolean>$viaBoolean</boolean></label>
  </point>
  <point name="ref">(2,3)
    <label>$ref.coords</label>
  </point>
</graph>
`,
            });

            const viaMIdx = await resolvePathToNodeIdx("viaM");
            const viaMathIdx = await resolvePathToNodeIdx("viaMath");
            const viaBooleanIdx = await resolvePathToNodeIdx("viaBoolean");
            const refIdx = await resolvePathToNodeIdx("ref");

            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors.length).eq(0);

            async function check_labels(x: number, y: number) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const viaMLabel = stateVariables[viaMIdx].stateValues.label;
                const viaMathLabel =
                    stateVariables[viaMathIdx].stateValues.label;
                const viaBooleanLabel =
                    stateVariables[viaBooleanIdx].stateValues.label;

                // All three should be non-empty strings
                expect(typeof viaMLabel).eq("string");
                expect(viaMLabel.length).greaterThan(0);
                expect(typeof viaMathLabel).eq("string");
                expect(viaMathLabel.length).greaterThan(0);
                expect(typeof viaBooleanLabel).eq("string");
                expect(viaBooleanLabel.length).greaterThan(0);

                // <m> and <math> both render math, so they should match $ref.coords
                const refLabel = stateVariables[refIdx].stateValues.label;
                expect(viaMLabel).eq(refLabel);
                expect(viaMathLabel).eq(refLabel);

                expect(
                    stateVariables[viaMIdx].stateValues.xs.map(
                        (v: any) => v.tree,
                    ),
                ).eqls([x, y]);
            }

            await check_labels(2, 3);

            await movePoint({ componentIdx: viaMIdx, x: -1, y: 4, core });
            await movePoint({ componentIdx: viaMathIdx, x: -1, y: 4, core });
            await movePoint({ componentIdx: viaBooleanIdx, x: -1, y: 4, core });
            await movePoint({ componentIdx: refIdx, x: -1, y: 4, core });
            await check_labels(-1, 4);
        },
    );

    it(
        "self-referential point works via number context and via adapted inner point",
        { tags: principle("NAMES-1.7") },
        async () => {
            // <number> is a recognized context (qualitatively similar to <math>).
            // An inner <point> also works because point adapts to coords, a math subtype.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
  <point name="viaNumber">(2,3)
    <label><number>$viaNumber</number></label>
  </point>
  <point name="viaInnerPoint">(2,3)
    <label><point>$viaInnerPoint</point></label>
  </point>
</graph>
`,
            });

            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors.length).eq(0);

            const viaNumberIdx = await resolvePathToNodeIdx("viaNumber");
            const viaInnerPointIdx =
                await resolvePathToNodeIdx("viaInnerPoint");

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const viaNumberLabel =
                stateVariables[viaNumberIdx].stateValues.label;
            const viaInnerPointLabel =
                stateVariables[viaInnerPointIdx].stateValues.label;

            expect(typeof viaNumberLabel).eq("string");
            expect(viaNumberLabel.length).greaterThan(0);
            expect(typeof viaInnerPointLabel).eq("string");
            expect(viaInnerPointLabel.length).greaterThan(0);

            // Labels update when the point moves (inner-point case tracks coords;
            // number context renders NaN for a non-scalar, which is acceptable)
            await movePoint({ componentIdx: viaNumberIdx, x: 5, y: -2, core });
            await movePoint({
                componentIdx: viaInnerPointIdx,
                x: 5,
                y: -2,
                core,
            });
            const sv2 = await core.returnAllStateVariables(false, true);
            expect(sv2[viaInnerPointIdx].stateValues.label).not.eq(
                viaInnerPointLabel,
            );
        },
    );

    it("self-reference inside a nonsensical context like <section> still errors", async () => {
        // Components like <section> are not in the recognized rendering-context
        // list and don't make sense inside a <label>. The reference there is
        // a copy of the point inside its own label, and the
        // circular-dependency error is the expected outcome in such cases.
        const { core } = await createTestCore({
            doenetML: `
<point name="a">(2,3)
  <label><section>$a</section></label>
</point>
`,
        });

        const diagnostics = getDiagnosticsByType(core);
        expect(diagnostics.errors.length).greaterThan(0);
        expect(diagnostics.errors[0].message).contain(
            "Circular dependency detected",
        );
    });

    it(
        "self-reference as an <answer>'s award compares the point's coordinates",
        { tags: ["internal"] },
        async () => {
            // The award reads the point through its `coords` adapter, so the
            // reference reads `a.coords` (a value reference, Doenet/DoenetML#2128)
            // rather than copying the point into its own label: no cycle.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<point name="a">(2,3)
  <label><answer name="ans">$a</answer></label>
</point>
`,
            });

            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors.length).eq(0);

            const ansIdx = await resolvePathToNodeIdx("ans");
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const mathInputIdx =
                stateVariables[ansIdx].stateValues.inputChildren[0]
                    .componentIdx;

            await updateMathInputValue({
                latex: "(2,3)",
                componentIdx: mathInputIdx,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[ansIdx].stateValues.creditAchieved).eq(1);

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("a"),
                x: 5,
                y: -1,
                core,
            });
            await submitAnswer({ componentIdx: ansIdx, core });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[ansIdx].stateValues.creditAchieved).eq(0);
        },
    );

    // A constrained point whose position is essential used to be unloadable
    // once it had been dragged (#1939). Persistence strips the math-expression
    // class from `unconstrainedXs` on the way out, so the position comes back
    // as a bare number; the constraint machinery reads that variable directly
    // and called a math-expression method on it, which threw during initial
    // dependency resolution and so took the whole document with it. Because the
    // bad value was already saved, every later load failed the same way and the
    // reader could not recover.
    //
    // `movePoint` is the action the graph renderer dispatches on a drag, and
    // the second core is given exactly the state the first one handed its host.
    async function dragThenReload(doenetML: string) {
        const first = await createTestCore({ doenetML });
        const pIdx = await first.resolvePathToNodeIdx("P");
        await movePoint({
            componentIdx: pIdx,
            x: 1.7,
            y: 0.4,
            core: first.core,
        });

        const movedTo = (await first.core.returnAllStateVariables(false, true))[
            pIdx
        ].stateValues.xs.map((x: any) => x.evaluate_to_constant());

        await first.core.saveImmediately();
        const savedState = first.scoreState.state as string;
        expect(
            savedState,
            "nothing was saved, so the reload proves nothing",
        ).toContain("unconstrainedXs");

        const second = await createTestCore({
            doenetML,
            initialState: savedState,
        });
        const reloadedTo = (
            await second.core.returnAllStateVariables(false, true)
        )[await second.resolvePathToNodeIdx("P")].stateValues.xs.map((x: any) =>
            x.evaluate_to_constant(),
        );

        return { movedTo, reloadedTo };
    }

    it(
        "a dragged point constrained to a function survives a reload",
        { tags: principle("point.drag-saved") },
        async () => {
            const { movedTo, reloadedTo } = await dragThenReload(`
<graph>
  <function name="f">-0.25*x^3+1.5*x+1</function>
  <point name="P"><constrainTo>$f</constrainTo></point>
</graph>
`);

            // Dragging to x=1.7 puts the point on the curve, not where the pointer
            // went, and the reload has to land in the same place.
            expect(movedTo[0]).closeTo(1.7, 1e-12);
            expect(movedTo[1]).closeTo(2.32175, 1e-12);
            expect(reloadedTo[0]).closeTo(movedTo[0], 1e-12);
            expect(reloadedTo[1]).closeTo(movedTo[1], 1e-12);
        },
    );

    it(
        "a dragged point attracted to a function survives a reload",
        { tags: principle("point.drag-saved") },
        async () => {
            // `attractTo` reaches the same nearest-point code by a different route,
            // and unlike `constrainTo` it leaves the point where it was dragged.
            const { movedTo, reloadedTo } = await dragThenReload(`
<graph>
  <function name="f">-0.25*x^3+1.5*x+1</function>
  <point name="P"><attractTo>$f</attractTo></point>
</graph>
`);

            // The drag is pinned to a literal as well as compared with the reload:
            // `set` also runs on the ordinary drag path, so a hook that mangled the
            // position on both paths alike would satisfy the comparison on its own.
            expect(movedTo[0]).closeTo(1.7, 1e-12);
            expect(movedTo[1]).closeTo(0.4, 1e-12);
            expect(reloadedTo[0]).closeTo(movedTo[0], 1e-12);
            expect(reloadedTo[1]).closeTo(movedTo[1], 1e-12);
        },
    );

    it(
        "a dragged endpoint constrained to a function survives a reload",
        { tags: principle("SAVING-2.1") },
        async () => {
            // `<endpoint>` extends `<point>`, so it inherits both the essential
            // location variable and the fix.
            const doenetML = `
<graph>
  <function name="f">-0.25*x^3+1.5*x+1</function>
  <lineSegment name="ls">
    <endpoint name="e1"><constrainTo>$f</constrainTo></endpoint>
    <endpoint name="e2">(2,0)</endpoint>
  </lineSegment>
</graph>
`;
            const first = await createTestCore({ doenetML });
            const e1 = await first.resolvePathToNodeIdx("e1");
            await movePoint({
                componentIdx: e1,
                x: 1.7,
                y: 0.4,
                core: first.core,
            });
            await first.core.saveImmediately();

            const second = await createTestCore({
                doenetML,
                initialState: first.scoreState.state as string,
            });
            const reloaded = (
                await second.core.returnAllStateVariables(false, true)
            )[await second.resolvePathToNodeIdx("e1")].stateValues.xs.map(
                (x: any) => x.evaluate_to_constant(),
            );

            expect(reloaded[0]).closeTo(1.7, 1e-12);
            expect(reloaded[1]).closeTo(2.32175, 1e-12);
        },
    );

    it(
        "a dragged equilibriumPoint constrained to a function survives a reload",
        { tags: principle("SAVING-2.1") },
        async () => {
            // The other component that extends `<point>` and so reaches the same
            // essential location variable. It is checked separately from
            // `<endpoint>` because an author writes it on its own, not as part of
            // another component.
            const { movedTo, reloadedTo } = await dragThenReload(`
<graph>
  <function name="f">-0.25*x^3+1.5*x+1</function>
  <equilibriumPoint name="P"><constrainTo>$f</constrainTo></equilibriumPoint>
</graph>
`);

            expect(movedTo[0]).closeTo(1.7, 1e-12);
            expect(movedTo[1]).closeTo(2.32175, 1e-12);
            expect(reloadedTo[0]).closeTo(movedTo[0], 1e-12);
            expect(reloadedTo[1]).closeTo(movedTo[1], 1e-12);
        },
    );

    it(
        "coordinates written as a child of a copy set its coordinates, as `xs` does",
        { tags: principle("COPIES-1.10") },
        async () => {
            // The child `(3,4)` is sugar for `xs="3 4"`, also on a `copy`,
            // which it takes precedence over the source with (#2395), whether
            // the source wrote its coordinates as a child or as `xs`. On an
            // `extend` it is an error at load (REFERENCES-1.9): an extend of a point is
            // the same point, and can't be given more. A written `xs` comes
            // before the content (VALUES-2.6), so `plain`'s content isn't used, with a
            // warning.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="show"/>
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q" xs="1 2"/>
      <point name="C0" copy="$P">(3,4)</point>
      <point name="E0" extend="$P">(3,4)</point>
      <point name="CQ0" copy="$Q">(3,4)</point>
      <point name="EQ0" extend="$Q">(3,4)</point>
      <point name="X0" copy="$P" xs="3 4"/>
      <point name="XE0" extend="$P" xs="3 4"/>
      <point name="L0" copy="$P"><label>L</label>(3,4)</point>
      <point name="R0" copy="$P">(3, $P.x)</point>
      <point name="W0" extend="$P" xs="5 6">(3,4)</point>
      <point name="plain" xs="5 6">(3,4)</point>
      <point name="T0" copy="$P">(3,4,5)</point>
    </graph>
    <conditionalContent condition="$show">
      <graph>
        <point name="C1" copy="$P">(3,4)</point>
        <point name="E1" extend="$P">(3,4)</point>
        <point name="CQ1" copy="$Q">(3,4)</point>
        <point name="EQ1" extend="$Q">(3,4)</point>
        <point name="X1" copy="$P" xs="3 4"/>
      </graph>
    </conditionalContent>
    `,
            });

            async function coordsOf(names: string[]) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const coords: Record<string, any[]> = {};
                for (const name of names) {
                    coords[name] = stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.xs.map((x: any) => x.tree);
                }
                return coords;
            }

            const atLoad = ["C0", "CQ0", "X0", "XE0", "L0"];
            const expected = Object.fromEntries(
                atLoad.map((name) => [name, [3, 4]]),
            );

            expect(await coordsOf(atLoad)).eqls(expected);
            expect(await coordsOf(["R0", "plain", "T0"])).eqls({
                R0: [3, 1],
                plain: [5, 6],
                T0: [3, 4, 5],
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("L0")].stateValues
                    .label,
            ).eq("L");
            const { errors, warnings } = getDiagnosticsByType(core);
            expect(
                warnings.map((e: any) => [e.code, e.position?.start.line]),
            ).eqls([["doenet-w0202", 15]]);
            expect(
                errors.map((e: any) => [e.code, e.position?.start.line]),
            ).eqls([
                ["doenet-e0057", 7],
                ["doenet-e0057", 9],
                ["doenet-e0057", 14],
                ["doenet-e0057", 21],
                ["doenet-e0057", 23],
            ]);
            for (const name of ["E0", "EQ0", "W0"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)]
                        ?.componentType,
                    name,
                ).not.eq("point");
            }

            // after the sources are dragged, and for copies made afterwards
            for (const name of ["P", "Q"]) {
                await movePoint({
                    componentIdx: await resolvePathToNodeIdx(name),
                    x: 7,
                    y: 8,
                    core,
                });
            }
            expect(await coordsOf(atLoad)).eqls(expected);
            expect((await coordsOf(["R0"])).R0).eqls([3, 7]);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("show"),
                core,
            });
            const later = ["C1", "CQ1", "X1"];
            expect(await coordsOf([...atLoad, ...later])).eqls({
                ...expected,
                ...Object.fromEntries(later.map((name) => [name, [3, 4]])),
            });
        },
    );

    // A coordinate `z` adds past those of a short `xs` or content holds its
    // own value, so a drag keeps what it writes to the middle coordinate,
    // as for a vector (VALUES-2.6).
    it(
        "a drag keeps a coordinate past those of xs or the content",
        { tags: principle("point.attributes", "point.drag-keeps-dimension") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<graph>
  <point name="A" z="7" xs="1" />
  <point name="B" z="7">(1)</point>
  <point name="C" z="7"><point>(1)</point></point>
  <point name="D" z="7"><vector>(1)</vector></point>
  <vector name="V" z="7" xs="1" />
  <vector name="W" z="7">(1)</vector>
</graph>
  `,
            });

            const points = ["A", "B", "C", "D"];
            const vectors = ["V", "W"];
            const values = async () => {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const result: Record<string, any> = {};
                for (const name of points) {
                    result[name] = stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.xs.map((v) => v.tree);
                }
                for (const name of vectors) {
                    result[name] = stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.displacement.map((v) => v.tree);
                }
                return result;
            };

            expect(await values()).eqls(
                Object.fromEntries(
                    [...points, ...vectors].map((name) => [name, [1, 0, 7]]),
                ),
            );

            for (const name of points) {
                await movePoint({
                    core,
                    componentIdx: await resolvePathToNodeIdx(name),
                    x: -1,
                    y: -2,
                });
            }
            for (const name of vectors) {
                await moveVector({
                    core,
                    componentIdx: await resolvePathToNodeIdx(name),
                    headcoords: [-1, -2],
                });
            }
            expect(await values()).eqls(
                Object.fromEntries(
                    [...points, ...vectors].map((name) => [name, [-1, -2, 7]]),
                ),
            );
        },
    );
});
