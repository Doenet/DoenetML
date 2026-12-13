import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { movePoint, moveVector, updateMathInputValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Leftovers of #2772 (Doenet/DoenetML#2778): a vector with `x` alone is a
 * vector in the plane, as a point is (VALUES-2.6, D67); what isn't coordinates (an
 * array, a set, an interval) is blank wherever it is given, with one
 * `doenet-i0053` at what the author wrote, a warning when written and an
 * info when a value that can change gives it (DIAGNOSTICS-2.2, DIAGNOSTICS-2.4, LISTS-2.9); a blank
 * coordinate takes no write (INTERACTION-1.1); and `w0006`, `w0008` and `w0202` say
 * what the author wrote (DIAGNOSTICS-2.3).
 */
describe("Vectors, and what isn't coordinates @group4", async () => {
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
        async function text(name: string) {
            return (await sv(name)).text;
        }
        /** The diagnostics with `code`, as level and message */
        function diagnostics(code: string) {
            return core
                .core!.diagnostics.filter((d: any) => d.code === code)
                .map((d: any) => `${d.type}: ${d.message}`);
        }
        /** The diagnostics with `code`, as level, line and column */
        function located(code: string) {
            return core
                .core!.diagnostics.filter((d: any) => d.code === code)
                .map(
                    (d: any) =>
                        `${d.type} ${d.position?.start.line}:${d.position?.start.column}`,
                );
        }
        async function type(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        return {
            core,
            resolvePathToNodeIdx,
            sv,
            text,
            diagnostics,
            located,
            type,
        };
    }

    const arrayIn = (where: string, value: string, suggestion: string) =>
        `${where} ${value}, an array, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as ${suggestion}.`;

    it("a vector with x, y or z alone is at least two-dimensional, as a point; content gives its own count", async () => {
        const { text, sv, core, resolvePathToNodeIdx } = await load(`
    <graph decorative>
      <vector name="vx" x="3"/>
      <vector name="vy" y="3"/>
      <vector name="vz" z="3"/>
      <vector name="c1">(7)</vector>
      <vector name="d1" displacement="3"/>
      <point name="P" x="3"/>
    </graph>
    <p name="p">$vx $vy $vz $c1 $d1 $P</p>
    `);
        expect(await text("p")).eq("(3, 0) (0, 3) (0, 0, 3) 7 3 (3, 0)");
        expect((await sv("vx")).numDimensions).eq(2);
        expect((await sv("c1")).numDimensions).eq(1);
        expect((await sv("d1")).numDimensions).eq(1);

        // drawn in the graph's plane, and dragged in it: `x` takes the
        // first coordinate, the vector keeps the second
        await moveVector({
            componentIdx: await resolvePathToNodeIdx("vx"),
            headcoords: [4, 6],
            core,
        });
        expect(await text("p")).eq("(4, 6) (0, 3) (0, 0, 3) 7 3 (3, 0)");

        // so `x` alone agrees with a `head` or `tail` in the plane, and
        // disagrees with one of one dimension
        const second = await load(`
    <vector name="xt" x="3" tail="(1,2)"/>
    <vector name="xh" x="3" head="5"/>
    <p name="p">$xt; $xt.head</p>
    `);
        expect(await second.text("p")).eq("(3, 0); (4, 2)");
        expect(second.diagnostics("doenet-w0008")).eqls([
            "warning: `x` gives this `<vector>` 2 coordinates, and its `head` has 1, so the vector has no value. Give its `head` 2 coordinates, or remove `x`.",
        ]);
    });

    it(
        "an array written as coordinates is a warning; from a value that can change, an info",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, type } = await load(`
    <graph><shortDescription>g</shortDescription>
      <point>[5,6]</point>
      <pointList>[3,4] (1,2)</pointList>
      <ray endpoint="[3,4]" through="(1,2)"/>
    </graph>
    <mathInput name="mi" prefill="[1,2]"><shortDescription>m</shortDescription></mathInput>
    <point>$mi</point>
    `);
            expect(diagnostics("doenet-i0053")).eqls([
                `warning: ${arrayIn("This `<point>` reads", "[5, 6]", "(5, 6)")}`,
                `warning: ${arrayIn("An entry of this list,", "[3, 4]", "(3, 4)").replace("[3, 4], an array", "[3, 4], is an array")}`,
                `warning: ${arrayIn("`endpoint` reads", "[3, 4]", "(3, 4)")}`,
                `info: ${arrayIn("This `<point>` reads", "[1, 2]", "(1, 2)")}`,
            ]);
            await type("mi", "(1,2)");
            expect(diagnostics("doenet-i0053")).toHaveLength(3);
        },
    );

    it("angle brackets are a vector: ⟨ ⟩ in text, \\langle \\rangle in LaTeX", async () => {
        const { text } = await load(`
    <graph decorative>
      <point name="P">⟨5,6⟩</point>
      <vector name="v">⟨5,6⟩</vector>
    </graph>
    <p name="p">$P $v</p>
    <p name="m"><math format="latex">\\langle 5,6\\rangle</math></p>
    `);
        expect(await text("p")).eq("(5, 6) (5, 6)");
        expect(await text("m")).eq("⟨5, 6⟩");
    });

    it("a set or an interval given as coordinates is blank, as an array is", async () => {
        const { text, diagnostics } = await load(`
    <graph decorative>
      <point name="P1">{5,6}</point>
      <point name="P2">(5,6]</point>
      <vector name="v1">[5,6)</vector>
      <pointList name="pl">{3,4} (1,2)</pointList>
      <ray name="r" endpoint="{3,4}" through="(1,2)"/>
    </graph>
    <p name="p">$P1 $P2 $v1 $pl</p>
    `);
        expect(await text("p")).eq("＿ ＿ ＿ ＿, (1, 2)");
        expect(diagnostics("doenet-i0053")).eqls([
            "warning: This `<point>` reads {5, 6}, a set, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (5, 6).",
            "warning: This `<point>` reads (5, 6], an interval, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (5, 6).",
            "warning: This `<vector>` reads [5, 6), an interval, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (5, 6).",
            "warning: An entry of this list, {3, 4}, is a set, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (3, 4).",
            "warning: `endpoint` reads {3, 4}, a set, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (3, 4).",
        ]);
        // one cause, one diagnostic: no `w0006` for the ray's counts
        expect(diagnostics("doenet-w0006")).eqls([]);
    });

    it("an empty set suggests no tuple, there being no entries to write in one", async () => {
        const { text, diagnostics } = await load(`
    <graph decorative>
      <point name="P1">{}</point>
      <pointList name="pl">{} (1,2)</pointList>
      <ray name="r" endpoint="{}" through="(1,2)"/>
    </graph>
    <p name="p">$P1 $pl</p>
    `);
        expect(await text("p")).eq("＿ ＿, (1, 2)");
        expect(diagnostics("doenet-i0053")).eqls([
            "warning: This `<point>` reads {}, a set, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses.",
            "warning: An entry of this list, {}, is a set, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses.",
            "warning: `endpoint` reads {}, a set, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses.",
        ]);
    });

    it(
        "a math holding an array as an entry of a list of points or vectors is blank, with the entry's diagnostic",
        { tags: principle("DIAGNOSTICS-2.2", "DIAGNOSTICS-2.4") },
        async () => {
            const { text, located, diagnostics, type } = await load(`
    <math name="m">[3,4]</math>
    <mathInput name="mi" prefill="[1,2]"><shortDescription>m</shortDescription></mathInput>
    <pointList name="pl">$m (1,2)</pointList>
    <vectorList name="vl">$m (1,2)</vectorList>
    <pointList name="pl2">$mi</pointList>
    <p name="p">$pl; $vl; $pl2</p>
    `);
            // a vector list's blank entry is one coordinate, as a point list's
            // is (each entry keeps its own dimension, LISTS-2.2)
            expect(await text("p")).eq("＿, (1, 2); ＿, (1, 2); ＿");
            // at the list; a warning for a math the author wrote, an info for
            // an input (DIAGNOSTICS-2.2)
            expect(located("doenet-i0053")).eqls([
                "warning 4:5",
                "warning 5:5",
                "info 6:5",
            ]);
            expect(diagnostics("doenet-i0053")[0]).eq(
                "warning: An entry of this list, [3, 4], is an array, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses, such as (3, 4).",
            );
            // withdrawn when the value is coordinates
            await type("mi", "(7,8)");
            expect(await text("p")).eq("＿, (1, 2); ＿, (1, 2); (7, 8)");
            expect(located("doenet-i0053")).eqls([
                "warning 4:5",
                "warning 5:5",
            ]);
        },
    );

    it(
        "a blank coordinate takes no write: a drag leaves the array it comes from",
        { tags: principle("INTERACTION-1.1") },
        async () => {
            const { text, core, resolvePathToNodeIdx } = await load(`
    <math name="arr">[5,6]</math>
    <graph decorative>
      <vector name="v">$arr</vector>
      <point name="P">$arr</point>
      <pointList name="pl">$arr (1,2)</pointList>
    </graph>
    <p name="p">$arr; $v; $P; $pl</p>
    `);
            expect(await text("p")).eq("[5, 6]; ＿; ＿; ＿, (1, 2)");
            await moveVector({
                componentIdx: await resolvePathToNodeIdx("v"),
                headcoords: [4, 7],
                core,
            });
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: 4,
                y: 7,
                core,
            });
            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("pl"),
                actionName: "movePoint",
                args: { x: 4, y: 7, listEntryIndex: 0 },
            });
            expect(await text("p")).eq("[5, 6]; ＿; ＿; ＿, (1, 2)");
        },
    );

    it(
        "a math holding an array in a list an object reads, or in a vector list, is blank there too, and takes no drag",
        { tags: [...principle("INTERACTION-1.1"), "internal"] },
        async () => {
            const { sv, text, core, resolvePathToNodeIdx } = await load(`
    <math name="arr">[5,6]</math>
    <graph decorative>
      <lineSegment name="ls" endpoints="$arr (1,2)"/>
      <polygon name="pg" vertices="$arr (1,2) (3,4)"/>
      <vectorList name="vl">$arr (1,2)</vectorList>
    </graph>
    <p name="p">$arr</p>
    `);
            const tree = (value: any) => value.tree;
            expect(
                (await sv("ls")).endpoints.map((e: any) => e.map(tree)),
            ).eqls([
                ["＿", 0],
                [1, 2],
            ]);
            expect((await sv("pg")).vertices[0].map(tree)).eqls(["＿", 0]);
            // the vector list's blank entry keeps its own one coordinate
            expect(tree((await sv("vl")).entryHeads[0])).eqls("＿");
            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("ls"),
                actionName: "moveLineSegment",
                args: { point1coords: [4, 7], point2coords: [2, 3] },
            });
            expect(await text("p")).eq("[5, 6]");
            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("pg"),
                actionName: "movePolygon",
                args: { pointCoords: { 0: [4, 7] } },
            });
            expect(await text("p")).eq("[5, 6]");
            await core.requestAction({
                componentIdx: await resolvePathToNodeIdx("vl"),
                actionName: "moveVector",
                args: { headcoords: [4, 7], listEntryIndex: 0 },
            });
            expect(await text("p")).eq("[5, 6]");
        },
    );

    it(
        "one cause, one diagnostic: an array beside another piece of a vector or ray, and a copy",
        { tags: principle("DIAGNOSTICS-2.4") },
        async () => {
            const { diagnostics, located } = await load(`
    <graph decorative>
      <vector tail="[1,2]" head="(3,4)"/>
      <vector head="(3,4)">[1,2]</vector>
      <ray endpoint="[3,4]" through="(1,2)"/>
      <ray endpoint="(3,4)" direction="[1,2]"/>
      <vector name="v2" tail="(1,2,3)" head="(3,4)"/>
      <vector copy="$v2"/>
      <vector name="w">(1,1)</vector>
      <vector copy="$w" tail="(1,2,3)"/>
      <ray name="r2" endpoint="(1,2,3)" through="(3,4)"/>
      <ray copy="$r2"/>
      <vector extend="$v2"/>
      <ray extend="$r2"/>
    </graph>
    `);
            expect(diagnostics("doenet-i0053")).toHaveLength(4);
            // only the vector whose own pieces disagree, and the copy whose own
            // written `tail` does, report the count; a copy of the first
            // doesn't again at its place, linked (`extend`) or not (`copy`)
            expect(
                located("doenet-w0008").map((where) => where.split(" ")[1]),
            ).eqls(["7:7", "10:7"]);
            expect(diagnostics("doenet-w0006")).eqls([
                "warning: `endpoint` gives this `<ray>` 3 coordinates, and its `through` has 2, so the ray has no value. Give them the same number of coordinates.",
            ]);
        },
    );

    it(
        "the diagnostic of an entry of a list is at the list, also inside a repeat or a group",
        { tags: principle("DIAGNOSTICS-2.4") },
        async () => {
            const { located } = await load(`
    <repeat for="1 2" valueName="i">
      <pointList>[3,4] (1,2)</pointList>
    </repeat>
    <group>
      <vectorList>[3,4] (1,2)</vectorList>
    </group>
    `);
            // (the two iterations' are one message at one place)
            expect(located("doenet-i0053")).eqls([
                "warning 3:7",
                "warning 6:7",
            ]);
        },
    );

    it(
        "says what was written: x and z, with y 0; a blank head is a blank",
        { tags: principle("DIAGNOSTICS-2.3") },
        async () => {
            const { text, diagnostics } = await load(`
    <graph decorative>
      <point name="P" x="3" z="7">5</point>
      <vector name="v" head="[3,4]"/>
    </graph>
    <p name="p">$P $v</p>
    `);
            expect(await text("p")).eq("(3, 0, 7) ＿");
            expect(diagnostics("doenet-w0202")).eqls([
                "warning: Every coordinate the content of this `<point>` would give is given by `x` and `z`, so its content isn't used. Remove the content or `x` and `z`.",
            ]);
        },
    );

    it(
        "w0006 names the ray's attributes that disagree, as w0008 names a vector's",
        { tags: principle("DIAGNOSTICS-2.3") },
        async () => {
            const { diagnostics } = await load(`
    <graph decorative>
      <ray through="(1,2)" endpoint="(3,4,5)"/>
      <ray through="(1,2)" direction="(3,4,5)"/>
      <ray endpoint="(1,2)" direction="(3,4,5)"/>
    </graph>
    `);
            expect(diagnostics("doenet-w0006")).eqls([
                "warning: `endpoint` gives this `<ray>` 3 coordinates, and its `through` has 2, so the ray has no value. Give them the same number of coordinates.",
                "warning: `direction` gives this `<ray>` 3 coordinates, and its `through` has 2, so the ray has no value. Give them the same number of coordinates.",
                "warning: `direction` gives this `<ray>` 3 coordinates, and its `endpoint` has 2, so the ray has no value. Give them the same number of coordinates.",
            ]);
        },
    );
});
