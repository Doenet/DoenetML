import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import { updateMathInputValue } from "../utils/actions";
import { createComponentInfoObjects } from "../../utils/componentInfoObjects";
import { copyChildrenReplaceContent } from "../../components/abstract/Copy";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The leftovers of #2705 (#2707, PR 80 of #2509): the tags whose copies add
 * children (`holdsItems`, COPIES-1.10, the lists too), a
 * child a copy doesn't take (DIAGNOSTICS-2.1), a name among the entries a list copy
 * has from its source, an entry of
 * a list copy reading an earlier one (NAMES-1.7), a composite written in a value
 * tag (REFERENCES-2.2), a `NaN` written back to a text (INTERACTION-1.1), and an angle made from
 * a text holding LaTeX (REFERENCES-2.2, VALUES-1.2).
 */
async function load(doenetML: string) {
    let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
        doenetML,
    });

    /**
     * Every diagnostic, as `code: message`, errors first, but the
     * deprecation of each typed list tag written, which is checked.
     */
    function diagnostics() {
        const all = getDiagnosticsByType(core);
        return besideTypedListTagDeprecations(
            [...all.errors, ...all.warnings, ...all.infos],
            doenetML,
        ).map((d: any) => `${d.code}: ${d.message}`);
    }

    /** The errors, as `code: message`. */
    function errors() {
        return getDiagnosticsByType(core).errors.map(
            (d: any) => `${d.code}: ${d.message}`,
        );
    }

    async function component(name: string) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        return stateVariables[await resolvePathToNodeIdx(name)];
    }

    async function stateValue(name: string, variable: string) {
        return (await component(name)).stateValues[variable];
    }

    /** The types of the children `name` has. */
    async function childTypes(name: string) {
        return (await component(name)).activeChildren.map(
            (child: any) => child.componentType,
        );
    }

    async function setMath(name: string, latex: string) {
        await updateMathInputValue({
            latex,
            componentIdx: await resolvePathToNodeIdx(name),
            core,
        });
    }

    async function reload() {
        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
    }

    return {
        diagnostics,
        errors,
        component,
        stateValue,
        childTypes,
        setMath,
        reload,
    };
}

describe("A tag holding a set of like things adds children on a copy (COPIES-1.10, #2707 item 1) @group4", () => {
    it(
        "the tags are marked with holdsItems, which the copy rule reads",
        { tags: ["internal"] },
        () => {
            const componentInfoObjects = createComponentInfoObjects();
            const holders = Object.entries(
                componentInfoObjects.allComponentClasses,
            )
                .filter(
                    ([componentType, componentClass]: [string, any]) =>
                        !componentType.startsWith("_") &&
                        componentClass.holdsItems,
                )
                .map(([componentType]) => componentType)
                .sort();
            expect(holders).eqls([
                "annotations",
                "answer",
                "booleanList",
                "choiceInput",
                "considerAsResponses",
                "constraintUnion",
                "feedbackDefinitions",
                "intervalList",
                "list",
                "mathList",
                "numberList",
                "pointList",
                "styleDefinitions",
                "textList",
                "triggerSet",
                "tupleList",
                "vectorList",
            ]);
            for (const componentType of holders) {
                expect(
                    copyChildrenReplaceContent(
                        componentType,
                        componentInfoObjects,
                    ),
                ).eq(false);
            }
            // a value and an object still replace
            expect(
                copyChildrenReplaceContent("number", componentInfoObjects),
            ).eq(true);
            expect(
                copyChildrenReplaceContent("point", componentInfoObjects),
            ).eq(true);
            // built on a list's code, but no collection (LISTS-1.3, LISTS-2.2)
            for (const componentType of [
                "matrixRow",
                "matrixColumn",
                "controlVectors",
            ]) {
                expect(
                    copyChildrenReplaceContent(
                        componentType,
                        componentInfoObjects,
                    ),
                ).eq(true);
            }
        },
    );

    it(
        "a <considerAsResponses> copy given responses adds them",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<answer name="a1"><mathInput name="mi"/><award><when>$mi=1</when></award>
  <considerAsResponses name="car"><math>1</math></considerAsResponses>
</answer>
<answer name="a2"><mathInput name="mi2"/><award><when>$mi2=1</when></award>
  <considerAsResponses name="car2" copy="$car"><math>2</math></considerAsResponses>
</answer>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await d.childTypes("car2")).eqls(["math", "math"]);
            await d.reload();
            expect(await d.childTypes("car2")).eqls(["math", "math"]);
        },
    );

    it(
        "an <annotations> copy given annotations adds them",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<graph renderer="prefigure">
  <point name="P"/>
  <annotations name="an"><annotation ref="$P" text="first"/></annotations>
  <annotations name="an2" copy="$an"><annotation ref="$P" text="second"/></annotations>
</graph>
`);
            expect(await d.childTypes("an2")).eqls([
                "annotation",
                "annotation",
            ]);
        },
    );

    it(
        "a list copy given entries adds them after its source's, unlinked (COPIES-1.10)",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<mathList name="ml"><math name="h">1</math> 2</mathList>
<mathList name="c" copy="$ml">3 4</mathList>
<list name="l">1 2</list>
<list name="c2" copy="$l">3 4</list>
<textList name="tl">a b</textList>
<textList name="c3" copy="$tl"><text>c</text></textList>
<mathInput name="mi">$h</mathInput>
<math name="ch">$c.h</math>
`);
            expect(d.diagnostics()).eqls([]);
            const maths = async (name: string) =>
                (await d.stateValue(name, "maths")).map((m: any) => m.tree);
            expect(await maths("c")).eqls([1, 2, 3, 4]);
            expect(await d.stateValue("c", "numItems")).eq(4);
            expect(await maths("c2")).eqls([1, 2, 3, 4]);
            expect(await d.stateValue("c3", "texts")).eqls(["a", "b", "c"]);
            // the source's entries are copied as they were, not linked
            await d.setMath("mi", "7");
            expect(await maths("ml")).eqls([7, 2]);
            expect(await maths("c")).eqls([1, 2, 3, 4]);
            // and `$c.h` names the copy's `h`
            expect((await d.stateValue("ch", "value")).tree).eq(1);
            await d.reload();
            expect(await maths("ml")).eqls([7, 2]);
            expect(await maths("c")).eqls([1, 2, 3, 4]);
        },
    );

    it(
        "a matrix's <row> or <column>, and a curve's <controlVectors>, built on a list's code but no collection, replace them, as before",
        { tags: [...principle("LISTS-1.3"), "internal"] },
        async () => {
            const d = await load(`
<matrix name="M"><row name="r">1 2</row><row>3 4</row></matrix>
<matrix name="M2"><row copy="$r">5</row></matrix>
<matrix name="N"><column name="c">1 2</column></matrix>
<matrix name="N2"><column copy="$c">5</column></matrix>
<graph>
  <curve through="(1,2) (3,4) (5,1)"><bezierControls>
    <controlVectors name="cv">(1,1)</controlVectors>
  </bezierControls></curve>
  <curve name="c2" through="(1,2) (3,4) (5,1)"><bezierControls>
    <controlVectors name="cv2" copy="$cv">(2,2)</controlVectors>
  </bezierControls></curve>
  <curve name="c3" through="(1,2) (3,4) (5,1)"><bezierControls>
    <controlVectors>(2,2)</controlVectors>
  </bezierControls></curve>
</graph>
`);
            expect(d.diagnostics()).eqls([]);
            const matrix = async (name: string) =>
                (await d.stateValue(name, "matrix")).map((row: any) =>
                    row.map((m: any) => m.tree),
                );
            // a row is a 1×n matrix, a column an n×1 (NAMES-1.3), not a collection
            // (LISTS-1.3), so the written entries replace the source's
            expect(await matrix("M2")).eqls([[5]]);
            expect(await matrix("N2")).eqls([[5]]);
            // the control vectors of one point (LISTS-1.3), so the written vector
            // replaces the source's, and the curve is the one written with it
            expect(
                (await d.stateValue("cv2", "vectors")).map((v: any) =>
                    v.map((m: any) => m.tree),
                ),
            ).eqls([[2, 2]]);
            const controls = async (name: string) =>
                (await d.stateValue(name, "controlVectors")).map((point: any) =>
                    point.map((v: any) => v.map((x: any) => x.tree ?? x)),
                );
            expect(await controls("c2")).eqls(await controls("c3"));
            expect((await controls("c2"))[0][0]).eqls([2, 2]);
        },
    );

    it("a <row> or <column> copy takes a <point> as the row written alone does", async () => {
        const d = await load(`
<matrix name="M"><row name="r">1 2</row></matrix>
<matrix name="M2"><row copy="$r">5 <point>(3,4)</point></row></matrix>
<matrix name="M3"><row>5 <point>(3,4)</point></row></matrix>
<matrix name="N"><column name="k">1 2</column></matrix>
<matrix name="N2"><column copy="$k"><point>(3,4)</point></column></matrix>
`);
        const matrix = async (name: string) =>
            (await d.stateValue(name, "matrix")).map((row: any) =>
                row.map((m: any) => m.tree),
            );
        // the point is read as the math of its coordinates, an entry
        expect(await matrix("M2")).eqls([[5, ["vector", 3, 4]]]);
        expect(await matrix("M2")).eqls(await matrix("M3"));
        expect(await matrix("N2")).eqls([[["vector", 3, 4]]]);
        expect(d.diagnostics()).eqls([]);
    });

    it("a <choiceInput> copy given choices adds them, as before", async () => {
        const d = await load(`
<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
<choiceInput name="ci2" copy="$ci"><choice>c</choice></choiceInput>
`);
        expect(d.diagnostics()).eqls([]);
        expect(await d.stateValue("ci2", "choiceTexts")).eqls(["a", "b", "c"]);
    });
});

describe(
    "A child a copy doesn't take is left out (COPIES-1.10, DIAGNOSTICS-2.1, #2707 item 2) @group4",
    { tags: principle("DIAGNOSTICS-2.1") },
    () => {
        it("a <point> or a <circle> on a copy of a <number>", async () => {
            const d = await load(`
<number name="n">2</number>
<number name="c" copy="$n"><point/></number>
<number name="c2" copy="$n"><circle/></number>
`);
            expect(d.diagnostics()).eqls([
                "doenet-w0107: Invalid children for `<number>`: Found invalid children: `<point>`",
                "doenet-w0107: Invalid children for `<number>`: Found invalid children: `<circle>`",
            ]);
            expect(await d.stateValue("c", "value")).eq(2);
            expect(await d.stateValue("c2", "value")).eq(2);
            await d.reload();
            expect(await d.stateValue("c", "value")).eq(2);
            expect(await d.stateValue("c2", "value")).eq(2);
        });

        it("a child the tag's sugar or an adapter reads is taken, as on the tag written alone", async () => {
            // A `<number>` or a `<text>` in a `<point>` is a coordinate (the
            // point's sugar reads its children as math), a `<math>` in a
            // `<line>` its equation, `$a x` in a `<function>` its formula, a
            // `<point>` in an `<m>` the math it stands in as: each was dropped
            // with `w0107`, keeping the source's
            const d = await load(`
<number name="a">5</number>
<point name="P">(1,2)</point>
<point name="P2" copy="$P"><number>3</number></point>
<point name="P3" copy="$P">($a, 4)</point>
<point name="P4" copy="$P"><text>(5,6)</text></point>
<line name="l">y=x</line>
<line name="l2" copy="$l"><math>y=2x</math></line>
<function name="f">x^2</function>
<function name="f2" copy="$f">$a x</function>
<m name="mm">x</m>
<m name="m2" copy="$mm"><point>(3,4)</point></m>
<point name="P5" copy="$P"><circle/></point>
`);
            expect(d.diagnostics()).eqls([
                "doenet-w0107: Invalid children for `<point>`: Found invalid children: `<circle>`",
            ]);
            expect((await d.stateValue("P2", "coords")).toString()).eq("3");
            expect((await d.stateValue("P3", "coords")).toString()).eq(
                "(5, 4)",
            );
            expect((await d.stateValue("P4", "coords")).toString()).eq(
                "(5, 6)",
            );
            expect((await d.stateValue("l2", "equation")).toString()).eq(
                "y = 2 x",
            );
            expect((await d.stateValue("f2", "formula")).toString()).eq("5 x");
            expect(await d.stateValue("m2", "latex")).eq(
                "\\left( 3, 4 \\right)",
            );
            // a `<circle>`, which the point written alone doesn't take either,
            // is left out, and the copy keeps its source's
            expect((await d.stateValue("P5", "coords")).toString()).eq(
                "(1, 2)",
            );
        });

        it(
            "a vector or math a <bezierControls> copy is given is a control, as on the tag written alone",
            { tags: ["internal"] },
            async () => {
                // the sugar of `<bezierControls>` wraps each in a `<controlVectors>`;
                // each was dropped with `w0107`, keeping the source's controls
                const d = await load(`
<vector name="v">(5,6)</vector>
<graph>
<curve through="(0,0) (2,2)"><bezierControls name="b">(1,1) (1,1)</bezierControls></curve>
<curve through="(0,0) (2,2)"><bezierControls name="b2" copy="$b"><vector>(3,4)</vector> $v</bezierControls></curve>
<curve through="(0,0) (2,2)"><bezierControls name="b3" copy="$b"><math>(7,8)</math> <point>(1,2)</point></bezierControls></curve>
<curve through="(0,0) (2,2)"><bezierControls name="alone"><vector>(3,4)</vector> $v</bezierControls></curve>
</graph>
`);
                expect(d.diagnostics()).eqls([
                    "doenet-w0107: Invalid children for `<bezierControls>`: Found invalid children: `<point>`",
                ]);
                const controls = async (name: string) =>
                    (await d.stateValue(name, "controls")).map((vectors: any) =>
                        vectors.map((v: any) => v.toString()),
                    );
                expect(await controls("b2")).eqls(await controls("alone"));
                expect(await controls("b2")).eqls([
                    ["3,4", "-3,-4"],
                    ["5,6", "-5,-6"],
                ]);
                // a `<point>`, which the tag written alone doesn't take either, is
                // left out
                expect((await controls("b3"))[0]).eqls(["7,8", "-7,-8"]);
            },
        );

        it("a <label> on a copy of a tag that takes no label", async () => {
            const d = await load(`
<text name="t">hi</text>
<text name="c" copy="$t"><label>L</label></text>
<number name="n">2</number>
<number name="c2" copy="$n"><label>L</label></number>
<label name="lab">M</label>
<text name="c3" copy="$t">$lab</text>
`);
            expect(d.diagnostics()).eqls([
                "doenet-w0107: Invalid children for `<text>`: Found invalid children: `<label>`",
                "doenet-w0107: Invalid children for `<number>`: Found invalid children: `<label>`",
                "doenet-w0107: Invalid children for `<text>`: Found invalid children: `<label>`",
            ]);
            expect(await d.stateValue("c", "value")).eq("hi");
            expect(await d.stateValue("c2", "value")).eq(2);
            // a reference to a label too (it was `hiM`)
            expect(await d.stateValue("c3", "value")).eq("hi");
        });

        it("a reference to a <point> on a <text> copy reads its coordinates, as written alone; a <point> written there is left out", async () => {
            // a reference to a graphical component reads its value where a
            // value is read (VALUES-2.2), as `<text>$P</text>` alone does; it was
            // left out with `w0107`, keeping the source's
            const d = await load(`
<point name="P">(8,9)</point>
<text name="t">hi</text>
<text name="c" copy="$t">$P</text>
<textInput name="ti" prefill="hi"/>
<textInput name="ti2" copy="$ti">$P</textInput>
<text name="c2" copy="$t"><point>(3,4)</point></text>
`);
            expect(d.diagnostics()).eqls([
                "doenet-w0107: Invalid children for `<text>`: Found invalid children: `<point>`",
            ]);
            expect(await d.stateValue("c", "value")).eq("(8, 9)");
            expect(await d.stateValue("ti2", "value")).eq("(8, 9)");
            expect(await d.stateValue("c2", "value")).eq("hi");
        });

        it(
            "a reference to a <label>, or a component no entry is made from, on a copy of a list",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<label name="lab">L</label>
<mathList name="ml">1 2</mathList>
<mathList name="c" copy="$ml">$lab</mathList>
<mathList name="c2" copy="$ml"><circle/> 3</mathList>
`);
                // the error it is in the list written alone (`<list type="math">`
                // takes no `<label>` or `<circle>`, #3255); the source stays
                expect(d.diagnostics()).eqls([
                    'doenet-e0076: `<list>` takes items of one type, but it has `type="math"` and a `<label>`. Give each type a `<list>` of its own.',
                    'doenet-e0076: `<list>` takes items of one type, but it has `type="math"` and a `<circle>`. Give each type a `<list>` of its own.',
                ]);
                expect((await d.component("c")).componentType).eq("_error");
                expect((await d.component("c2")).componentType).eq("_error");
                expect(
                    (await d.stateValue("ml", "maths")).map((m: any) => m.tree),
                ).eqls([1, 2]);
            },
        );

        it(
            "a <point> on a copy of a <vectorList>, which takes no point, though a vector can be made from one",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<vectorList name="vl">(1,2) (5,6)</vectorList>
<vectorList name="c" copy="$vl"><point>(3,4)</point></vectorList>
<pointList name="pl">(1,2)</pointList>
<pointList name="c2" copy="$pl"><vector>(3,4)</vector></pointList>
`);
                // as `<list type="vector"><point/></list>` written alone, the point
                // is read as a `<vector>` (LISTS-2.8), so the copy adds it after
                // its source's entries
                expect(d.diagnostics()).eqls([]);
                expect(
                    (await d.stateValue("c", "vectors")).map((v: any) =>
                        v.map((x: any) => x.tree),
                    ),
                ).eqls([
                    [1, 2],
                    [5, 6],
                    [3, 4],
                ]);
                // a `<pointList>` takes a `<vector>` (as its displacement), as alone
                expect(
                    (await d.stateValue("c2", "points")).map((v: any) =>
                        v.map((x: any) => x.tree),
                    ),
                ).eqls([
                    [1, 2],
                    [3, 4],
                ]);
            },
        );

        it(
            "a child that makes the value still replaces it, also one read as what it stands in as",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<number name="n">2</number>
<number name="c" copy="$n">5</number>
<number name="c2" copy="$n"><line through="(0,0) (1,2)"/></number>
`);
                expect(await d.stateValue("c", "value")).eq(5);
                // as `<number><line/></number>` is: a blank, with its warning
                expect(await d.stateValue("c2", "valueMissing")).eq(true);
                expect(d.diagnostics()).eqls([
                    "doenet-w0203: This `<line>` is read only as a `<math>`, which a `<number>` doesn't take, so it is a blank here. To use its slope, give it a name and write that name followed by `.slope`.",
                ]);
            },
        );

        it(
            "an input, or a value that is a blank in the list, on a copy of a list is an entry after its source's, as in the list written alone",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<numberList name="nl">1 2</numberList>
<textList name="tl">a b</textList>
<textInput name="ti" prefill="5"/>
<mathInput name="mi" prefill="7"/>
<boolean name="b">true</boolean>
<numberList name="c" copy="$nl">$ti</numberList>
<textList name="c2" copy="$tl">$mi</textList>
<numberList name="c3" copy="$nl">$b</numberList>
`);
                expect(await d.stateValue("c", "numbers")).eqls([1, 2, 5]);
                expect(await d.stateValue("c2", "texts")).eqls(["a", "b", "7"]);
                const c3 = await d.stateValue("c3", "numbers");
                expect(c3.slice(0, 2)).eqls([1, 2]);
                expect(c3[2]).toBeNaN();
                // as `<numberList>$b</numberList>` is: a blank, with its warning
                expect(d.diagnostics()).eqls([
                    "doenet-w0203: `$b` is true or false, not a number, so it is a blank here. To count it as 1 or 0, write `<number convertBoolean>$b</number>`.",
                ]);
            },
        );

        it(
            "a list on a copy of a list gives its entries after its source's, as in the list written alone",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<numberList name="nl">1 2</numberList>
<mathList name="ml">1 2</mathList>
<numberList name="other">8 9</numberList>
<numberList name="c" copy="$nl"><sequence from="3" length="2"/> 7</numberList>
<mathList name="c2" copy="$ml"><sequence from="3" length="1"/></mathList>
<mathList name="c3" copy="$ml">$other</mathList>
<pointList name="pl">(1,2)</pointList>
<pointList name="c4" copy="$pl"><sequence from="3" length="1"/></pointList>
<pointList name="w4">$pl <sequence from="3" length="1"/></pointList>
`);
                expect(await d.stateValue("c", "numbers")).eqls([
                    1, 2, 3, 4, 7,
                ]);
                expect(
                    (await d.stateValue("c2", "maths")).map((m: any) => m.tree),
                ).eqls([1, 2, 3]);
                expect(
                    (await d.stateValue("c3", "maths")).map((m: any) => m.tree),
                ).eqls([1, 2, 8, 9]);
                // a list of points reads a sequence as `<point>` does, a blank
                // with its warning (LISTS-2.8), after its source's entries, as
                // the list holding a reference to the source does
                const points = async (name: string) =>
                    (await d.stateValue(name, "pointCoords")).map(
                        (v: any) => v.tree,
                    );
                expect(await points("c4")).eqls([["vector", 1, 2], "＿"]);
                expect(await points("c4")).eqls(await points("w4"));
                expect(d.diagnostics()).eqls([
                    "doenet-w0203: This `<sequence>` is a list, several values, and coordinates are one value, a tuple, so it is a blank here. To use its items as the coordinates, write it in brackets.",
                    "doenet-w0203: This `<sequence>` is a list, several values, and coordinates are one value, a tuple, so it is a blank here. To use its items as the coordinates, write it in brackets.",
                ]);
            },
        );

        it(
            "a boolean on a copy of a <pointList> is a blank entry, and a <label> on a copy of a <textList> its text, after the source's, as in the list written alone; a <p> is no entry",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<pointList name="pl">(1,2)</pointList>
<boolean name="b">true</boolean>
<pointList name="c" copy="$pl">$b</pointList>
<mathList name="ml">1 2</mathList>
<mathList name="c2" copy="$ml"><p>3</p></mathList>
<textList name="tl">a b</textList>
<textList name="c3" copy="$tl"><label>L</label></textList>
`);
                // as `<pointList>$b</pointList>` is: a blank, with its warning
                expect(
                    (await d.stateValue("c", "pointCoords")).map(
                        (v: any) => v.tree,
                    ),
                ).eqls([["vector", 1, 2], "＿"]);
                // a `<p>` is the error it is in `<list type="math">` (#3255)
                expect((await d.component("c2")).componentType).eq("_error");
                // as `<textList><label>L</label></textList>` is: its text
                expect(await d.stateValue("c3", "texts")).eqls(["a", "b", "L"]);
                expect(d.diagnostics()).eqls([
                    'doenet-e0076: `<list>` takes items of one type, but it has `type="math"` and a `<p>`. Give each type a `<list>` of its own.',
                    "doenet-w0203: `$b` is true or false, not a number, so it is a blank here. To count it as 1 or 0, write `<number convertBoolean>$b</number>`.",
                ]);
            },
        );
    },
);

/**
 * A copy of a list given only one child, against a list holding a
 * reference to the source and that child (`<mathList>$src child</mathList>`):
 * the copy has the same entries, its source's and then what the list takes
 * of the child (an entry, a blank, or none), as lists are `holdsItems` (COPIES-1.10). Each child is written in the list and named by a
 * reference (`$r_point`).
 */
describe("A copy of a list adds what the list written alone takes (COPIES-1.10, #2707 item 2) @group4", () => {
    const sources: Record<string, string> = {
        mathList: "1 2",
        numberList: "1 2",
        textList: "a b",
        booleanList: "true true",
        pointList: "(1,2) (5,6)",
        vectorList: "(1,2) (5,6)",
        intervalList: "(1,2) (5,6)",
        tupleList: "(1,2) (5,6)",
    };
    const children: Record<string, string> = {
        math: "<math>3</math>",
        number: "<number>3</number>",
        integer: "<integer>3</integer>",
        text: "<text>3</text>",
        boolean: "<boolean>true</boolean>",
        point: "<point>(3,4)</point>",
        vector: "<vector>(3,4)</vector>",
        interval: "<interval>(3,4)</interval>",
        angle: "<angle>3</angle>",
        line: "<line/>",
        circle: "<circle/>",
        m: "<m>3</m>",
        function: "<function>x</function>",
        matrix: "<matrix><row>1 2</row></matrix>",
        ion: "<ion>H</ion>",
        label: "<label>L</label>",
        p: "<p>3</p>",
        span: "<span>3</span>",
        sequence: "<sequence length='1' from='3'/>",
        group: "<group><math>3</math></group>",
        // only as references: one written in a list is an error there
        mathInput: "<mathInput prefill='3'/>",
        textInput: "<textInput prefill='3'/>",
        booleanInput: "<booleanInput/>",
        choiceInput: "<choiceInput><choice>3</choice></choiceInput>",
    };
    const onlyAsReference = new Set([
        "mathInput",
        "textInput",
        "booleanInput",
        "choiceInput",
    ]);
    const entriesOf = (value: any): any =>
        Array.isArray(value) ? value.map(entriesOf) : (value?.tree ?? value);

    for (const [listType, source] of Object.entries(sources)) {
        // Every list but `<intervalList>` holds its entries in a state
        // variable that is not a property (`maths`, `pointCoords`, …).
        it(
            `a <${listType}>`,
            { tags: listType === "intervalList" ? [] : ["internal"] },
            async () => {
                const cases: string[] = [];
                let doenetML = `<${listType} name="src">${source}</${listType}>\n`;
                for (const [kind, written] of Object.entries(children)) {
                    doenetML += written.replace(
                        /^<(\w+)/,
                        `<$1 name="r_${kind}"`,
                    );
                    for (const how of ["inline", "ref"]) {
                        if (how === "inline" && onlyAsReference.has(kind)) {
                            continue;
                        }
                        const child = how === "inline" ? written : `$r_${kind}`;
                        const name = `${kind}_${how}`;
                        doenetML += `<${listType} name="with_${name}">$src ${child}</${listType}>`;
                        doenetML += `<${listType} name="alone_${name}">${child}</${listType}>`;
                        doenetML += `<${listType} name="copy_${name}" copy="$src">${child}</${listType}>\n`;
                        cases.push(name);
                    }
                }
                const d = await load(doenetML);
                const variable = Object.keys(
                    (await d.component("src")).stateValues,
                ).find((name) =>
                    [
                        "maths",
                        "numbers",
                        "texts",
                        "booleans",
                        "pointCoords",
                        "vectorDisplacements",
                        "intervals",
                    ].includes(name),
                )!;
                const entries = async (name: string) =>
                    entriesOf(await d.stateValue(name, variable));
                const sourceEntries = await entries("src");
                for (const name of cases) {
                    const copy = await entries(`copy_${name}`);
                    // a child the list takes no entry from is the error it is
                    // in the list holding the reference (#3255)
                    const copyType = (await d.component(`copy_${name}`))
                        .componentType;
                    expect(copyType, `${listType}: ${name}`).eq(
                        (await d.component(`with_${name}`)).componentType,
                    );
                    if (copyType === "_error") {
                        continue;
                    }
                    // A `<tupleList>` reads `$src $r` as one product ("Found,
                    // not fixed" in #2783), so there the copy is checked against
                    // the source's entries and the list written alone.
                    const expected =
                        listType === "tupleList" && name.endsWith("_ref")
                            ? [
                                  ...sourceEntries,
                                  ...(await entries(`alone_${name}`)),
                              ]
                            : await entries(`with_${name}`);
                    expect(copy, `${listType}: ${name}`).eqls(expected);
                    expect(copy.slice(0, sourceEntries.length)).eqls(
                        sourceEntries,
                    );
                }
            },
        );
    }

    it("an input written in a copy of a list is the error it is in the list written alone", async () => {
        const d = await load(`
<mathList name="ml">1 2</mathList>
<mathList name="alone"><textInput/></mathList>
<mathList name="c" copy="$ml"><textInput/></mathList>
`);
        expect(
            d.errors().filter((e) => e.startsWith("doenet-e0100")),
        ).toHaveLength(2);
    });
});

describe("A name among the entries a list copy has from its source names them (COPIES-1.10, #2707 item 3) @group4", () => {
    it(
        "on a copy given entries, bare and as a tag, and through a copy of one",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<mathList name="L"><math name="h">1</math> 2</mathList>
<mathList copy="$L" name="L2"><math>3</math></mathList>
<mathList copy="$L2" name="L3"/>
<p name="p">$L2.h</p>
<math name="m" extend="$L2.h"/>
<math name="m3">$L3.h</math>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await d.stateValue("p", "text")).eq("1");
            expect((await d.stateValue("m", "value")).tree).eq(1);
            expect((await d.stateValue("m3", "value")).tree).eq(1);
            expect(
                (await d.stateValue("L3", "maths")).map((m: any) => m.tree),
            ).eqls([1, 2, 3]);
            await d.reload();
            expect(d.diagnostics()).eqls([]);
            expect(await d.stateValue("p", "text")).eq("1");
        },
    );

    it("a copy given no entries has its source's, which the name names", async () => {
        const d = await load(`
<mathList name="L"><math name="h">1</math> 2</mathList>
<mathList copy="$L" name="L3"/>
<math name="m">$L3.h</math>
`);
        expect(d.diagnostics()).eqls([]);
        expect((await d.stateValue("m", "value")).tree).eq(1);
    });
});

describe("An entry of a list copy given entries reads an earlier one (NAMES-1.7, #2707 item 4) @group4", () => {
    it(
        "of a <numberList>, a <mathList> and a <textList>",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<numberList name="L">1 2</numberList>
<numberList name="L2" copy="$L">5 <number>$L2[3]+1</number></numberList>
<numberList name="L3" copy="$L"><number>$L3[4]+1</number> 5</numberList>
<numberList name="L4" copy="$L"><number>$L4[2]+1</number></numberList>
<mathList name="M">1 2</mathList>
<mathList name="M2" copy="$M">5 <math>$M2[3]+1</math></mathList>
<textList name="T">a b</textList>
<textList name="T2" copy="$T">c <text>$T2[3]d</text></textList>
`);
            // after the source's entries, which come first
            expect(d.diagnostics()).eqls([]);
            expect(await d.stateValue("L2", "numbers")).eqls([1, 2, 5, 6]);
            expect(await d.stateValue("L3", "numbers")).eqls([1, 2, 6, 5]);
            expect(await d.stateValue("L4", "numbers")).eqls([1, 2, 3]);
            expect(
                (await d.stateValue("M2", "maths")).map((m: any) => m.tree),
            ).eqls([1, 2, 5, ["+", 5, 1]]);
            expect(await d.stateValue("T2", "texts")).eqls([
                "a",
                "b",
                "c",
                "cd",
            ]);
        },
    );

    it("a real cycle is still one", async () => {
        const d = await load(`
<numberList name="L">1 2</numberList>
<numberList name="L2" copy="$L"><number>$L2[3]+1</number></numberList>
`);
        expect(d.errors()).eqls([
            "doenet-e0005: Circular dependency detected involving `<list>` component.",
        ]);
    });
});

describe("A list's extend given children is its source's entries, shared, then its own (REFERENCES-1.9) @group4", () => {
    const maths = async (d: any, name: string) =>
        (await d.stateValue(name, "maths")).map((m: any) => m.tree);

    it(
        "as the list holding the reference and them, linked both ways, with properties of its own",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<mathList name="l"><math name="h">1</math> 2</mathList>
<mathList name="e" extend="$l">3 4</mathList>
<list name="L">1 2</list>
<list name="E" extend="$L">3 4</list>
<math name="m">$e.h</math>
<mathInput name="mi">$e[1]</mathInput>
<mathInput name="mi2">$h</mathInput>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await maths(d, "e")).eqls([1, 2, 3, 4]);
            expect(await d.stateValue("e", "numItems")).eq(4);
            expect(await d.stateValue("l", "numItems")).eq(2);
            expect(await maths(d, "E")).eqls([1, 2, 3, 4]);
            expect(await d.stateValue("E", "numItems")).eq(4);
            // a name among `l`'s entries reaches `l`'s
            expect((await d.stateValue("m", "value")).tree).eq(1);
            // an edit of a shared entry through the extend reaches `l`
            await d.setMath("mi", "7");
            expect(await maths(d, "l")).eqls([7, 2]);
            expect(await maths(d, "e")).eqls([7, 2, 3, 4]);
            expect((await d.stateValue("m", "value")).tree).eq(7);
            // and one of `l` reaches the extend
            await d.setMath("mi2", "9");
            expect(await maths(d, "e")).eqls([9, 2, 3, 4]);
            await d.reload();
            expect(d.diagnostics()).eqls([]);
            expect(await maths(d, "l")).eqls([9, 2]);
            expect(await maths(d, "e")).eqls([9, 2, 3, 4]);
        },
    );

    it(
        "set as a whole, its count is fixed (ACTIONS-1.4); with no children it is the source (ACTIONS-1.4)",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<mathList name="l">1 2</mathList>
<mathList name="e" extend="$l">3 4</mathList>
<mathInput name="mi" list>$e</mathInput>
<mathList name="l2">1 2</mathList>
<mathList name="e2" extend="$l2"/>
<mathInput name="mi2" list>$e2</mathInput>
`);
            await d.setMath("mi", "5,6,7,8");
            expect(await maths(d, "l")).eqls([5, 6]);
            expect(await maths(d, "e")).eqls([5, 6, 7, 8]);
            await d.setMath("mi", "1,2,3");
            expect(await maths(d, "e")).eqls([5, 6, 7, 8]);
            await d.setMath("mi2", "5,6,7");
            expect(await maths(d, "l2")).eqls([5, 6, 7]);
            expect(await maths(d, "e2")).eqls([5, 6, 7]);
        },
    );

    it(
        "set as a whole by an <updateValue>, its count is fixed too, with a warning",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<mathList name="l">1 2</mathList>
<mathList name="e" extend="$l">3 4</mathList>
<updateValue name="u4" target="$e" newValue="5,6,7,8"/>
<updateValue name="u3" target="$e" newValue="1,2,3"/>
`,
            });
            const maths = async (name: string) =>
                (await core.returnAllStateVariables(false, true))[
                    await resolvePathToNodeIdx(name)
                ].stateValues.maths.map((m: any) => m.tree);
            const update = async (name: string) =>
                core.requestAction({
                    componentIdx: await resolvePathToNodeIdx(name),
                    actionName: "updateValue",
                    args: {},
                });
            expect(getDiagnosticsByType(core).errors).eqls([]);
            await update("u4");
            expect(await maths("l")).eqls([5, 6]);
            expect(await maths("e")).eqls([5, 6, 7, 8]);
            await update("u3");
            expect(await maths("e")).eqls([5, 6, 7, 8]);
            expect(
                getDiagnosticsByType(core).warnings.map((w: any) => w.code),
            ).eqls(["doenet-w0267", "doenet-w0267", "doenet-w0223"]);
        },
    );

    it(
        "an entry of another type is the error it is in the list holding the reference, and a child it doesn't take is left out",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<list name="L">1 2</list>
<list name="E" extend="$L"><text>a</text></list>
<numberList name="nl">1 2</numberList>
<numberList name="e" extend="$nl"><circle/></numberList>
`);
            // a `<circle>` is the error it is in the list holding the
            // reference too (#3255)
            expect(d.errors().map((e) => e.slice(0, 12))).eqls([
                "doenet-e0076",
                "doenet-e0076",
            ]);
            expect(d.diagnostics()).toContain(
                "doenet-e0076: `<list>` takes items of one type, but it has a `<number>` and a `<circle>`. Give each type a `<list>` of its own.",
            );
            expect((await d.component("e")).componentType).eq("_error");
            expect(await d.stateValue("nl", "numbers")).eqls([1, 2]);
        },
    );

    it(
        "a <label> or a <shortDescription> on it is read as in that list, not an error",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<mathList name="l">1 2</mathList>
<mathList name="e" extend="$l"><label>L</label></mathList>
<mathList name="e2" extend="$l"><shortDescription>S</shortDescription></mathList>
<textList name="tl">a</textList>
<textList name="e3" extend="$tl"><label>L</label></textList>
`);
            // as in `<list type="math">$l <label>L</label></list>`: the error
            // it is there (#3255; it was left out with `w0107`, and before that
            // `e0057`); a list of texts reads it as an entry's text
            // (REFERENCES-1.9 over item 5 for a list)
            expect(d.diagnostics()).eqls([
                "doenet-e0076: `<list>` takes items of one type, but it has a `<math>` and a `<label>`. Give each type a `<list>` of its own.",
                "doenet-e0076: `<list>` takes items of one type, but it has a `<math>` and a `<shortDescription>`. Give each type a `<list>` of its own.",
            ]);
            expect((await d.component("e")).componentType).eq("_error");
            expect((await d.component("e2")).componentType).eq("_error");
            expect(await maths(d, "l")).eqls([1, 2]);
            expect(await d.stateValue("e3", "texts")).eqls(["a", "L"]);
        },
    );
});

describe("A list made from any collection may add entries (REFERENCES-1.9) @group4", () => {
    it(
        "of a <sequence>, a <sort>, a <shuffle>, a <collect>, a <repeat> and a property of several values",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<sequence name="s" length="2"/>
<list name="e1" extend="$s">3</list>
<numberList name="e2" extend="$s">3</numberList>
<sort name="so">3 1 2</sort>
<list name="e3" extend="$so">7</list>
<shuffle name="sh">3 1 2</shuffle>
<list name="e4" extend="$sh">7</list>
<p name="P"><math>1</math><math>2</math></p>
<collect name="c" from="$P" componentType="math"/>
<list name="e5" extend="$c">7</list>
<repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat>
<list name="e6" extend="$r">7</list>
<point name="Q">(1,2)</point>
<list name="e7" extend="$Q.xs">7</list>
<mathInput name="mi">$e1[1]</mathInput>
`);
            expect(d.diagnostics()).eqls([]);
            const entries = async (name: string) => {
                const values = await d
                    .stateValue(name, "maths")
                    .catch(() => undefined);
                return values
                    ? values.map((m: any) => m.tree)
                    : await d.stateValue(name, "numbers");
            };
            expect(await d.stateValue("e1", "numbers")).eqls([1, 2, 3]);
            expect(await d.stateValue("e2", "numbers")).eqls([1, 2, 3]);
            expect(await entries("e3")).eqls([1, 2, 3, 7]);
            const shuffled = await entries("e4");
            expect([...shuffled.slice(0, 3)].sort()).eqls([1, 2, 3]);
            expect(shuffled[3]).eq(7);
            for (const name of ["e5", "e6", "e7"]) {
                expect(await entries(name), name).eqls([1, 2, 7]);
            }
            // a sequence's entry takes no edit: it snaps back (ACTIONS-1.4)
            await d.setMath("mi", "7");
            expect(await d.stateValue("e1", "numbers")).eqls([1, 2, 3]);
            expect(await d.stateValue("s", "numbers")).eqls([1, 2]);
        },
    );

    it("but a collection's own extend given children is an error suggesting such a list", async () => {
        const d = await load(`
<sequence name="s" length="2"/>
<sequence extend="$s">3</sequence>
<p name="P"><math>1</math></p>
<collect name="c" from="$P" componentType="math"/>
<collect extend="$c"><math>7</math></collect>
`);
        expect(d.errors()).eqls([
            "doenet-e0057: Children written inside an `extend` of a `<sequence>` would be more items, but a `<sequence>` makes its items itself, and an extend shows the same items as `$s`. To make a list of its items and more, write `<list>$s 3</list>`.",
            "doenet-e0057: Children written inside an `extend` of a `<collect>` would be more items, but a `<collect>` makes its items itself, and an extend shows the same items as `$c`. To make a list of its items and more, write `<list>$c …</list>`.",
        ]);
    });
});

describe("A composite written in a value tag is judged as a stand-in (REFERENCES-2.2, #2707 item 5) @group4", () => {
    it(
        "a <line> a <conditionalContent> shows in a <number> is a blank, with a warning naming the slope",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<boolean name="b">true</boolean>
<number name="n"><conditionalContent><case condition="$b"><line through="(0,0) (1,2)"/></case></conditionalContent></number>
<conditionalContent name="cc"><case condition="$b"><line through="(0,0) (1,2)"/></case></conditionalContent>
<number name="s">$cc.slope</number>
`);
            expect(d.diagnostics()).eqls([
                "doenet-w0203: This `<line>`, shown by the `<conditionalContent>`, is read only as a `<math>`, which a `<number>` doesn't take, so it is a blank here. To use its slope, give the `<conditionalContent>` a name and write that name followed by `.slope`.",
            ]);
            expect(await d.stateValue("n", "valueMissing")).eq(true);
            // the form suggested gives what is meant
            expect(await d.stateValue("s", "value")).eq(2);
        },
    );

    it("a <label> a <group> holds, written in a <text>, is its text, as written alone", async () => {
        const d = await load(`
<text name="t"><group><label>hi</label></group></text>
`);
        expect(d.diagnostics()).eqls([]);
        expect(await d.stateValue("t", "value")).eq("hi");
    });
});

describe(
    "A NaN written back to a text is refused (INTERACTION-1.1, #2707 item 6) @group4",
    { tags: principle("INTERACTION-1.1") },
    () => {
        it(
            "through an entry of a <numberList> made from a text input",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<textInput name="ti" prefill="3"/>
<numberList name="nl">$ti 2</numberList>
<mathInput name="mi" bindValueTo="$nl[1]"/>
`);
                await d.setMath("mi", "x");
                expect(await d.stateValue("ti", "value")).eq("3");
                expect(await d.stateValue("nl", "numbers")).eqls([3, 2]);
                // and a number is still written
                await d.setMath("mi", "8");
                expect(await d.stateValue("ti", "value")).eq("8");
                expect(await d.stateValue("nl", "numbers")).eqls([8, 2]);
                expect(d.diagnostics()).eqls([]);
            },
        );

        it(
            "through an entry of a <numberList> written as a <text>",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<numberList name="nl"><text name="t">4</text> 2</numberList>
<mathInput name="mi" bindValueTo="$nl[1]"/>
`);
                await d.setMath("mi", "x");
                expect(await d.stateValue("t", "value")).eq("4");
                expect(await d.stateValue("nl", "numbers")).eqls([4, 2]);
                await d.setMath("mi", "8");
                expect(await d.stateValue("t", "value")).eq("8");
            },
        );
    },
);

describe("An angle (REFERENCES-2.2, VALUES-1.2, #2707 item 7) @group4", () => {
    it(
        "made from a text holding LaTeX without isLatex is what a math made from it is, missing with an info",
        { tags: principle("VALUES-1.2") },
        async () => {
            const d = await load(String.raw`
<text name="t">\frac{\pi}{2}</text>
<angle name="a" extend="$t"/>
<math name="m" extend="$t"/>
<text name="tl" isLatex>\frac{\pi}{2}</text>
<angle name="al" extend="$tl"/>
`);
            expect(d.diagnostics()).eqls([
                "doenet-i0053: A `<angle>` can't be made from `$t` while its text, “\\frac{\\pi}{2}”, can't be read as math, so it is missing until it can. If the text is LaTeX, write `isLatex` on it.",
            ]);
            expect((await d.stateValue("m", "value")).tree).eq("＿");
            expect((await d.stateValue("a", "radians")).tree).eq("＿");
            expect((await d.stateValue("al", "radians")).tree).eqls([
                "/",
                "pi",
                2,
            ]);
        },
    );

    it("its degrees after an edit through its radians have no floating-point error", async () => {
        const d = await load(`
<math name="m">pi/2</math>
<angle name="a" extend="$m"/>
<mathInput name="mi">$a.radians</mathInput>
`);
        expect((await d.stateValue("a", "degrees")).tree).eq(90);
        await d.setMath("mi", "\\pi/3");
        expect((await d.stateValue("a", "degrees")).tree).eq(60);
        // a measure not in terms of π is still converted as a number
        await d.setMath("mi", "1");
        expect((await d.stateValue("a", "degrees")).tree).closeTo(
            180 / Math.PI,
            1e-12,
        );
    });
});
