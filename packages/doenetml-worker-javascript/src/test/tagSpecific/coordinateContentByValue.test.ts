import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import { moveVector, updateMathInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The content of a `<point>` or `<vector>` beside `x`, `y` and `z`, read as
 * its value is, and drags of a vector made from a point or of one
 * dimension (Doenet/DoenetML#2737; VALUES-2.6, D67 decision 6, INTERACTION-1.6,
 * INTERACTION-1.1, DIAGNOSTICS-2.2, LISTS-2.9).
 */
describe("A point's or vector's content, as its value is @group4", async () => {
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
        /** What a `<p>` shows */
        async function text(name: string) {
            return (await sv(name)).text;
        }
        /** The diagnostics with `code`, as level and message */
        function diagnostics(code: string) {
            return core
                .core!.diagnostics.filter((d: any) => d.code === code)
                .map((d: any) => `${d.type}: ${d.message}`);
        }
        async function type(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        async function drag(
            name: string,
            {
                headcoords,
                tailcoords,
            }: { headcoords?: number[]; tailcoords?: number[] },
        ) {
            await moveVector({
                componentIdx: await resolvePathToNodeIdx(name),
                headcoords,
                tailcoords,
                core,
            });
        }
        return { core, sv, text, diagnostics, type, drag };
    }

    const overriddenByX = (componentType: string) =>
        `Every coordinate the content of this \`<${componentType}>\` would give is given by \`x\`, so its content isn't used. Remove the content or \`x\`.`;

    for (const componentType of ["point", "vector"]) {
        it(
            `<${componentType} x="3">$ml[$i]</${componentType}>: coordinate by coordinate, with an info while the content is overridden entirely (VALUES-2.6)`,
            { tags: principle("DIAGNOSTICS-2.2", "VALUES-2.6") },
            async () => {
                const { text, sv, diagnostics, type } = await load(`
    <mathList name="ml">5, (4,5)</mathList>
    <mathInput name="i" prefill="1"><shortDescription>i</shortDescription></mathInput>
    <graph decorative>
      <${componentType} name="P" x="3">$ml[$i]</${componentType}>
    </graph>
    <p name="p">[$P]</p>
    `);
                // a scalar: one-dimensional `3`, the content overridden entirely
                expect(await text("p")).eq("[3]");
                expect((await sv("P")).numDimensions).eq(1);
                expect(diagnostics("doenet-w0202")).eqls([
                    `info: ${overriddenByX(componentType)}`,
                ]);

                // a tuple: `x` overrides the first coordinate
                await type("i", "2");
                expect(await text("p")).eq("[(3, 5)]");
                expect(diagnostics("doenet-w0202")).eqls([]);

                // missing: the point is missing (VALUES-2.6), with no
                // `w0202`, as the content has no coordinates to override
                await type("i", "3");
                expect(await text("p")).eq("[＿]");
                expect(diagnostics("doenet-w0202")).eqls([]);

                // decided again as the value changes (DIAGNOSTICS-2.2)
                await type("i", "1");
                expect(await text("p")).eq("[3]");
                expect(diagnostics("doenet-w0202")).eqls([
                    `info: ${overriddenByX(componentType)}`,
                ]);
            },
        );

        it(
            `<${componentType}> content overridden entirely is the same message, a warning, when the DoenetML decides it`,
            { tags: principle("DIAGNOSTICS-2.2") },
            async () => {
                for (const content of ["5", "<math>5</math>", "⟨5⟩"]) {
                    const { diagnostics } = await load(`
    <graph decorative><${componentType} x="3">${content}</${componentType}></graph>
    `);
                    expect(diagnostics("doenet-w0202"), content).eqls([
                        `warning: ${overriddenByX(componentType)}`,
                    ]);
                }
                // a value of two coordinates gives `y`
                const { diagnostics } = await load(`
    <graph decorative><${componentType} x="3"><math>(4,5)</math></${componentType}></graph>
    `);
                expect(diagnostics("doenet-w0202")).eqls([]);
            },
        );

        it(`<${componentType}> content in angle brackets has its size known at load`, async () => {
            const { diagnostics, text } = await load(`
    <graph decorative><${componentType} name="P" x="1" y="2">⟨5,6⟩</${componentType}></graph>
    <p name="p">[$P]</p>
    `);
            expect(await text("p")).eq("[(1, 2)]");
            expect(diagnostics("doenet-w0202")).eqls([
                `warning: Every coordinate the content of this \`<${componentType}>\` would give is given by \`x\` and \`y\`, so its content isn't used. Remove the content or \`x\` and \`y\`.`,
            ]);
            // with a coordinate the attributes don't give, it is used
            const second = await load(`
    <graph decorative><${componentType} name="P" x="1">⟨5,6⟩</${componentType}></graph>
    <p name="p">[$P]</p>
    `);
            expect(await second.text("p")).eq("[(1, 6)]");
            expect(second.diagnostics("doenet-w0202")).eqls([]);
        });

        it(
            `<${componentType}> doesn't take an array as coordinates (LISTS-2.9)`,
            { tags: principle("DIAGNOSTICS-2.2") },
            async () => {
                const arrayMessage = (level: string) =>
                    `${level}: This \`<${componentType}>\` reads [5, 6], an array, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (5, 6).`;
                const { diagnostics, text } = await load(`
    <graph decorative>
      <${componentType} name="A">[5,6]</${componentType}>
      <${componentType} name="B" x="1" y="2">[5,6]</${componentType}>
    </graph>
    <p name="p">[$A][$B]</p>
    `);
                expect(await text("p")).eq("[＿][(1, 2)]");
                // one message for `B`, not also `w0202` (DIAGNOSTICS-2.3)
                expect(diagnostics("doenet-i0053")).eqls([
                    arrayMessage("warning"),
                    arrayMessage("warning"),
                ]);
                expect(diagnostics("doenet-w0202")).eqls([]);

                // from a value that can change, an info while it is an array
                const second = await load(`
    <mathInput name="mi" prefill="[5,6]"><shortDescription>m</shortDescription></mathInput>
    <graph decorative><${componentType} name="A">$mi</${componentType}></graph>
    <p name="p">[$A]</p>
    `);
                expect(await second.text("p")).eq("[＿]");
                expect(second.diagnostics("doenet-i0053")).eqls([
                    arrayMessage("info"),
                ]);
                await second.type("mi", "(5,6)");
                expect(await second.text("p")).eq("[(5, 6)]");
                expect(second.diagnostics("doenet-i0053")).eqls([]);
            },
        );

        it(`<${componentType} x="3" z="7"> overrides content of one coordinate entirely: its \`y\` is 0, not from the content`, async () => {
            const overriddenByXZ = (level: string) =>
                `${level}: Every coordinate the content of this \`<${componentType}>\` would give is given by \`x\` and \`z\`, so its content isn't used. Remove the content or \`x\` and \`z\`.`;
            const { text, diagnostics, type } = await load(`
    <mathList name="ml">5, (4,5)</mathList>
    <mathInput name="i" prefill="1"><shortDescription>i</shortDescription></mathInput>
    <graph decorative>
      <${componentType} name="P" x="3" z="7">$ml[$i]</${componentType}>
    </graph>
    <p name="p">[$P]</p>
    `);
            expect(await text("p")).eq("[(3, 0, 7)]");
            expect(diagnostics("doenet-w0202")).eqls([overriddenByXZ("info")]);

            // a tuple gives `y`
            await type("i", "2");
            expect(await text("p")).eq("[(3, 5, 7)]");
            expect(diagnostics("doenet-w0202")).eqls([]);

            // decided by the DoenetML: a warning at load
            const second = await load(`
    <graph decorative><${componentType} name="P" x="3" z="7">5</${componentType}></graph>
    <p name="p">[$P]</p>
    `);
            expect(await second.text("p")).eq("[(3, 0, 7)]");
            expect(second.diagnostics("doenet-w0202")).eqls([
                overriddenByXZ("warning"),
            ]);
        });

        it(`<${componentType} copy="$P"/> doesn't report again what P's content gives`, async () => {
            const { text, diagnostics } = await load(`
    <math name="m">5</math>
    <graph decorative>
      <${componentType} name="P" x="3">$m</${componentType}>
      <${componentType} name="A">[5,6]</${componentType}>
      <${componentType} copy="$P" name="P2"/>
      <${componentType} copy="$A" name="A2"/>
    </graph>
    <p name="p">[$P2][$A2]</p>
    `);
            expect(await text("p")).eq("[3][＿]");
            expect(diagnostics("doenet-w0202")).eqls([
                `info: ${overriddenByX(componentType)}`,
            ]);
            expect(diagnostics("doenet-i0053")).toHaveLength(1);
        });
    }

    it(
        "<vector>$Q</vector> of a point drags, writing Q only its own coordinates (INTERACTION-1.6)",
        { tags: principle("INTERACTION-1.2", "INTERACTION-1.6") },
        async () => {
            const { text, drag } = await load(`
    <point name="Q">(1,2)</point>
    <point name="Q1" xs="1"/>
    <graph decorative>
      <vector name="v1">$Q</vector>
      <vector name="v2" z="7">$Q</vector>
      <vector name="v3" z="7"><point extend="$Q"/></vector>
      <vector name="v4" z="7">$Q1</vector>
      <vector name="v5" x="3">$Q</vector>
      <vector name="v6"><point extend="$Q"/></vector>
    </graph>
    <p name="p">[$Q][$Q1]</p>
    <p name="pv">[$v1][$v2][$v3][$v4][$v5][$v6]</p>
    `);
            expect(await text("pv")).eq(
                "[(1, 2)][(1, 2, 7)][(1, 2, 7)][(1, 0, 7)][(3, 2)][(1, 2)]",
            );

            await drag("v1", { headcoords: [4, 6] });
            expect(await text("p")).eq("[(4, 6)][1]");

            // `z` is the vector's own: `Q` stays 2D (INTERACTION-1.6)
            await drag("v2", { headcoords: [5, 8] });
            expect(await text("p")).eq("[(5, 8)][1]");
            expect(await text("pv")).eq(
                "[(5, 8)][(5, 8, 7)][(5, 8, 7)][(1, 0, 7)][(3, 8)][(5, 8)]",
            );

            await drag("v3", { headcoords: [2, 3] });
            expect(await text("p")).eq("[(2, 3)][1]");

            // a 1D `Q1` takes the first; the middle coordinate is the vector's
            await drag("v4", { headcoords: [4, 6] });
            expect(await text("p")).eq("[(2, 3)][4]");
            expect(await text("pv")).eq(
                "[(2, 3)][(2, 3, 7)][(2, 3, 7)][(4, 6, 7)][(3, 3)][(2, 3)]",
            );

            // the whole vector moved: the tail too
            await drag("v6", { headcoords: [6, 7], tailcoords: [1, 1] });
            expect(await text("p")).eq("[(5, 6)][4]");
        },
    );

    it('<vector z="7">$m</vector> of a <math> keeps the math\'s dimension when dragged (INTERACTION-1.6)', async () => {
        const { text, drag } = await load(`
    <math name="m1">1</math>
    <math name="m2">(1,2)</math>
    <graph decorative>
      <vector name="v1" z="7">$m1</vector>
      <vector name="v2" z="7">$m2</vector>
    </graph>
    <p name="p">[$m1][$m2]</p>
    <p name="pv">[$v1][$v2]</p>
    `);
        expect(await text("pv")).eq("[(1, 0, 7)][(1, 2, 7)]");
        await drag("v1", { headcoords: [4, 6] });
        await drag("v2", { headcoords: [3, 5] });
        expect(await text("p")).eq("[4][(3, 5)]");
        expect(await text("pv")).eq("[(4, 6, 7)][(3, 5, 7)]");
    });

    it("a vector of one dimension moves along its one axis", async () => {
        const { sv, drag } = await load(`
    <graph decorative>
      <vector name="v2" displacement="3"/>
      <vector name="v3">(7)</vector>
      <vector name="v4">7</vector>
    </graph>
    `);
        async function endpoints(name: string) {
            const values = await sv(name);
            return {
                numDimensions: values.numDimensions,
                tail: values.tail.map((x: any) => x.tree),
                head: values.head.map((x: any) => x.tree),
            };
        }
        // (`<vector x="3"/>` is two-dimensional, as a point, #2778)
        for (const name of ["v2", "v3", "v4"]) {
            // by its head: a drag in a graph gives two coordinates
            await drag(name, { headcoords: [4, 6] });
            expect(await endpoints(name), name).eqls({
                numDimensions: 1,
                tail: [0],
                head: [4],
            });
            // by its tail, keeping its head
            await drag(name, { tailcoords: [1, 2] });
            expect(await endpoints(name), name).eqls({
                numDimensions: 1,
                tail: [1],
                head: [4],
            });
            // whole
            await drag(name, { headcoords: [6, 0], tailcoords: [2, 5] });
            expect(await endpoints(name), name).eqls({
                numDimensions: 1,
                tail: [2],
                head: [6],
            });
        }
    });

    it("the warning for a vector whose pieces have different dimensions says what to write", async () => {
        const { diagnostics } = await load(`
    <graph decorative>
      <vector x="3" head="(5,6)"/>
      <vector head="(5,6)">7</vector>
      <vector tail="(1,2)" displacement="(3,4,5)"/>
      <vector head="(1,2)" tail="(3,4,5)"/>
      <vector xs="3" head="(5,6,7)"/>
      <vector x="3" y="4" z="5" head="(5,6)"/>
      <vector y="3" head="(5,6,7)"/>
      <vector x="3" z="5" head="(5,6)"/>
      <vector x="3" head="(5,6,7)"/>
    </graph>
    `);
        // `x` alone gives two coordinates, as for a point (#2778), so
        // `<vector x="3" head="(5,6)"/>` agrees
        expect(diagnostics("doenet-w0008")).eqls([
            "warning: The content of this `<vector>` gives it 1 coordinate, and its `head` has 2, so the vector has no value. Give them the same number of coordinates.",
            "warning: `displacement` gives this `<vector>` 3 coordinates, and its `tail` has 2, so the vector has no value. Give them the same number of coordinates.",
            "warning: `tail` gives this `<vector>` 3 coordinates, and its `head` has 2, so the vector has no value. Give them the same number of coordinates.",
            "warning: `xs` gives this `<vector>` 1 coordinate, and its `head` has 3, so the vector has no value. Give them the same number of coordinates.",
            "warning: `x`, `y` and `z` give this `<vector>` 3 coordinates, and its `head` has 2, so the vector has no value. Give them the same number of coordinates.",
            // `y` gives two coordinates, the first 0: only `z` is missing
            "warning: `y` gives this `<vector>` 2 coordinates, and its `head` has 3, so the vector has no value. Write `z` too, so that both have 3.",
            "warning: `x` and `z` give this `<vector>` 3 coordinates, and its `head` has 2, so the vector has no value. Give them the same number of coordinates.",
            "warning: `x` gives this `<vector>` 2 coordinates, and its `head` has 3, so the vector has no value. Write `z` too, so that both have 3.",
        ]);
    });

    it(
        "an array written as an entry of a list of points or vectors, or as an attribute, is blank, and the message names what was written (DIAGNOSTICS-2.3)",
        { tags: principle("DIAGNOSTICS-2.3", "DIAGNOSTICS-2.4") },
        async () => {
            const inList = (value: string, suggestion: string) =>
                `warning: An entry of this list, ${value}, is an array, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as ${suggestion}.`;
            const { core, sv, text } = await load(`
    <graph decorative>
      <lineSegment name="l" endpoints="[3,4] (1,2)"/>
      <polygon name="g" vertices="(1,2) [5,6] (7,8)"/>
      <pointList name="pl">[3,4] (1,2)</pointList>
      <vectorList name="vl">[3,4] (1,2)</vectorList>
      <point name="P">[3,4]</point>
      <ray name="r" endpoint="[3,4]" through="(1,2)"/>
      <circle name="c" center="[3,4]"/>
    </graph>
    <p name="p">$pl, $vl</p>
    `);
            // the vector list's blank entry is one coordinate, as the point
            // list's is (each entry keeps its own dimension, LISTS-2.2)
            expect(await text("p")).eq("＿, (1, 2), ＿, (1, 2)");
            expect(
                (await sv("l")).endpoints.map((e: any) =>
                    e.map((x: any) => x.tree),
                ),
            ).eqls([
                ["＿", 0],
                [1, 2],
            ]);
            const found = core
                .core!.diagnostics.filter((d: any) => d.code === "doenet-i0053")
                .map((d: any) => [
                    `${d.type}: ${d.message}`,
                    d.position?.start.line,
                    d.position?.start.column,
                ]);
            expect(found).eqls([
                // at the attribute that holds the list
                [inList("[3, 4]", "(3, 4)"), 3, 29],
                [inList("[5, 6]", "(5, 6)"), 4, 25],
                // at the list
                [inList("[3, 4]", "(3, 4)"), 5, 7],
                [inList("[3, 4]", "(3, 4)"), 6, 7],
                // a `<point>` the author wrote is named as one
                [
                    "warning: This `<point>` reads [3, 4], an array, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (3, 4).",
                    7,
                    7,
                ],
                // a point written as an attribute of another tag: at the
                // attribute
                [
                    "warning: `center` reads [3, 4], an array, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (3, 4).",
                    9,
                    24,
                ],
                [
                    "warning: `endpoint` reads [3, 4], an array, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (3, 4).",
                    8,
                    21,
                ],
            ]);
        },
    );
});
