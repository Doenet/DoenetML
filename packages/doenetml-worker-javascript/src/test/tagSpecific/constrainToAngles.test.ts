import { describe, expect, it, vi } from "vitest";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import { movePoint } from "../utils/actions";
import { PublicDoenetMLCore } from "../../CoreWorker";
import { getDiagnosticsByType } from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

async function getXY(
    core: PublicDoenetMLCore,
    resolvePathToNodeIdx: ResolvePathToNodeIdx,
    name: string,
) {
    const stateVariables = await core.returnAllStateVariables(false, true);
    const sv = stateVariables[await resolvePathToNodeIdx(name)].stateValues;
    return {
        x: sv.xs[0].evaluate_to_constant(),
        y: sv.xs[1].evaluate_to_constant(),
        constraintUsed: sv.constraintUsed,
    };
}

/**
 * Where a point at (x, y) lands when moved to the nearest of `angles`
 * about `center`, keeping its distance from the center.
 */
function onNearestAngle(
    x: number,
    y: number,
    angles: number[],
    center = [0, 0],
) {
    const dx = x - center[0];
    const dy = y - center[1];
    const found = Math.atan2(dy, dx);
    let best = angles[0];
    let bestDist = Infinity;
    for (const angle of angles) {
        let d = Math.abs(angle - found) % (2 * Math.PI);
        d = Math.min(d, 2 * Math.PI - d);
        if (d < bestDist) {
            bestDist = d;
            best = angle;
        }
    }
    const r = Math.sqrt(dx * dx + dy * dy);
    return [center[0] + r * Math.cos(best), center[1] + r * Math.sin(best)];
}

describe("constrainToAngles and attractToAngles @group4", async () => {
    it("a point constrained to one angle loads and stays on it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph><point name="P" x="3" y="1"><constrainToAngles>pi/4</constrainToAngles></point></graph>
<p name="after">The rest renders.</p>
`,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("after")].stateValues
                .text,
        ).eq("The rest renders.");

        let { x, y, constraintUsed } = await getXY(
            core,
            resolvePathToNodeIdx,
            "P",
        );
        let [ex, ey] = onNearestAngle(3, 1, [Math.PI / 4]);
        expect(x).closeTo(ex, 1e-12);
        expect(y).closeTo(ey, 1e-12);
        expect(constraintUsed).eq(true);

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: -2,
            y: 5,
            core,
        });
        ({ x, y } = await getXY(core, resolvePathToNodeIdx, "P"));
        [ex, ey] = onNearestAngle(-2, 5, [Math.PI / 4]);
        expect(x).closeTo(ex, 1e-12);
        expect(y).closeTo(ey, 1e-12);

        expect(getDiagnosticsByType(core).errors).toEqual([]);
    });

    it("several angles, in a constraints wrapper, with a center", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph>
  <point name="P" x="3" y="2.5">
    <constrainToAngles center="(1,1)">0, pi/2, pi, 3pi/2</constrainToAngles>
  </point>
</graph>
`,
        });

        const angles = [0, Math.PI / 2, Math.PI, (3 * Math.PI) / 2];

        let { x, y } = await getXY(core, resolvePathToNodeIdx, "P");
        let [ex, ey] = onNearestAngle(3, 2.5, angles, [1, 1]);
        expect(x).closeTo(ex, 1e-12);
        expect(y).closeTo(ey, 1e-12);

        for (const [mx, my] of [
            [1.5, 5],
            [-4, 0],
            [0.5, -6],
        ]) {
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: mx,
                y: my,
                core,
            });
            ({ x, y } = await getXY(core, resolvePathToNodeIdx, "P"));
            [ex, ey] = onNearestAngle(mx, my, angles, [1, 1]);
            expect(x).closeTo(ex, 1e-12);
            expect(y).closeTo(ey, 1e-12);
        }
    });

    it("angles from references and as components", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<mathList name="angles">0 pi/3</mathList>
<math name="a">pi/3</math>
<graph>
  <point name="P" x="1" y="3"><constrainToAngles>$angles</constrainToAngles></point>
  <point name="Q" x="1" y="3"><constrainToAngles>0, $a</constrainToAngles></point>
  <point name="R" x="1" y="3"><constrainToAngles><angle>0</angle><angle>pi/3</angle></constrainToAngles></point>
  <point name="S" x="1" y="3"><constrainToAngles><number>0</number><math>pi/3</math></constrainToAngles></point>
  <point name="T" x="1" y="3"><constrainToAngles><math>0, pi/3</math></constrainToAngles></point>
  <point name="U" x="1" y="3"><constrainToAngles><angle>0</angle><angle degrees="60"/></constrainToAngles></point>
</graph>
`,
        });

        // a `<math>` that is a list is one angle per entry; an `<angle>` in
        // degrees is its radians
        for (const name of ["P", "Q", "R", "S", "T", "U"]) {
            const { x, y } = await getXY(core, resolvePathToNodeIdx, name);
            const [ex, ey] = onNearestAngle(1, 3, [0, Math.PI / 3]);
            expect(x, name).closeTo(ex, 1e-12);
            expect(y, name).closeTo(ey, 1e-12);
        }
    });

    it("an angle written with spaces or units is one angle; only references alone are a list", async () => {
        // text is one math, as an angle written out is (`3 pi / 4`,
        // `45 deg`); references alone (`$l`) are a list of angles, whose
        // entries are each an angle (D81), or one per entry of a math that
        // is a list
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<list name="l">0 pi</list>
<math name="a">pi/3</math>
<math name="al">pi/4, pi/2</math>
<graph>
  <point name="P"><constrainToAngles name="spaced">3 pi / 4</constrainToAngles></point>
  <point name="Q"><attractToAngles name="degrees">45 deg</attractToAngles></point>
  <point name="R"><constrainToAngles name="list">$l</constrainToAngles></point>
  <point name="S"><constrainToAngles name="refs">$a, $l</constrainToAngles></point>
  <point name="T"><constrainToAngles name="sum">$a + pi/4</constrainToAngles></point>
  <point name="U"><attractToAngles name="mathOfTwo">$al</attractToAngles></point>
</graph>
`,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const angles = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.angles;
        for (const [name, expected] of [
            ["spaced", [(3 * Math.PI) / 4]],
            ["degrees", [Math.PI / 4]],
            ["list", [0, Math.PI]],
            ["refs", [Math.PI / 3, 0, Math.PI]],
            ["sum", [Math.PI / 3 + Math.PI / 4]],
            // a reference to a math that is a list: one angle per entry
            ["mathOfTwo", [Math.PI / 4, Math.PI / 2]],
        ] as const) {
            const found = await angles(name);
            expect(found.length, name).eq(expected.length);
            expected.forEach((angle, i) =>
                expect(found[i], name).closeTo(angle, 1e-12),
            );
        }
        expect(
            (core as any).core.diagnostics
                .filter((d: any) => d.type !== "accessibility")
                .map((d: any) => d.code),
        ).eqls([]);
    });

    it("no angle that is a number leaves the point unconstrained", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph><point name="P" x="3" y="1"><constrainToAngles>t</constrainToAngles></point></graph>
`,
        });

        const { x, y, constraintUsed } = await getXY(
            core,
            resolvePathToNodeIdx,
            "P",
        );
        expect(x).eq(3);
        expect(y).eq(1);
        expect(constraintUsed).eq(false);
    });

    it("the nearest angle is found across the angle -pi = pi", async () => {
        // The old angular distance, ((a - b + pi) % 2pi) - pi, was wrong
        // when a - b < -pi (JavaScript's % keeps the sign), and picked pi/2
        // here.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph><point name="P" x="-5" y="1"><constrainToAngles>-3pi/4, pi/2</constrainToAngles></point></graph>
`,
        });

        const { x, y } = await getXY(core, resolvePathToNodeIdx, "P");
        const [ex, ey] = onNearestAngle(-5, 1, [(-3 * Math.PI) / 4]);
        expect(x).closeTo(ex, 1e-12);
        expect(y).closeTo(ey, 1e-12);
    });

    it("a center with no numerical value leaves the point unconstrained", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph>
  <point name="P" x="3" y="1"><constrainToAngles center="(a,1)">pi/4</constrainToAngles></point>
  <point name="Q" x="5" y="0.2"><attractToAngles center="(a,1)">0</attractToAngles></point>
</graph>
`,
        });

        for (const [name, ex, ey] of [
            ["P", 3, 1],
            ["Q", 5, 0.2],
        ] as const) {
            const { x, y, constraintUsed } = await getXY(
                core,
                resolvePathToNodeIdx,
                name,
            );
            expect(x, name).eq(ex);
            expect(y, name).eq(ey);
            expect(constraintUsed, name).eq(false);
        }
    });

    it("attractToAngles attracts only within its threshold", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph>
  <point name="P" x="5" y="0.2"><attractToAngles>0, pi/2</attractToAngles></point>
  <point name="Q" x="5" y="2"><attractToAngles>0, pi/2</attractToAngles></point>
  <point name="R" x="5" y="2"><attractToAngles threshold="3">0, pi/2</attractToAngles></point>
</graph>
`,
        });

        let { x, y, constraintUsed } = await getXY(
            core,
            resolvePathToNodeIdx,
            "P",
        );
        let [ex, ey] = onNearestAngle(5, 0.2, [0, Math.PI / 2]);
        expect(x).closeTo(ex, 1e-12);
        expect(y).closeTo(ey, 1e-12);
        expect(constraintUsed).eq(true);

        ({ x, y, constraintUsed } = await getXY(
            core,
            resolvePathToNodeIdx,
            "Q",
        ));
        expect(x).eq(5);
        expect(y).eq(2);
        expect(constraintUsed).eq(false);

        ({ x, y } = await getXY(core, resolvePathToNodeIdx, "R"));
        [ex, ey] = onNearestAngle(5, 2, [0, Math.PI / 2]);
        expect(x).closeTo(ex, 1e-12);
        expect(y).closeTo(ey, 1e-12);

        // moved near the vertical axis, P is attracted to it
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 0.1,
            y: 4,
            core,
        });
        ({ x, y } = await getXY(core, resolvePathToNodeIdx, "P"));
        [ex, ey] = onNearestAngle(0.1, 4, [0, Math.PI / 2]);
        expect(x).closeTo(ex, 1e-12);
        expect(y).closeTo(ey, 1e-12);

        // and far from both, it is left where it is
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 3,
            y: 3,
            core,
        });
        ({ x, y } = await getXY(core, resolvePathToNodeIdx, "P"));
        expect(x).eq(3);
        expect(y).eq(3);
    });

    it("an angle constraint in a 3D point does nothing", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<point name="P" x="3" y="1" z="2"><constrainToAngles>pi/4</constrainToAngles></point>
`,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const sv = stateVariables[await resolvePathToNodeIdx("P")].stateValues;
        expect(sv.xs.map((v) => v.evaluate_to_constant())).eqls([3, 1, 2]);
    });
});
