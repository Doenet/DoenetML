import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { movePoint, movePolygon, updateMathInputValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Deep property chains (D19, decided December 2026; Doenet/DoenetML#2810):
 * each step after a property is a property of the value so far, so
 * `$Q.x.latex` is `.latex` of the math `$Q.x` gives, as `$m.latex` is
 * (VAL-1, NAME-2). A list's own properties still come first (D59), and a
 * step that names nothing gets the warning a single property gets (D75).
 */
describe("Deep property chains @group4", async () => {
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
            return core
                .core!.diagnostics.filter(
                    (d: any) => d.type !== "accessibility",
                )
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
        "a property after a vertex, a point of a line, a vector's head or a circle's center is that point's (VAL-1, NAME-2)",
        { tags: principle("VAL-1", "NAME-2") },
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
        "a property after a point's property is that value's, as after a math (VAL-1)",
        { tags: principle("VAL-1") },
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
        "a list's own properties come first: a property after a property's list names nothing (D59, COLL-2)",
        { tags: principle("COLL-2") },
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
        "a step of a chain that names nothing gets the warning a single property gets, naming the reference (D75, DIAG-1, DIAG-3)",
        { tags: principle("DIAG-1", "DIAG-3") },
        async () => {
            const diagnostics = await check([
                ["$Q.bad", "＿"],
                ["$Q.x.bad", "＿"],
                ["$Q.bad.x", "＿"],
                ["$Q.x.bad.latex", "＿"],
                ["$Q.x.Latex", "＿"],
                ["$l.points[1].bad", "＿"],
                ["$l.points[1].x.bad", "＿"],
            ]);
            expect(diagnostics).eqls([
                "warning doenet-w0104: No referent found for reference: `$Q.bad`",
                "warning doenet-w0104: No referent found for reference: `$Q.x.bad`",
                "warning doenet-w0104: No referent found for reference: `$Q.bad.x`",
                "warning doenet-w0104: No referent found for reference: `$Q.x.bad.latex`",
                "warning doenet-w0104: No referent found for reference: `$Q.x.Latex`. Did you mean `$Q.x.latex`?",
                "warning doenet-w0104: No referent found for reference: `$l.points[1].bad`",
                "warning doenet-w0104: No referent found for reference: `$l.points[1].x.bad`",
            ]);
        },
    );

    it(
        "a chain after an index past the end names nothing, as the index alone does (NAME-2)",
        { tags: principle("NAME-2") },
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
        "a chain follows its source as it moves (VAL-1)",
        { tags: principle("VAL-1") },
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
        "a chain written as a tag follows its source as it moves (VAL-1)",
        { tags: principle("VAL-1") },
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
        "a chain read in an attribute, and written as a tag (VAL-1, NAME-2)",
        { tags: principle("VAL-1", "NAME-2") },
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
        "a chain through a run-time index follows the index (NAME-2)",
        { tags: principle("NAME-2") },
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
        "a write through a chain whose last step is invertible moves the source; its latex is read only (INT-2, VAL-2)",
        { tags: principle("INT-2", "VAL-2") },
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
        "a chain is read again from saved state (INT-2)",
        { tags: principle("INT-2", "storage") },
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
});
