import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/** The coordinates of a point's state. */
function xsOf(point: any) {
    return point.stateValues.xs.map((x: any) => x.tree);
}

async function load(doenetML: string) {
    const { core, resolvePathToNodeIdx } = await createTestCore({ doenetML });
    const stateVariables = await core.returnAllStateVariables(false, true);
    async function stateOf(name: string) {
        return stateVariables[await resolvePathToNodeIdx(name)];
    }
    const { errors, warnings, infos } = getDiagnosticsByType(core);
    /** What each diagnostic marks in `doenetML`. */
    function marked(diagnostics: any[]) {
        return diagnostics.map((d) =>
            d.position
                ? doenetML.substring(
                      d.position.start.offset,
                      d.position.end.offset,
                  )
                : undefined,
        );
    }
    return { core, stateOf, errors, warnings, infos, marked };
}

/**
 * DIAGNOSTICS-2.8 (#2738 item 1): an attribute the tag doesn't have is the
 * error `doenet-e0004` at the attribute, and the tag is made as if it
 * weren't written, in every form, written plainly too (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5).
 */
describe("An attribute the tag doesn't have, written plainly @group4", () => {
    it(
        "is an error at the attribute, and the tag is made without it",
        { tags: principle("DIAGNOSTICS-2.4", "DIAGNOSTICS-2.5") },
        async () => {
            const doenetML = `<math name="m" foo="1">x</math>
<p name="p" bar>$m</p>
<number name="n" displayDigits="2" baz="3">1.2345</number>
<point name="P" qux="1">(1,2)</point>`;
            const { stateOf, errors, warnings, marked } = await load(doenetML);
            expect(warnings).eqls([]);
            expect(errors.map((e) => e.code)).eqls(
                Array(4).fill("doenet-e0004"),
            );
            expect(marked(errors)).eqls([
                `foo="1"`,
                `bar`,
                `baz="3"`,
                `qux="1"`,
            ]);
            expect((await stateOf("m")).componentType).eq("math");
            expect((await stateOf("p")).stateValues.text).eq("x");
            // the attributes it has still apply
            expect((await stateOf("n")).stateValues.text).eq("1.2");
            expect(xsOf(await stateOf("P"))).eqls([1, 2]);
        },
    );

    it("is not reported inside a code editor, which ignores its children's errors", async () => {
        const { errors, warnings } = await load(
            `<codeEditor name="ce"><math foo="1">x</math></codeEditor>`,
        );
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
    });

    it(
        "on a module, plainly, copied or extended, is at the attribute (#2738 item 3)",
        { tags: principle("DIAGNOSTICS-2.4", "DIAGNOSTICS-2.8") },
        async () => {
            const source = `<module name="mod"><moduleAttributes><text name="t">a</text></moduleAttributes><p>$t</p></module>`;
            for (const doenetML of [
                `<module name="m2" b="2"><moduleAttributes><text name="t">a</text></moduleAttributes><p>$t</p></module>`,
                `${source}<module copy="$mod" b="2"/>`,
                `${source}<module copyWithState="$mod" b="2"/>`,
                `${source}<module extend="$mod" b="2"/>`,
            ]) {
                const { errors, marked } = await load(doenetML);
                expect(
                    errors.map((e) => e.code),
                    doenetML,
                ).eqls(["doenet-e0004"]);
                expect(marked(errors), doenetML).eqls([`b="2"`]);
            }
        },
    );

    it(
        "a module attribute named like the module's own is marked at that child",
        { tags: principle("DIAGNOSTICS-2.4", "DIAGNOSTICS-2.8") },
        async () => {
            // `doenet-w0075` is marked inside the `<moduleAttributes>`' tag, so
            // it keeps its place as the `e0004` does; before, it was moved to
            // the whole `<moduleAttributes>`. (The copy's own is the same
            // warning at the same place, so it is reported once.)
            const doenetML = `<module name="n" asList="x"><moduleAttributes><text name="asList">d</text></moduleAttributes><p>$asList</p></module>
<module name="c" copy="$n" asList="y"/>`;
            const { warnings, marked } = await load(doenetML);
            expect(warnings.map((w) => w.code)).eqls(["doenet-w0075"]);
            expect(marked(warnings)).eqls([`<text name="asList">d</text>`]);
        },
    );
});

/**
 * DIAGNOSTICS-2.5 (#2738 item 2): a child in error inside a `<graph>` or a `<point>`
 * is left out of what it draws, with its error reported where it is written;
 * the rest of the graph is drawn, and the point keeps its value.
 */
describe(
    "A child in error in a graph or a point @group4",
    { tags: principle("DIAGNOSTICS-2.5") },
    () => {
        it(
            "is left out of the graph, which draws the rest",
            { tags: ["internal"] },
            async () => {
                const doenetML = `<graph name="g"><foo/><point name="P">(1,2)</point><line name="l"><bar/></line><point name="Q">(3,4)</point></graph>`;
                const { stateOf, errors, warnings, marked } =
                    await load(doenetML);
                expect(warnings).eqls([]);
                expect(errors.map((e) => e.code)).eqls([
                    "doenet-e0002",
                    "doenet-e0002",
                ]);
                expect(marked(errors)).eqls([`<foo/>`, `<bar/>`]);
                const graph = await stateOf("g");
                expect(graph.componentType).eq("graph");
                expect(
                    graph.stateValues.graphicalDescendants.map(
                        (c: any) => c.componentType,
                    ),
                ).eqls(["point", "point"]);
                expect(xsOf(await stateOf("P"))).eqls([1, 2]);
                expect(xsOf(await stateOf("Q"))).eqls([3, 4]);
            },
        );

        it(
            "is left out of a point, which keeps its value and has no such constraint",
            { tags: ["internal"] },
            async () => {
                const doenetML = `<graph name="g">
  <point name="P">(1.2,2)<foo/></point>
  <point name="Q">(1.2,2)<constraints><constrainToGrid/></constraints></point>
  <point name="R">(1.2,2)<attractTo><foo/></attractTo><constrainToGrid/></point>
</graph>`;
                const { stateOf, errors, warnings, marked } =
                    await load(doenetML);
                expect(warnings).eqls([]);
                expect(marked(errors)).eqls([
                    `<foo/>`,
                    `<constraints><constrainToGrid/></constraints>`,
                    `<foo/>`,
                ]);
                expect((await stateOf("g")).componentType).eq("graph");
                expect(xsOf(await stateOf("P"))).eqls([1.2, 2]);
                // no constraint: not on the grid
                expect(xsOf(await stateOf("Q"))).eqls([1.2, 2]);
                // the constraint in error is left out, the other applies
                expect(xsOf(await stateOf("R"))).eqls([1, 2]);
                // and the graph shows the errors its points left out, below it
                expect(
                    (await stateOf("g")).stateValues.errorsLeftOutBelow.map(
                        (e: any) => e.message,
                    ),
                ).eqls(errors.map((e) => e.message));
            },
        );

        it(
            "shows below the outermost graph what a point or a graph in it left out",
            { tags: ["internal"] },
            async () => {
                const doenetML = `<graph name="g">
  <graph name="h"><foo/><point name="P">(1,2)<bar/></point></graph>
  <point name="Q" coords="(4,5)"
</graph>`;
                const { stateOf, errors } = await load(doenetML);
                expect(errors.map((e) => e.code)).eqls([
                    "doenet-e0002",
                    "doenet-e0002",
                    "doenet-e0015",
                ]);
                // the point whose tag was not closed is drawn
                expect(xsOf(await stateOf("Q"))).eqls([4, 5]);
                expect(xsOf(await stateOf("P"))).eqls([1, 2]);
                const shown = (await stateOf("g")).stateValues
                    .errorsLeftOutBelow;
                expect(shown.map((e: any) => e.code).sort()).eqls(
                    ["doenet-e0002", "doenet-e0002", "doenet-e0015"].sort(),
                );
                expect(shown.every((e: any) => e.rangeMessage)).eq(true);
            },
        );

        it(
            "keeps an error a composite in it produces, shown below the outermost graph",
            { tags: ["internal"] },
            async () => {
                const doenetML = `<p name="before">a</p>
<graph name="g">
  <group><foo/><point name="P">(1,2)</point></group>
  <graph name="h"><repeat for="1 2" valueName="v"><bar/></repeat></graph>
</graph>
<p name="after">b</p>`;
                const { core, stateOf, errors, marked } = await load(doenetML);
                expect(marked(errors)).eqls([`<foo/>`, `<bar/>`]);
                // not placed in the document beside the graph
                const documentChildren = (
                    await core.returnAllStateVariables(false, true)
                )[0].activeChildren.filter((c: any) => typeof c === "object");
                expect(documentChildren.map((c: any) => c.componentType)).eqls([
                    "p",
                    "graph",
                    "p",
                ]);
                const g = await stateOf("g");
                expect(g.activeChildren.map((c: any) => c.componentType)).eqls([
                    "_error",
                    "point",
                    "graph",
                ]);
                expect(xsOf(await stateOf("P"))).eqls([1, 2]);
                // the graph renders its own below its board, and shows those the
                // graph in it left out there too
                expect(
                    g.stateValues.childErrorsLeftOut.map((e: any) => e.code),
                ).eqls(["doenet-e0002"]);
                expect(
                    g.stateValues.errorsLeftOutBelow.map((e: any) => e.code),
                ).eqls(["doenet-e0002", "doenet-e0002"]);
            },
        );
    },
);

/**
 * DIAGNOSTICS-2.4 (#2738 item 4): a top-level tag no parent uses is marked at the
 * tag, as the `<document>` it is an invalid child of is written nowhere.
 */
describe(
    "An invalid child of the document @group4",
    { tags: principle("DIAGNOSTICS-2.4") },
    () => {
        it("is marked at the child", async () => {
            const doenetML = `<p>a</p>
<award><when>true</when></award>`;
            const { warnings, marked } = await load(doenetML);
            expect(warnings.map((w) => w.code)).eqls(["doenet-w0107"]);
            expect(marked(warnings)).eqls([`<award><when>true</when></award>`]);
        });

        it("is marked at the child when the document is written, too", async () => {
            const doenetML = `<document><p>a</p>
<award><when>true</when></award></document>`;
            const { warnings, marked } = await load(doenetML);
            expect(warnings.map((w) => w.code)).eqls(["doenet-w0107"]);
            expect(marked(warnings)).eqls([`<award><when>true</when></award>`]);
        });
    },
);

/**
 * NAMES-1.7, #2716, #2717 (#2738 item 8): a name after an index (`$r[1].aw`)
 * names the tag in that iteration, so the tag it names is a definition,
 * used where it is referenced, not a misplaced tag.
 */
describe("A tag in a repeat named after an index @group4", () => {
    it("is a definition, with no w0107", async () => {
        const { warnings, errors } = await load(
            `<answer name="ans"><mathInput/><award copy="$r[1].aw"/></answer>
<repeat name="r" for="1 2" valueName="v"><award name="aw"><when>true</when></award></repeat>`,
        );
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
    });

    it("named after an index through a repeat in the item, too", async () => {
        const { warnings, errors } = await load(
            `<answer name="ans"><mathInput/><award copy="$r[1].q[2].aw"/></answer>
<repeat name="r" for="1 2" valueName="v"><repeat name="q" for="1 2" valueName="w"><award name="aw"><when>true</when></award></repeat></repeat>`,
        );
        expect(errors).eqls([]);
        expect(warnings).eqls([]);
    });

    it("a property after an index still uses no tag", async () => {
        const { warnings } = await load(
            `<p>$r[1].aw.awarded</p>
<repeat name="r" for="1 2" valueName="v"><award name="aw"><when>true</when></award></repeat>`,
        );
        expect(warnings.map((w) => w.code)).eqls(["doenet-w0107"]);
    });
});
