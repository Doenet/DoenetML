import { describe, expect, it, vi } from "vitest";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import { movePoint, updateMathInputValue } from "../utils/actions";
import { PublicDoenetMLCore } from "../../CoreWorker";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import { principle } from "../principles/principle";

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
  <point name="T" x="1" y="3"><constrainToAngles><mathList>0, pi/3</mathList></constrainToAngles></point>
  <point name="U" x="1" y="3"><constrainToAngles><angle>0</angle><angle degrees="60"/></constrainToAngles></point>
</graph>
`,
        });

        // a list is one angle per entry; an `<angle>` in
        // degrees is its radians
        for (const name of ["P", "Q", "R", "S", "T", "U"]) {
            const { x, y } = await getXY(core, resolvePathToNodeIdx, name);
            const [ex, ey] = onNearestAngle(1, 3, [0, Math.PI / 3]);
            expect(x, name).closeTo(ex, 1e-12);
            expect(y, name).closeTo(ey, 1e-12);
        }
    });

    it(
        "angles written as text are a list, split by LISTS-1.6",
        { tags: [...principle("LISTS-1.6"), "internal"] },
        async () => {
            // the text is a list of angles (LISTS-1.6, angles decided on review of
            // #2733): by commas if there is one outside brackets, else by
            // spaces, so `$a $b` and `pi/4 3pi/4` are two angles, and a single
            // angle is written without spaces (`3pi/4`, `45deg`,
            // `$a+pi/4`); `3 pi / 4` is the angles 3, π and 4 (`/` is no
            // number, dropped with `doenet-w0222`); a reference to a list is
            // one angle per entry (a `<math>` holding one would be `doenet-e0098`)
            const doenetML = `
<list name="l">0 pi</list>
<math name="a">pi/3</math>
<math name="b">pi/2</math>
<mathList name="al">pi/4, pi/2</mathList>
<graph>
  <point name="P"><constrainToAngles name="unspaced">3pi/4</constrainToAngles></point>
  <point name="Q"><attractToAngles name="degrees">45deg</attractToAngles></point>
  <point name="R"><constrainToAngles name="list">$l</constrainToAngles></point>
  <point name="S"><constrainToAngles name="refs">$a, $l</constrainToAngles></point>
  <point name="T"><constrainToAngles name="sum">$a+pi/4</constrainToAngles></point>
  <point name="U"><attractToAngles name="mathOfTwo">$al</attractToAngles></point>
  <point name="V"><constrainToAngles name="bySpaces">pi/4 3pi/4</constrainToAngles></point>
  <point name="W"><constrainToAngles name="byCommas">0, pi/2, pi</constrainToAngles></point>
  <point name="X"><constrainToAngles name="twoMaths">$a $b</constrainToAngles></point>
  <point name="Y"><constrainToAngles name="spaced">3 pi / 4</constrainToAngles></point>
  <point name="Z"><constrainToAngles name="commaKeepsSpaces">3 pi / 4, 0</constrainToAngles></point>
</graph>
`;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const angles = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .angles;
            for (const [name, expected] of [
                ["unspaced", [(3 * Math.PI) / 4]],
                ["degrees", [Math.PI / 4]],
                ["list", [0, Math.PI]],
                ["refs", [Math.PI / 3, 0, Math.PI]],
                ["sum", [Math.PI / 3 + Math.PI / 4]],
                // a reference to a list: one angle per entry
                ["mathOfTwo", [Math.PI / 4, Math.PI / 2]],
                ["bySpaces", [Math.PI / 4, (3 * Math.PI) / 4]],
                ["byCommas", [0, Math.PI / 2, Math.PI]],
                ["twoMaths", [Math.PI / 3, Math.PI / 2]],
                ["spaced", [3, Math.PI, 4]],
                ["commaKeepsSpaces", [(3 * Math.PI) / 4, 0]],
            ] as const) {
                const found = await angles(name);
                expect(found.length, name).eq(expected.length);
                expected.forEach((angle, i) =>
                    expect(found[i], name).closeTo(angle, 1e-12),
                );
            }
            expect(
                besideTypedListTagDeprecations(
                    (core as any).core.diagnostics as any[],
                    doenetML,
                )
                    .filter((d: any) => d.type !== "accessibility")
                    .map((d: any) => [d.code, d.position?.start.line]),
                // `spaced`, line 16: `/`
            ).eqls([["doenet-w0222", 16]]);
        },
    );

    it(
        "what is no angle is dropped with a warning naming it",
        { tags: ["internal"] },
        async () => {
            // An angle with no numerical value is dropped with `doenet-w0222`
            // (decided on review of #2733): a piece of text (`/` of `3 pi /
            // 4`, which is 3, π and 4, split by spaces), suggesting how to
            // write one angle, and a value (a reference to a math `t`). Not
            // for a blank already reported (`$l + 1`, `doenet-w0203`), nor
            // for spellings that give only angles. Withdrawn once the value
            // is a number.
            const cases: [string, string, string[]][] = [
                ["spaced", "3 pi / 4", ["text", "`/`"]],
                ["degrees", "45 deg", ["text", "`deg`"]],
                ["sum", "$a + pi/4", ["text", "`+`"]],
                ["symbol", "t", ["text", "`t`"]],
                ["commaSymbol", "pi/4, t", ["text", "`t`"]],
                ["two", "pi/4 3 deg t", ["text", "`deg` and `t`"]],
                ["refSymbol", "$tm", ["value", "`t`"]],
                ["refSymbolSum", "$tm + 1, 0", ["value", "`t + 1`"]],
                ["mathOfTwo", "$al", ["value", "`t`"]],
                ["listOfSymbols", "$sl", ["value", "`a`"]],
                ["mathChild", "<math>t</math>", ["value", "`t`"]],
                ["textAndRef", "$tm deg", ["text", "`deg`", "value", "`t`"]],
                ["unspaced", "3pi/4", []],
                ["unspacedDegrees", "45deg", []],
                ["unspacedSum", "$a+pi/4", []],
                ["twoMaths", "$a $b", []],
                ["listAndText", "$l, pi/4", []],
                ["angle", "<angle>pi/4</angle>", []],
                ["angleDegrees", "<angle>45 deg</angle>", []],
                ["commaKeepsSpaces", "3 pi / 4, 0", []],
                ["listOperand", "$l, $l + 1", []],
            ];
            for (const tag of ["constrainToAngles", "attractToAngles"]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<list name="l">0 pi</list>
<list name="sl">a pi</list>
<math name="a">pi/3</math>
<math name="b">pi/2</math>
<mathInput name="mi">t</mathInput>
<math name="tm">$mi</math>
<mathList name="al">pi/4, t</mathList>
<graph>
${cases.map(([name, inner]) => `  <point name="P${name}" x="1" y="3"><${tag} name="${name}">${inner}</${tag}></point>`).join("\n")}
</graph>
`,
                });
                const warningsAt = (name: string) =>
                    (core as any).core.diagnostics
                        .filter(
                            (d: any) =>
                                d.code === "doenet-w0222" &&
                                d.position?.start.line ===
                                    cases.findIndex(([n]) => n === name) + 10,
                        )
                        .flatMap((d: any) => {
                            expect(d.args.componentType).eq(tag);
                            expect(d.type).eq("warning");
                            return [
                                d.args.reason,
                                d.args.dropped.list.join(" and "),
                            ];
                        });
                await core.returnAllStateVariables(false, true);
                for (const [name, , expected] of cases) {
                    expect(warningsAt(name), `${tag} ${name}`).eqls(expected);
                }
                const spaced = (core as any).core.diagnostics.find(
                    (d: any) =>
                        d.code === "doenet-w0222" && d.args.reason === "text",
                );
                expect(spaced.message).eq(
                    `\`/\` is not a number, so the \`<${tag}>\` ignores it. Angles written as text are separated by commas, or by spaces when there is no comma, so write one angle without spaces, such as \`3pi/4\` or \`45deg\`, separate angles with commas, or write an angle as an \`<angle>\` or a \`<math>\`.`,
                );
                // the referenced math becomes a number: its warnings are withdrawn
                await updateMathInputValue({
                    latex: "\\pi/6",
                    componentIdx: await resolvePathToNodeIdx("mi"),
                    core,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const angles =
                    stateVariables[await resolvePathToNodeIdx("refSymbol")]
                        .stateValues.angles;
                expect(angles.length).eq(1);
                expect(angles[0]).closeTo(Math.PI / 6, 1e-12);
                expect(warningsAt("refSymbol"), tag).eqls([]);
                expect(warningsAt("refSymbolSum"), tag).eqls([]);
                expect(warningsAt("textAndRef"), tag).eqls(["text", "`deg`"]);
            }
        },
    );

    it("a copy of what drops an angle reports it once", async () => {
        // A copy of the point copies its constraint, whose angles are
        // copies, not pieces of text: it names the `deg` as the original
        // does, so `doenet-w0222` is reported once, not again as a value.
        for (const tag of ["constrainToAngles", "attractToAngles"]) {
            const { core } = await createTestCore({
                doenetML: `
<graph>
  <point name="P" x="1" y="3"><${tag}>45 deg</${tag}></point>
  <point extend="$P" name="Q"/>
  <point copy="$P" name="R"/>
</graph>
`,
            });
            await core.returnAllStateVariables(false, true);
            expect(
                (core as any).core.diagnostics
                    .filter((d: any) => d.code === "doenet-w0222")
                    .map((d: any) => [
                        d.position?.start.line,
                        d.args.reason,
                        d.args.dropped.list,
                    ]),
                tag,
            ).eqls([[3, "text", ["`deg`"]]]);
        }
    });

    it(
        "a list among other angles gives its items as angles",
        { tags: [...principle("LISTS-1.6"), "internal"] },
        async () => {
            // a list used in `<constrainToAngles>` gives its items, beside the
            // other angles written there (decided 2026-12-01), the text split
            // as a list (LISTS-1.6): `$a $b $l` is a, b and the items; a list
            // that is an operand within an entry (`$l + 1` between commas, or
            // `$l $m` between commas, their product) is still the mismatch
            // (LISTS-1.7)
            const pi = Math.PI;
            const cases: [string, string, number[], string[]][] = [
                ["listThenText", "$l, pi/4", [0, pi, pi / 4], []],
                ["textThenList", "pi/4, $l", [pi / 4, 0, pi], []],
                ["textListText", "pi/4, $l, pi/2", [pi / 4, 0, pi, pi / 2], []],
                ["twoLists", "$l $m", [0, pi, pi / 2, (3 * pi) / 2], []],
                ["listThenMath", "$l, $a", [0, pi, pi / 3], []],
                ["mathThenList", "$a $l", [pi / 3, 0, pi], []],
                ["sequenceThenText", "$s, pi/4", [1, 2, pi / 4], []],
                ["listThenSpaced", "$l, 3 pi / 4", [0, pi, (3 * pi) / 4], []],
                // two maths next to each other are two angles (LISTS-1.6)
                ["twoMaths", "$a $b", [pi / 3, pi / 2], []],
                ["twoMathsAndList", "$a $b $l", [pi / 3, pi / 2, 0, pi], []],
                ["listThenTextBySpaces", "$l pi/4", [0, pi, pi / 4], []],
                ["listOperand", "$l, $l + 1", [0, pi], ["doenet-w0203"]],
                [
                    "listsMultipliedBetweenCommas",
                    "$l $m, pi",
                    [pi],
                    ["doenet-w0203", "doenet-w0203"],
                ],
            ];
            for (const tag of ["constrainToAngles", "attractToAngles"]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
<list name="l">0 pi</list>
<mathList name="m">pi/2 3pi/2</mathList>
<math name="a">pi/3</math>
<math name="b">pi/2</math>
<sequence name="s" from="1" to="2"/>
<graph>
${cases.map(([name, inner]) => `  <point name="P${name}" x="1" y="3"><${tag} name="${name}">${inner}</${tag}></point>`).join("\n")}
</graph>
`,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (const [name, , expected, codes] of cases) {
                    const found =
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.angles;
                    expect(found.length, `${tag} ${name}`).eq(expected.length);
                    expected.forEach((angle, i) =>
                        expect(found, `${tag} ${name}`).toSatisfy(
                            (f: number[]) =>
                                f.some((x) => Math.abs(x - angle) < 1e-12),
                        ),
                    );
                    const diagnostics = (core as any).core.diagnostics
                        .filter(
                            (d: any) =>
                                d.code === "doenet-w0203" &&
                                d.position?.start.line ===
                                    cases.findIndex(([n]) => n === name) + 8,
                        )
                        .map((d: any) => d.code);
                    expect(diagnostics, `${tag} ${name}`).eqls(codes);
                }
                // a point dragged near an item of a list, or near an angle
                // written beside it, lands on it (within `<attractToAngles>`'s
                // threshold)
                for (const [mx, my] of [
                    [-3, 0.05],
                    [2, 2.1],
                ]) {
                    await movePoint({
                        componentIdx:
                            await resolvePathToNodeIdx("PlistThenText"),
                        x: mx,
                        y: my,
                        core,
                    });
                    const { x, y } = await getXY(
                        core,
                        resolvePathToNodeIdx,
                        "PlistThenText",
                    );
                    const [ex, ey] = onNearestAngle(mx, my, [0, pi, pi / 4]);
                    expect(x).closeTo(ex, 1e-12);
                    expect(y).closeTo(ey, 1e-12);
                }
                await movePoint({
                    componentIdx: await resolvePathToNodeIdx("PtwoLists"),
                    x: 0.05,
                    y: -2,
                    core,
                });
                const { x, y } = await getXY(
                    core,
                    resolvePathToNodeIdx,
                    "PtwoLists",
                );
                const r = Math.sqrt(0.05 ** 2 + 4);
                expect(x).closeTo(0, 1e-12);
                expect(y).closeTo(-r, 1e-12);
            }
        },
    );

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
