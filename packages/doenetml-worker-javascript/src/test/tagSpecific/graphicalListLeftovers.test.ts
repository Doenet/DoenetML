import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    moveCircle,
    moveLine,
    moveLineSegment,
    movePolygon,
    movePolyline,
    moveRay,
    moveVector,
    updateValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Leftovers of #2775 and #2778 (Doenet/DoenetML#2809): lists of points and
 * vectors written as a whole, from a list of another type, through an
 * `extend`, a property and a one-coordinate piece; angle brackets in a list
 * entry; a whole object dragged beside a point that isn't a number; and the
 * level and wording of the diagnostics of a dimension.
 */
describe("Lists of points and vectors, and dimensions @group4", async () => {
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        async function sv(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        }
        async function texts(name: string) {
            return (await sv(name)).entryTexts;
        }
        /** A point's or vector's coordinates */
        async function coords(name: string) {
            const values = await sv(name);
            return (values.coords ?? values.displacement).toString();
        }
        async function click(name: string) {
            await updateValue({
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        /** The diagnostics with `code`, as level and message */
        function diagnostics(code: string) {
            return core
                .core!.diagnostics.filter((d: any) => d.code === code)
                .map((d: any) => `${d.type}: ${d.message}`);
        }
        return {
            core,
            resolvePathToNodeIdx,
            sv,
            texts,
            coords,
            click,
            diagnostics,
        };
    }

    it(
        "a list of maths or vectors as newValue writes its points or vectors (ACTIONS-1.3, REFERENCES-2.2)",
        {
            tags: [...principle("ACTIONS-1.3", "REFERENCES-2.2"), "internal"],
        },
        async () => {
            const { texts, sv, click, diagnostics } = await load(`
    <mathList name="ml">(1,1) (2,2)</mathList>
    <vectorList name="vl0">(7,7) (8,8)</vectorList>
    <pointList name="pl">(0,0) (0,0)</pointList>
    <pointList name="pl2">(0,0) (0,0)</pointList>
    <vector name="V">(5,5)</vector>
    <vectorList name="vl">$V (0,0)</vectorList>
    <pointList name="shown">$ml</pointList>
    <updateValue name="u1" target="$pl" newValue="$ml"/>
    <updateValue name="u2" target="$pl2" newValue="$vl0"/>
    <updateValue name="u3" target="$vl" newValue="$ml"/>
    `);
            // a math of a list read as a point or vector is its value, as
            // `<point>$m</point>` is
            expect(await texts("shown")).eqls(["(1, 1)", "(2, 2)"]);

            await click("u1");
            expect(await texts("pl")).eqls(["(1, 1)", "(2, 2)"]);
            await click("u2");
            expect(await texts("pl2")).eqls(["(7, 7)", "(8, 8)"]);
            // the first entry is `V`, written through
            await click("u3");
            expect(await texts("vl")).eqls(["(1, 1)", "(2, 2)"]);
            expect((await sv("V")).displacement.map((x: any) => x.tree)).eqls([
                1, 1,
            ]);
            expect(diagnostics("doenet-w0223")).eqls([]);
        },
    );

    it(
        "an extend of a list whose entries come from elsewhere takes a write of as many (ACTIONS-1.2, REFERENCES-2.3)",
        {
            tags: [...principle("ACTIONS-1.2", "REFERENCES-2.3"), "internal"],
        },
        async () => {
            const { texts, coords, click, diagnostics } = await load(`
    <point name="P">(1,2)</point>
    <point name="Q">(3,4)</point>
    <pointList name="pl">$P</pointList>
    <pointList name="ple" extend="$pl"/>
    <pointList name="pl2">$P $Q (7,7)</pointList>
    <pointList name="ple2" extend="$pl2"/>
    <mathList name="ml">$P.x</mathList>
    <mathList name="mle" extend="$ml"/>
    <updateValue name="u1" target="$ple" newValue="(5,6)"/>
    <updateValue name="u2" target="$ple2" newValue="(1,1) (2,2) (3,3)"/>
    <updateValue name="u3" target="$mle" newValue="9"/>
    <updateValue name="u4" target="$ple" newValue="(5,6) (7,8)"/>
    `);
            await click("u1");
            expect(await texts("ple")).eqls(["(5, 6)"]);
            expect(await coords("P")).eq("(5, 6)");
            await click("u2");
            expect(await texts("pl2")).eqls(["(1, 1)", "(2, 2)", "(3, 3)"]);
            expect(await coords("Q")).eq("(2, 2)");
            await click("u3");
            expect(await coords("P")).eq("(9, 1)");
            expect(diagnostics("doenet-w0223")).eqls([]);

            // another count is refused, saying how many it has
            await click("u4");
            expect(await texts("ple")).eqls(["(9, 1)"]);
            expect(diagnostics("doenet-w0223")).eqls([
                "warning: This `<updateValue>` can't set `$ple`: its entries come from `$P`, so it can't change how many it has (1), and the new value has 2. Give the new value that many entries, or, to add entries, write a list of its own in it (`<list name=\"more\"/>`) and set that list.",
            ]);
        },
    );

    it(
        "an entry's displacement or coords of another dimension is refused, saying so (DIAGNOSTICS-2.1)",
        {
            tags: [...principle("DIAGNOSTICS-2.1"), "internal"],
        },
        async () => {
            const { texts, click, diagnostics } = await load(`
    <vectorList name="vl">(1,2) (3,4,5)</vectorList>
    <pointList name="pl">(1,2) (3,4,5)</pointList>
    <point name="P">(1,1)</point>
    <updateValue name="u1" target="$vl[1].displacement" newValue="(5,6,7)"/>
    <updateValue name="u2" target="$vl[2].displacement" newValue="(5,6)"/>
    <updateValue name="u3" target="$pl[1].coords" newValue="(5,6,7)"/>
    <updateValue name="u4" target="$vl[1].displacement" newValue="(5,6)"/>
    <updateValue name="u5" target="$pl[2].coords" newValue="(5,6,7)"/>
    <updateValue name="u6" target="$vl[1].displacement" newValue="$P+(1,1)"/>
    `);
            await click("u1");
            await click("u2");
            await click("u3");
            expect(await texts("vl")).eqls(["(1, 2)", "(3, 4, 5)"]);
            expect(await texts("pl")).eqls(["(1, 2)", "(3, 4, 5)"]);
            const refusal = (target: string, has: number, newHas: number) =>
                `warning: This \`<updateValue>\` can't set \`${target}\`: it has ${has} coordinates, and the new value has ${newHas}. An action doesn't change the dimension of a point, vector or other graphical object: give the new value ${has} coordinates.`;
            expect(diagnostics("doenet-w0223")).eqls([
                refusal("$vl[1].displacement", 2, 3),
                refusal("$vl[2].displacement", 3, 2),
                refusal("$pl[1].coords", 2, 3),
            ]);

            // its own dimension is taken, vector arithmetic as what it
            // evaluates to
            await click("u4");
            await click("u5");
            expect(await texts("vl")).eqls(["(5, 6)", "(3, 4, 5)"]);
            expect(await texts("pl")).eqls(["(1, 2)", "(5, 6, 7)"]);
            await click("u6");
            expect(await texts("vl")).eqls(["(2, 2)", "(3, 4, 5)"]);
            expect(diagnostics("doenet-w0223")).toHaveLength(3);
        },
    );

    it(
        "a bare one-coordinate piece is a literal piece of the list (ACTIONS-1.2)",
        {
            tags: [...principle("ACTIONS-1.2"), "internal"],
        },
        async () => {
            const { texts, click, diagnostics } = await load(`
    <pointList name="pl">(1,2) 2</pointList>
    <vectorList name="vl">(1,2) 2</vectorList>
    <pointList name="pl2">x (1,2)+(1,1)</pointList>
    <math name="a">3</math>
    <pointList name="pla">(1,2) $a+1</pointList>
    <updateValue name="u1" target="$pl" newValue="(1,2)"/>
    <updateValue name="u2" target="$vl" newValue="(1,2)"/>
    <updateValue name="u3" target="$pl2" newValue="(5,6) (7,8) (9,9)"/>
    <updateValue name="u4" target="$pla" newValue="(1,2)"/>
    `);
            expect(await texts("pl2")).eqls(["x", "(2, 3)"]);
            await click("u1");
            await click("u2");
            await click("u3");
            expect(await texts("pl")).eqls(["(1, 2)"]);
            expect(await texts("vl")).eqls(["(1, 2)"]);
            expect(await texts("pl2")).eqls(["(5, 6)", "(7, 8)", "(9, 9)"]);
            expect(diagnostics("doenet-w0223")).eqls([]);

            // a piece reading a reference comes from elsewhere
            await click("u4");
            expect(await texts("pla")).eqls(["(1, 2)", "4"]);
            expect(diagnostics("doenet-w0223")).toHaveLength(1);
        },
    );

    it(
        "angle brackets group a list entry, as the others do (LISTS-1.6)",
        {
            tags: [...principle("LISTS-1.6"), "internal"],
        },
        async () => {
            const { texts, diagnostics } = await load(`
    <pointList name="pl">⟨5,6⟩ (1,2)</pointList>
    <vectorList name="vl">⟨5,6⟩, ⟨0,3⟩</vectorList>
    <mathList name="ml">⟨5,6⟩ 7</mathList>
    <textList name="tl">⟨a,b⟩ c</textList>
    `);
            expect(await texts("pl")).eqls(["(5, 6)", "(1, 2)"]);
            expect(await texts("vl")).eqls(["(5, 6)", "(0, 3)"]);
            expect(await texts("ml")).eqls(["⟨5, 6⟩", "7"]);
            expect(await texts("tl")).eqls(["⟨a,b⟩", "c"]);
            expect(diagnostics("doenet-i0058")).eqls([]);
        },
    );

    /** Numbers, in arrays, up to rounding */
    function rounded(value: any): any {
        return Array.isArray(value)
            ? value.map(rounded)
            : Math.round(value * 1e9) / 1e9;
    }

    // A whole object dragged beside a point it holds fixed that isn't a
    // number doesn't move, as a fixed point doesn't, rather than moving the
    // others to `NaN`.
    for (const { name, component, numerical, move, keepsPlace } of [
        {
            name: "line segment",
            component: `<lineSegment name="o" endpoints="$F (1,2)"/>`,
            numerical: "numericalEndpoints",
            move: async (core: any, componentIdx: number) =>
                moveLineSegment({
                    componentIdx,
                    point1coords: [1, 1],
                    point2coords: [2, 4],
                    core,
                }),
        },
        {
            name: "line",
            component: `<line name="o" through="$F (1,2)"/>`,
            numerical: "numericalPoints",
            move: async (core: any, componentIdx: number) =>
                moveLine({
                    componentIdx,
                    point1coords: [1, 1],
                    point2coords: [2, 4],
                    core,
                }),
        },
        {
            name: "polygon",
            component: `<polygon name="o" vertices="$F (1,2) (3,4)"/>`,
            numerical: "numericalVertices",
            move: async (core: any, componentIdx: number) =>
                movePolygon({
                    componentIdx,
                    pointCoords: { 0: [1, 1], 1: [2, 4], 2: [4, 6] },
                    core,
                }),
        },
        {
            name: "polyline",
            component: `<polyline name="o" vertices="$F (1,2) (3,4)"/>`,
            numerical: "numericalVertices",
            move: async (core: any, componentIdx: number) =>
                movePolyline({
                    componentIdx,
                    pointCoords: { 0: [1, 1], 1: [2, 4], 2: [4, 6] },
                    core,
                }),
        },
        {
            name: "rectangle",
            component: `<rectangle name="o" vertices="$F (3,4)"/>`,
            numerical: "numericalVertices",
            move: async (core: any, componentIdx: number) =>
                movePolygon({
                    componentIdx,
                    pointCoords: {
                        0: [1, 1],
                        1: [4, 1],
                        2: [4, 5],
                        3: [1, 5],
                    },
                    core,
                }),
        },
        {
            name: "ray",
            component: `<ray name="o" endpoint="$F" through="(1,2)"/>`,
            numerical: "numericalThroughpoint",
            move: async (core: any, componentIdx: number) =>
                moveRay({
                    componentIdx,
                    endpointcoords: [1, 1],
                    throughcoords: [2, 4],
                    core,
                }),
        },
        {
            name: "vector",
            component: `<vector name="o" tail="$F" head="(1,2)"/>`,
            numerical: "numericalEndpoints",
            move: async (core: any, componentIdx: number) =>
                moveVector({
                    componentIdx,
                    tailcoords: [1, 1],
                    headcoords: [2, 4],
                    core,
                }),
        },
        {
            name: "circle",
            component: `<circle name="o" center="$F" through="(1,2)"/>`,
            numerical: "numericalThroughPoints",
            move: async (core: any, componentIdx: number) =>
                moveCircle({ componentIdx, cx: 3, cy: 3, core }),
            // about a fixed center, it keeps its radius only by staying
            keepsPlace: true,
        },
    ] as {
        name: string;
        component: string;
        numerical: string;
        move: (core: any, componentIdx: number) => Promise<void>;
        keepsPlace?: boolean;
    }[]) {
        it(
            `a whole ${name} beside a fixed point that isn't a number doesn't move (INTERACTION-1.4, INTERACTION-1.1)`,
            {
                tags: [
                    ...principle("INTERACTION-1.4", "INTERACTION-1.1"),
                    "internal",
                ],
            },
            async () => {
                for (const F of ["(x,0)", "(1,0)"]) {
                    const { core, resolvePathToNodeIdx, sv, coords } =
                        await load(`
    <graph><point name="F" fixed>${F}</point>${component}</graph>
    `);
                    const before = rounded((await sv("o"))[numerical]);
                    await move(core, await resolvePathToNodeIdx("o"));
                    const after = rounded((await sv("o"))[numerical]);
                    if (F === "(x,0)" || keepsPlace) {
                        expect(after).eqls(before);
                    } else {
                        // a fixed number: the others keep their place beside it
                        expect(after).not.eqls(before);
                    }

                    expect(await coords("F")).eq(F.replace(",", ", "));
                }
            },
        );
    }

    it(
        "a whole line segment with a blank endpoint doesn't move (INTERACTION-1.4, INTERACTION-1.1)",
        {
            tags: [
                ...principle("INTERACTION-1.4", "INTERACTION-1.1"),
                "internal",
            ],
        },
        async () => {
            const { core, resolvePathToNodeIdx, sv } = await load(`
    <math name="arr">[3,4]</math>
    <graph><lineSegment name="s" endpoints="$arr (1,2)"/></graph>
    `);
            const before = structuredClone((await sv("s")).numericalEndpoints);
            await moveLineSegment({
                componentIdx: await resolvePathToNodeIdx("s"),
                point1coords: [1, 1],
                point2coords: [2, 4],
                core,
            });
            expect((await sv("s")).numericalEndpoints).eqls(before);
            expect((await sv("arr")).text).eq("[3, 4]");
        },
    );

    it(
        "a list of literal points as newValue of a point is refused with a warning (DIAGNOSTICS-2.2)",
        {
            tags: principle("DIAGNOSTICS-2.2"),
        },
        async () => {
            const { coords, click, diagnostics } = await load(`
    <point name="P">(1,2)</point>
    <pointList name="Qs">(1,2,3) (4,5,6)</pointList>
    <updateValue name="u" target="$P" newValue="$Qs"/>
    `);
            await click("u");
            expect(await coords("P")).eq("(1, 2)");
            const refusals = diagnostics("doenet-w0223");
            expect(refusals.length).eq(1);
            // the blank the list leaves in a math never changes: the
            // DoenetML decides it
            expect(refusals[0]).match(/^warning: /);
        },
    );

    it(
        "a copy's own tail of another dimension is a warning; from an input, an info (DIAGNOSTICS-2.2)",
        {
            tags: principle("DIAGNOSTICS-2.2"),
        },
        async () => {
            for (const [doenetML, level] of [
                [
                    `<vector name="w">(1,2)</vector><vector extend="$w" tail="(1,2,3)"/>`,
                    "warning",
                ],
                [
                    `<vector name="w">(1,2)</vector><vector copy="$w" tail="(1,2,3)"/>`,
                    "warning",
                ],
                [
                    `<mathInput name="mi">(1,2,3)</mathInput><vector name="w">(1,2)</vector><vector extend="$w" tail="$mi"/>`,
                    "info",
                ],
            ]) {
                const { diagnostics } = await load(doenetML);
                expect(diagnostics("doenet-w0008")).eqls([
                    `${level}: The content of this \`<vector>\` gives it 2 coordinates, and its \`tail\` has 3, so the vector has no value. Give them the same number of coordinates.`,
                ]);
            }
        },
    );

    it(
        "tuples of different dimensions added as newValue are refused saying so (DIAGNOSTICS-2.3)",
        {
            tags: principle("DIAGNOSTICS-2.3"),
        },
        async () => {
            const { coords, click, diagnostics } = await load(`
    <point name="P">(1,2)</point>
    <updateValue name="u" target="$P" newValue="$P+(1,1,1)"/>
    <updateValue name="u2" target="$P" newValue="(1,1,1)-$P"/>
    <updateValue name="u3" target="$P" newValue="7"/>
    <updateValue name="u4" target="$P" newValue="2$P+(1,1,1)"/>
    <updateValue name="u5" target="$P" newValue="(1,1,1)-$P/2"/>
    `);
            await click("u");
            await click("u2");
            await click("u3");
            await click("u4");
            await click("u5");
            expect(await coords("P")).eq("(1, 2)");
            const added =
                "warning: This `<updateValue>` can't set `$P`: it has 2 coordinates, and the new value adds tuples of different dimensions, which have no sum. Give each tuple 2 coordinates.";
            expect(diagnostics("doenet-w0223")).eqls([
                added,
                added,
                "warning: This `<updateValue>` can't set `$P`: it has 2 coordinates, and the new value has 1. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.",
                added,
                added,
            ]);
        },
    );

    it(
        "x, y or z against a piece of one coordinate says to give it more or remove them (DIAGNOSTICS-2.1)",
        {
            tags: principle("DIAGNOSTICS-2.1"),
        },
        async () => {
            const { diagnostics } = await load(`
    <vector x="3" head="5"/>
    <vector x="3" y="4" tail="5"/>
    <vector x="3" head="(5,4,3)"/>
    `);
            expect(diagnostics("doenet-w0008")).eqls([
                "warning: `x` gives this `<vector>` 2 coordinates, and its `head` has 1, so the vector has no value. Give its `head` 2 coordinates, or remove `x`.",
                "warning: `x` and `y` give this `<vector>` 2 coordinates, and its `tail` has 1, so the vector has no value. Give its `tail` 2 coordinates, or remove `x` and `y`.",
                "warning: `x` gives this `<vector>` 2 coordinates, and its `head` has 3, so the vector has no value. Write `z` too, so that both have 3.",
            ]);
        },
    );
});
