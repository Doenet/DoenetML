import { describe, expect, it, onTestFinished, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { besideTypedListTagDeprecations } from "../utils/diagnostics";
import { movePoint, movePolygon, updateMathInputValue } from "../utils/actions";
import { principle } from "../principles/principle";
import { PublicDoenetMLCore as RustCore } from "lib-doenetml-worker";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Deep property chains (PROPERTIES-1.3; Doenet/DoenetML#2810):
 * each step after a property is a property of the value so far, so
 * `$Q.x.latex` is `.latex` of the math `$Q.x` gives, as `$m.latex` is
 * (NAMES-1.3). A list's own properties still come first (LISTS-2.3), and a step that
 * names nothing gets what a single property gets (DIAGNOSTICS-2.7).
 */
describe("Deep property chains @group4", async () => {
    /**
     * Throw, rather than hang, when the resolver is given a node that is its
     * own ancestor: its search up from that node (`search_parents`) would
     * never end, and a test timeout cannot stop a search that never yields.
     */
    function failOnResolverParentCycle() {
        const parents = new Map<number, number>();
        const addNodes = RustCore.prototype.add_nodes_to_resolver;
        return vi
            .spyOn(RustCore.prototype, "add_nodes_to_resolver")
            .mockImplementation(function (
                this: RustCore,
                fragment: any,
                indexResolution: any,
            ) {
                for (const node of fragment.nodes) {
                    const parent = node.parent ?? fragment.parentIdx;
                    if (parent != null) {
                        parents.set(node.idx, parent);
                    }
                }
                for (const node of fragment.nodes) {
                    const seen = new Set<number>();
                    for (let idx = node.idx; parents.has(idx);) {
                        if (seen.has(idx)) {
                            throw Error(
                                `node ${node.idx} is its own ancestor in the resolver`,
                            );
                        }
                        seen.add(idx);
                        idx = parents.get(idx)!;
                    }
                }
                return addNodes.call(this, fragment, indexResolution);
            });
    }

    async function load(doenetML: string, initialState?: string) {
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML, initialState },
        );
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
        /** Every diagnostic but accessibility ones, as code and message */
        function diagnostics() {
            // the deprecation of each typed list tag written is checked apart
            return besideTypedListTagDeprecations(
                core.core!.diagnostics as any[],
                doenetML,
            )
                .filter((d: any) => d.type !== "accessibility")
                .map((d: any) => `${d.type} ${d.code}: ${d.message}`);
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
            scoreState,
            sv,
            text,
            diagnostics,
            type,
        };
    }

    const SHAPES = `
    <graph>
      <polygon name="pg" vertices="(1,2) (3,4) (5,6)"/>
      <line name="l" through="(7,8) (9,10)"/>
      <vector name="v" tail="(0,0)" head="(4,3)"/>
      <circle name="c" center="(6,1)" radius="1"/>
      <point name="Q">(1/2,2)</point>
    </graph>
    `;

    /** Each reference in a `<p>` of its own, with what it shows */
    async function check(cells: [string, string][]) {
        const { text, diagnostics } = await load(
            SHAPES +
                cells.map(([ref], i) => `<p name="p${i}">${ref}</p>`).join(""),
        );
        for (const [i, [ref, shows]] of cells.entries()) {
            expect(await text(`p${i}`), ref).eq(shows);
        }
        return diagnostics();
    }

    it(
        "a property after a vertex, a point of a line, a vector's head or a circle's center is that point's (PROPERTIES-1.3, NAMES-1.3)",
        { tags: principle("PROPERTIES-1.3", "NAMES-1.3") },
        async () => {
            const diagnostics = await check([
                // worked before: a coordinate or index after one property
                ["$pg.vertices[3].x", "5"],
                ["$pg.vertices[3][1]", "5"],
                ["$pg.vertex3.x", "5"],
                ["$l.points[1].x", "7"],
                ["$l.points[1][2]", "8"],
                ["$v.head.x", "4"],
                ["$v.head[1]", "4"],
                ["$c.center.x", "6"],
                // a property of the point the first gives
                ["$pg.vertices[3].coords", "(5, 6)"],
                ["$pg.vertices[3].xs", "5, 6"],
                ["$pg.vertices[3].xs[2]", "6"],
                ["$pg.vertices[3].x.latex", "5"],
                ["$pg.vertices[3].x.value", "5"],
                ["$pg.vertex3.coords", "(5, 6)"],
                ["$l.points[1].coords", "(7, 8)"],
                ["$l.points[1].xs[1]", "7"],
                ["$l.points[1].x.latex", "7"],
                ["$v.head.coords", "(4, 3)"],
                ["$c.center.coords", "(6, 1)"],
            ]);
            expect(diagnostics).eqls([]);
        },
    );

    it(
        "a property after a point's property is that value's, as after a math (PROPERTIES-1.3)",
        { tags: principle("PROPERTIES-1.3") },
        async () => {
            const diagnostics = await check([
                ["$Q.latex", "\\left( \\frac{1}{2}, 2 \\right)"],
                ["$Q.x.latex", "\\frac{1}{2}"],
                ["$Q.coords.latex", "\\left( \\frac{1}{2}, 2 \\right)"],
                ["$Q.xs[1].latex", "\\frac{1}{2}"],
                ["$Q.coords.text", "(1/2, 2)"],
                ["$Q.x.text", "1/2"],
                ["$Q.xs[1].text", "1/2"],
                // a chain of three
                ["$Q.x.latex.text", "\\frac{1}{2}"],
            ]);
            expect(diagnostics).eqls([]);
        },
    );

    it(
        "a list's own properties come first: a property after a property's list names nothing (LISTS-2.3)",
        { tags: principle("LISTS-2.3") },
        async () => {
            const diagnostics = await check([
                ["$l.points.x", "＿"],
                ["$pg.vertices.coords", "＿"],
                ["$Q.xs.hide", "＿"],
            ]);
            expect(diagnostics.map((d) => d.split(":")[0])).eqls([
                "warning doenet-w0200",
                "warning doenet-w0200",
                "warning doenet-w0200",
            ]);
        },
    );

    it(
        "a property after a property's list that the load cannot see is not a chain, and is still reported (LISTS-2.3, DIAGNOSTICS-2.1)",
        { tags: principle("LISTS-2.3", "DIAGNOSTICS-2.1") },
        async () => {
            const { text, diagnostics } = await load(`
    <repeat name="r" for="1"><point name="P">(1,2)</point></repeat>
    <p name="p">$r[1].P.xs.text</p>
    `);
            expect(await text("p")).eq("＿");
            expect(diagnostics().map((d) => d.split(":")[0])).eqls([
                "info doenet-i0018",
            ]);
        },
    );

    it(
        "a step of a chain that names nothing gets the diagnostic a single property gets, naming the reference (DIAGNOSTICS-2.7, DIAGNOSTICS-2.1, DIAGNOSTICS-2.3)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.1",
                    "DIAGNOSTICS-2.3",
                    "DIAGNOSTICS-2.7",
                ),
                "changed",
            ],
        },
        async () => {
            // A first step the point's tag doesn't have is the error at load
            // (DIAGNOSTICS-2.7). A step after a property's value, or after an index, is
            // not checked at load yet, so it stays the warning (#2674).
            const diagnostics = await check([
                ["$Q.bad", ""],
                ["$Q.x.bad", "＿"],
                ["$Q.bad.x", ""],
                ["$Q.x.bad.latex", "＿"],
                ["$Q.x.Latex", "＿"],
                ["$l.points[1].bad", "＿"],
                ["$l.points[1].x.bad", "＿"],
            ]);
            expect(diagnostics).eqls([
                "error doenet-e0106: `$Q.bad` names nothing: a `<point>` has no property `bad`.",
                "error doenet-e0106: `$Q.bad.x` names nothing: a `<point>` has no property `bad`.",
                "warning doenet-w0104: No referent found for reference: `$Q.x.bad`",
                "warning doenet-w0104: No referent found for reference: `$Q.x.bad.latex`",
                "warning doenet-w0104: No referent found for reference: `$Q.x.Latex`. Did you mean `$Q.x.latex`?",
                "warning doenet-w0104: No referent found for reference: `$l.points[1].bad`",
                "warning doenet-w0104: No referent found for reference: `$l.points[1].x.bad`",
            ]);
        },
    );

    it(
        "a chain after an index past the end names nothing, as the index alone does (NAMES-1.3)",
        { tags: principle("NAMES-1.3") },
        async () => {
            const diagnostics = await check([
                ["$l.points[3]", "＿"],
                ["$l.points[3].x", "＿"],
                ["$l.points[3].coords", "＿"],
                ["$pg.vertices[4].x.latex", "＿"],
            ]);
            expect(diagnostics).eqls([]);
        },
    );

    it(
        "a chain after an entry of a list is a property of that entry's value (PROPERTIES-1.3, NAMES-1.3, DIAGNOSTICS-2.1)",
        { tags: principle("PROPERTIES-1.3", "NAMES-1.3", "DIAGNOSTICS-2.1") },
        async () => {
            const { text, type, diagnostics } = await load(`
    <graph name="gr"><point>(3,2)</point><point>(5,4)</point></graph>
    <collect name="c" from="$gr" componentType="point"/>
    <pointList name="pl">(1,2) (3,4) (5,6)</pointList>
    <mathList name="ml">x y</mathList>
    <sequence name="s" from="1" to="3"/>
    <mathInput name="n" prefill="1"/>
    <p name="p1">$pl[2].coords.latex</p>
    <p name="p2">$pl[2].x.latex</p>
    <p name="p3">$pl[2].xs[2].latex</p>
    <p name="p4">$c[2].coords.latex</p>
    <p name="p5">$c[2].x.latex</p>
    <p name="p6">$ml[2].latex.text</p>
    <p name="p7">$s[2].value.latex</p>
    <p name="p8">$pl[$n].coords.latex</p>
    <p name="p9"><text name="t" extend="$pl[$n].x.latex"/></p>
    <p name="past">$pl[5].x.latex $c[5].coords.latex $s[7].value.latex</p>
    <p name="bad">$pl[2].bad.latex</p>
    <p name="list">$c[2].xs.text</p>
    <mathInput name="w" bindValueTo="$pl[3].coords.x"/>
    <p name="plp">$pl</p>
    `);
            for (const [name, shows] of [
                ["p1", "\\left( 3, 4 \\right)"],
                ["p2", "3"],
                ["p3", "4"],
                ["p4", "\\left( 5, 4 \\right)"],
                ["p5", "5"],
                ["p6", "y"],
                ["p7", "2"],
                ["p8", "\\left( 1, 2 \\right)"],
                ["p9", "1"],
                ["past", "＿ ＿ ＿"],
                ["bad", "＿"],
                ["list", "＿"],
            ]) {
                expect(await text(name), name).eq(shows);
            }
            // was `w0180`, an index that selects nothing, for each
            expect(diagnostics()).eqls([
                "warning doenet-w0104: No referent found for reference: `$pl[2].bad.latex`",
                "warning doenet-w0104: No referent found for reference: `$c[2].xs.text`",
            ]);

            await type("n", "3");
            expect(await text("p8")).eq("\\left( 5, 6 \\right)");
            expect(await text("p9")).eq("5");
            await type("n", "5");
            expect(await text("p8")).eq("＿");
            await type("n", "2");
            expect(await text("p8")).eq("\\left( 3, 4 \\right)");
            expect(await text("p9")).eq("3");

            await type("w", "9");
            expect(await text("plp")).eq("(1, 2), (3, 4), (9, 6)");
            expect(diagnostics()).toHaveLength(2);
        },
    );

    it(
        "a chain follows its source as it moves (PROPERTIES-1.3)",
        { tags: principle("PROPERTIES-1.3") },
        async () => {
            const { core, resolvePathToNodeIdx, text } = await load(`
    ${SHAPES}
    <p name="a">$pg.vertices[3].coords</p>
    <p name="b">$Q.x.latex</p>
    `);
            await movePolygon({
                componentIdx: await resolvePathToNodeIdx("pg"),
                pointCoords: { 2: [-1, -2] },
                core,
            });
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("Q"),
                x: 3,
                y: 4,
                core,
            });
            expect(await text("a")).eq("(-1, -2)");
            expect(await text("b")).eq("3");
        },
    );

    it(
        "a chain written as a tag follows its source as it moves (PROPERTIES-1.3)",
        { tags: principle("PROPERTIES-1.3") },
        async () => {
            const { core, resolvePathToNodeIdx, text, diagnostics } =
                await load(`
    ${SHAPES}
    <p name="pt"><text name="t" extend="$Q.x.latex"/></p>
    <p name="pa"><math name="a" extend="$pg.vertices[2].coords"/></p>
    `);
            for (const [x, y] of [
                [3, 4],
                [5, 6],
            ]) {
                await movePoint({
                    componentIdx: await resolvePathToNodeIdx("Q"),
                    x,
                    y,
                    core,
                });
                await movePolygon({
                    componentIdx: await resolvePathToNodeIdx("pg"),
                    pointCoords: { 1: [-x, -y] },
                    core,
                });
                expect(await text("t")).eq(String(x));
                expect(await text("a")).eq(`(${-x}, ${-y})`);
            }
            expect(diagnostics()).eqls([]);
        },
    );

    it(
        "a chain read in an attribute, and written as a tag (PROPERTIES-1.3, NAMES-1.3)",
        { tags: principle("PROPERTIES-1.3", "NAMES-1.3") },
        async () => {
            const { text, sv, diagnostics } = await load(`
    ${SHAPES}
    <graph>
      <point name="R" x="$pg.vertices[3].coords.x" y="$l.points[1].xs[2]"/>
    </graph>
    <p name="pm"><math name="m" extend="$l.points[1].xs[1]"/></p>
    <p name="pt"><text name="t" extend="$Q.x.latex"/> $t</p>
    <p name="pa"><math name="a" extend="$pg.vertices[2].coords"/> $a.x</p>
    <math name="sum">$l.points[1].xs[1] + 1</math>
    <p name="pd">$l.points[1].x{displayDigits="1"}</p>
    `);
            expect((await sv("R")).xs.map((x: any) => x.tree)).eqls([5, 8]);
            expect(await text("m")).eq("7");
            expect(await text("pt")).eq("\\frac{1}{2} \\frac{1}{2}");
            expect(await text("pa")).eq("(3, 4) 3");
            expect(await text("sum")).eq("7 + 1");
            expect(diagnostics()).eqls([]);
        },
    );

    it(
        "a chain through a run-time index follows the index (NAMES-1.3)",
        { tags: principle("NAMES-1.3") },
        async () => {
            const { text, type } = await load(`
    ${SHAPES}
    <mathInput name="pn" prefill="1"/>
    <mathInput name="cn" prefill="1"/>
    <p name="p">$l.points[$pn].xs[$cn]</p>
    <p name="q">$l.points[$pn].coords.latex</p>
    `);
            expect(await text("p")).eq("7");
            expect(await text("q")).eq("\\left( 7, 8 \\right)");
            await type("cn", "2");
            expect(await text("p")).eq("8");
            await type("pn", "2");
            expect(await text("p")).eq("10");
            expect(await text("q")).eq("\\left( 9, 10 \\right)");
            await type("pn", "3");
            expect(await text("p")).eq("＿");
            expect(await text("q")).eq("＿");
            await type("pn", "1");
            expect(await text("p")).eq("8");
        },
    );

    it(
        "a chain written as a tag follows a run-time index (NAMES-1.3)",
        // The reference to the rest of a chain written as a tag was once
        // made a child of itself in the resolver, which then hung on an
        // index change (`failOnResolverParentCycle`)
        { tags: [...principle("NAMES-1.3"), "internal"] },
        async () => {
            const guard = failOnResolverParentCycle();
            onTestFinished(() => guard.mockRestore());
            const { text, type, diagnostics } = await load(`
    ${SHAPES}
    <mathInput name="pn" prefill="1"/>
    <p name="pm"><math name="m" extend="$l.points[$pn].coords"/> $m.x</p>
    <p name="px"><math name="x" extend="$l.points[2].xs[$pn]"/></p>
    <p name="pc"><math name="mc" copy="$l.points[$pn].coords"/></p>
    <p name="pt"><text name="t" extend="$l.points[$pn].coords.latex"/></p>
    `);
            async function expectPoint(n: number) {
                const [x, y] = [
                    [7, 8],
                    [9, 10],
                ][n - 1];
                expect(await text("pm")).eq(`(${x}, ${y}) ${x}`);
                // a copy keeps what it read, as `<point copy="$l.points[$pn]"/>`
                expect(await text("pc")).eq("(7, 8)");
                expect(await text("pt")).eq(`\\left( ${x}, ${y} \\right)`);
            }
            await expectPoint(1);
            expect(await text("px")).eq("9");
            await type("pn", "2");
            await expectPoint(2);
            expect(await text("px")).eq("10");
            await type("pn", "3");
            expect(await text("m")).eq("＿");
            expect(await text("x")).eq("＿");
            expect(await text("mc")).eq("(7, 8)");
            expect(await text("t")).eq("");
            await type("pn", "1");
            await expectPoint(1);
            expect(await text("px")).eq("9");
            expect(diagnostics()).eqls([]);
        },
    );

    it(
        "a chain after an entry of a vector's xs is a property of that math, and a write reaches the displacement (PROPERTIES-1.3, LISTS-2.3, INTERACTION-1.2)",
        { tags: principle("PROPERTIES-1.3", "LISTS-2.3", "INTERACTION-1.2") },
        async () => {
            const { text, type, diagnostics } = await load(`
    <graph><vector name="v" tail="(1,1)" head="(4,5)"/></graph>
    <mathInput name="n" prefill="1"/>
    <p name="p1">$v.xs[1].text</p>
    <p name="p2"><text extend="$v.xs[1].latex"/></p>
    <p name="p3">$v.xs[$n].latex</p>
    <p name="p4">$v.head.xs</p>
    <p name="p5">$v.xs</p>
    <p name="past">$v.xs[3].text</p>
    <mathInput name="w" bindValueTo="$v.xs[1]"/>
    <mathInput name="w2" bindValueTo="$v.xs[2].value"/>
    <p name="vp">$v.head $v.displacement</p>
    `);
            // was a blank with `i0018` "Could not find prop xs[1].text" for
            // each chain
            for (const [name, shows] of [
                ["p1", "3"],
                ["p2", "3"],
                ["p3", "3"],
                ["p4", "4, 5"],
                ["p5", "3, 4"],
                ["past", "＿"],
            ]) {
                expect(await text(name), name).eq(shows);
            }
            expect(diagnostics()).eqls([]);

            await type("w", "7");
            expect(await text("vp")).eq("(8, 5) (7, 4)");
            expect(await text("p1")).eq("7");
            expect(await text("p2")).eq("7");
            await type("w2", "9");
            expect(await text("vp")).eq("(8, 10) (7, 9)");
            await type("n", "2");
            expect(await text("p3")).eq("9");
            await type("n", "3");
            expect(await text("p3")).eq("＿");
            expect(diagnostics()).eqls([]);
        },
    );

    it(
        "a write through a chain whose last step is invertible moves the source (INTERACTION-1.2, PROPERTIES-1.2, PROPERTIES-1.3)",
        {
            tags: principle(
                "INTERACTION-1.2",
                "PROPERTIES-1.2",
                "PROPERTIES-1.3",
            ),
        },
        async () => {
            const { text, sv, type } = await load(`
    ${SHAPES}
    <mathInput name="mi" bindValueTo="$l.points[1].xs[1]"/>
    <mathInput name="mq" bindValueTo="$Q.coords"/>
    <textInput name="ti" bindValueTo="$Q.x.latex"/>
    <p name="p">$l.points[1].coords</p>
    `);
            await type("mi", "3");
            expect(await text("p")).eq("(3, 8)");
            expect((await sv("l")).points[0].map((x: any) => x.tree)).eqls([
                3, 8,
            ]);
            expect((await sv("ti")).value).eq("\\frac{1}{2}");
        },
    );

    it(
        "a chain is read again from saved state (INTERACTION-1.2)",
        { tags: principle("INTERACTION-2.1") },
        async () => {
            const doenetML = `
    ${SHAPES}
    <mathInput name="mi" bindValueTo="$l.points[1].xs[1]"/>
    <p name="p">$l.points[1].coords</p>
    <p name="q">$Q.x.latex</p>
    `;
            const first = await load(doenetML);
            await first.type("mi", "3");
            await movePoint({
                componentIdx: await first.resolvePathToNodeIdx("Q"),
                x: 5,
                y: 6,
                core: first.core,
            });
            await first.core.saveImmediately();
            const second = await load(
                doenetML,
                first.scoreState.state as string,
            );
            expect(await second.text("p")).eq("(3, 8)");
            expect(await second.text("q")).eq("5");
            expect(second.diagnostics()).eqls([]);
        },
    );

    it(
        "a chain whose run-time index is empty is info i0018, as its first step alone is; one written as a literal is a warning (DIAGNOSTICS-2.1, DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.2") },
        async () => {
            const { text, diagnostics, type } = await load(`
    <point name="P">(3,4)</point>
    <line name="l" through="(1,2) (5,6)"/>
    <pointList name="pl">(1,2) (3,4)</pointList>
    <vector name="v" tail="(0,0)" head="(3,4)"/>
    <mathInput name="n"/>
    <p name="p0">$P.xs[$n]</p>
    <p name="p1">$P.xs[$n].latex</p>
    <p name="p2">$P.xs[$n].text</p>
    <p name="p3">$l.points[$n].coords</p>
    <p name="p4">$l.points[1].xs[$n].latex</p>
    <p name="p5">$pl[2].xs[$n].latex</p>
    <p name="p6">$v.xs[$n].latex</p>
    <p name="p7"><text extend="$P.xs[$n].latex"/></p>
    <repeat name="r" for="1" valueName="i">
      <point name="R">(7,8)</point>
      <p name="q">$R.xs[$n].latex</p>
    </repeat>
    `);
            const names = ["p0", "p1", "p2", "p3", "p4", "p5", "p6", "p7"];
            for (const name of names) {
                expect(await text(name), name).eq("＿");
            }
            expect(await text("r[1].q")).eq("＿");
            const empty = [
                "info doenet-i0018: Could not find prop xs[$n] on a component of type point",
                "info doenet-i0018: Could not find prop xs[$n].latex on a component of type point",
                "info doenet-i0018: Could not find prop xs[$n].text on a component of type point",
                "info doenet-i0018: Could not find prop points[$n].coords on a component of type line",
                "info doenet-i0018: Could not find prop xs[$n].latex on a component of type point",
                "info doenet-i0018: Could not find prop pl[2].xs[$n].latex on a component of type pointList",
                "info doenet-i0018: Could not find prop xs[$n].latex on a component of type vector",
                "info doenet-i0018: Could not find prop xs[$n].latex on a component of type point",
                "info doenet-i0054: `$P.xs[$n].latex` names nothing now, so this `<text>` is missing until it does.",
                "info doenet-i0018: Could not find prop xs[$n].latex on a component of type point",
            ];
            expect(diagnostics().toSorted()).eqls(empty.toSorted());

            // Each gives its value once the index selects one
            await type("n", "2");
            expect(await text("p0")).eq("4");
            expect(await text("p1")).eq("4");
            expect(await text("p2")).eq("4");
            expect(await text("p3")).eq("(5, 6)");
            expect(await text("p4")).eq("2");
            expect(await text("p5")).eq("4");
            expect(await text("p6")).eq("4");
            expect(await text("p7")).eq("4");
            expect(await text("r[1].q")).eq("8");

            await type("n", "");
            for (const name of names) {
                expect(await text(name), name).eq("＿");
            }
        },
    );

    it(
        "a chain whose index is written as one that selects nothing is a warning, as its first step alone is (DIAGNOSTICS-2.1, DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.2") },
        async () => {
            const diagnostics = await check([
                ["$Q.xs[0]", "＿"],
                ["$Q.xs[0].latex", "＿"],
            ]);
            expect(diagnostics.toSorted()).eqls([
                "warning doenet-w0104: No referent found for reference: `$Q.xs[0].latex`",
                "warning doenet-w0104: No referent found for reference: `$Q.xs[0]`",
            ]);
        },
    );

    it(
        "a step an item lacks is a warning while the run-time index before it selects nothing, as the DoenetML decides it (DIAGNOSTICS-2.7, DIAGNOSTICS-2.1, DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.2") },
        async () => {
            const { text, diagnostics } = await load(`
    <point name="P">(3,4)</point>
    <line name="l" through="(1,2) (5,6)"/>
    <mathInput name="n"/>
    <p name="p0">$P.xs[$n].bad</p>
    <p name="p1">$P.xs[$n].Latex</p>
    <p name="p2">$l.points[$n].bad</p>
    `);
            for (const name of ["p0", "p1", "p2"]) {
                expect(await text(name), name).eq("＿");
            }
            expect(diagnostics().toSorted()).eqls(
                [
                    "warning doenet-w0104: No referent found for reference: `$P.xs[$n].bad`",
                    "warning doenet-w0104: No referent found for reference: `$P.xs[$n].Latex`. Did you mean `$P.xs[$n].latex`?",
                    "warning doenet-w0104: No referent found for reference: `$l.points[$n].bad`",
                ].toSorted(),
            );
        },
    );
});
