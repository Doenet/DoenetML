import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import {
    updateBooleanInputValue,
    updateSelectedIndices,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Every property's type is decided from the DoenetML when the document
 * loads (TYPES-1.1, #2568):
 *
 * - a property its component declares a type for has that type, so a tag
 *   made from it (`<point extend="$n.value"/>`), or from what holds it, is
 *   checked at load (TYPES-2.1, REFERENCES-2.2);
 * - the few whose type their component does not declare are typed from
 *   what is written: a `<choiceInput>`'s values, a `<slider>`'s, a
 *   `<tally>`'s categories, an `<animateFromSequence>`'s value;
 * - a `<slider>` and a `<choiceInput>` are values of those types in the
 *   one-type checks of `<sort>`, `<shuffle>` and a repeat's `for`;
 * - a mix of numbers and texts by tag is an error at load in a `<tally>`
 *   and in `<markers>` (TYPES-2.6);
 * - `$g.grid` is not a property (TYPES-2.1).
 *
 * Each error is reported when the document loads, also where the tag is in
 * a case not shown (DIAGNOSTICS-1.1).
 */
describe("Every property's type is decided at load (TYPES-1.1) @group4", () => {
    /** Load `doenetML`, with its errors and warnings as `code: message`. */
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const diagnostics = getDiagnosticsByType(core);
        return {
            core,
            resolvePathToNodeIdx,
            errors: diagnostics.errors.map((e) => `${e.code}: ${e.message}`),
            warnings: diagnostics.warnings.map(
                (w) => `${w.code}: ${w.message}`,
            ),
            infos: diagnostics.infos.map((i) => `${i.code}: ${i.message}`),
            /** The type and text of the component named `name`. */
            async shown(name: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const component =
                    stateVariables[await resolvePathToNodeIdx(name)];
                return {
                    type: component.componentType,
                    text: component.stateValues.text,
                };
            },
        };
    }

    const e0065 = (T: string, source: string, sourceType: string) =>
        `doenet-e0065: A \`<${T}>\` can't be made from \`${source}\`, which gives a \`<${sourceType}>\`. To show it as it is, write \`${source}\`.`;

    it(
        "a property its component declares a type for is checked at load, also in a case not shown",
        { tags: principle("TYPES-2.1", "REFERENCES-2.2", "DIAGNOSTICS-1.1") },
        async () => {
            const d = await load(`
<booleanInput name="b"/>
<number name="n">3</number>
<point name="P">(1,2)</point>
<conditionalContent>
  <case condition="$b"><point extend="$n.value"/></case>
</conditionalContent>
<group name="g">$P.x</group>
<p name="p1"><math extend="$g"/></p>
<p name="p2"><number extend="$P.x"/></p>
`);
            // decided before the case is shown
            expect(d.errors).eqls([e0065("point", "$n.value", "number")]);
            // `$P.x` is a math, as a point declares, held in a group or not
            expect((await d.shown("p1")).text).eq("1");
            expect((await d.shown("p2")).text).eq("1");

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await d.resolvePathToNodeIdx("b"),
                core: d.core,
            });
            expect(getDiagnosticsByType(d.core).errors.length).eq(1);
        },
    );

    it(
        "a choiceInput's values are maths when every choice holds one math, else texts",
        { tags: principle("TYPES-2.1") },
        async () => {
            const d = await load(`
<booleanInput name="b"/>
<choiceInput name="words"><choice>cat</choice><choice>dog</choice></choiceInput>
<choiceInput name="maths" preselectChoice="1"><choice><math>(1,2)</math></choice><choice><m>y</m></choice></choiceInput>
<conditionalContent>
  <case condition="$b">
    <point extend="$words"/>
    <point extend="$words.selectedValues[1]"/>
  </case>
</conditionalContent>
<p name="p1"><point extend="$maths"/></p>
`);
            expect(d.errors).eqls([
                e0065("point", "$words", "text"),
                e0065("point", "$words.selectedValues[1]", "text"),
            ]);
            expect(await d.shown("p1")).eqls({ type: "p", text: "(1, 2)" });
        },
    );

    it(
        "the choices a repeat makes are typed by its value, before there are any (#2594 item 8)",
        { tags: principle("TYPES-2.1", "DIAGNOSTICS-1.1") },
        async () => {
            const d = await load(`
<textList name="tl"/>
<mathList name="ml"/>
<choiceInput name="texts"><repeat for="$tl" valueName="v"><choice>$v</choice></repeat></choiceInput>
<choiceInput name="maths"><repeat for="$ml" valueName="v"><choice>$v</choice></repeat></choiceInput>
<p name="p1"><point extend="$texts"/></p>
<p name="p2"><point extend="$maths"/></p>
`);
            // A text choice is possible, so the point is an error at load, not
            // once the repeat makes one (DIAGNOSTICS-1.1).
            expect(d.errors).eqls([e0065("point", "$texts", "text")]);
            // A math choice gives no value yet: missing, with an info.
            expect(d.infos).eqls([
                "doenet-i0061: `$maths` holds no value now, so this `<point>` is missing until it holds one.",
            ]);
        },
    );

    it(
        "a copy of a choiceInput is typed by the choices it copies and those written in it",
        { tags: principle("TYPES-2.1") },
        async () => {
            const d = await load(`
<choiceInput name="ci"><choice><math>(1,2)</math></choice></choiceInput>
<choiceInput name="ci2" copy="$ci"><choice>dog</choice></choiceInput>
<p name="p1"><point extend="$ci"/></p>
<p name="p2"><point extend="$ci2"/></p>
`);
            expect(d.errors).eqls([e0065("point", "$ci2", "text")]);

            // and so is its value, the text of the choice written in it
            await updateSelectedIndices({
                componentIdx: await d.resolvePathToNodeIdx("ci2"),
                selectedIndices: [2],
                core: d.core,
            });
            const stateVariables = await d.core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await d.resolvePathToNodeIdx("ci2")].stateValues
                    .selectedValues,
            ).eqls(["dog"]);
        },
    );

    it(
        "a choiceInput is typed by the choices it holds, as it reads them",
        { tags: principle("TYPES-2.1") },
        async () => {
            const d = await load(`
<choice name="c">dog</choice>
<choiceInput name="spaced" preselectChoice="1"><choice>
  <math>x</math>
</choice></choiceInput>
<choiceInput name="bare" preselectChoice="1"><choice><math>y</math></choice>$c</choiceInput>
<p name="p1">$spaced</p>
<p name="p2"><point extend="$bare"/></p>
`);
            // A math with space around it is not one math, so the choice is a
            // text, and its value shows (not a blank math).
            expect((await d.shown("p1")).text).eq("\n  x\n");
            // A bare `$c` is whether the choice was submitted, not a choice, so
            // it doesn't make the values texts; it adds no choice, which
            // `w0210` says (#2097).
            expect(d.errors).eqls([]);
            expect(d.warnings.map((w) => w.split(":")[0])).eqls([
                "doenet-w0210",
            ]);
        },
    );

    it(
        "a choiceInput whose choices hold a lorem is a text, as a lorem makes only texts or paragraphs",
        { tags: [...principle("TYPES-2.1"), "internal"] },
        async () => {
            const d = await load(`
<choiceInput name="ci" preselectChoice="1">
  <choice><lorem generateWords="3" /></choice>
  <choice><lorem generateWords="3" /></choice>
</choiceInput>
<p name="p1"><text extend="$ci.selectedValue" name="t" /></p>
<p name="p2"><point extend="$ci.selectedValue" /></p>
`);
            // typed at load, so a tag made from it is checked then
            expect(d.errors).eqls([
                e0065("point", "$ci.selectedValue", "text"),
            ]);
            expect(
                d.core.core._components[await d.resolvePathToNodeIdx("ci")]
                    .doenetAttributes.propertyTypes,
            ).eqls({ selectedValues: "text" });
            expect((await d.shown("t")).type).eq("text");
            expect((await d.shown("t")).text.split(" ").length).eq(3);
        },
    );

    it(
        "a choiceInput of maths whose choice's LaTeX doesn't parse has a blank math for it",
        { tags: [...principle("TYPES-2.1"), "internal"] },
        async () => {
            const d = await load(`
<choiceInput name="ci" preselectChoice="1"><choice><m>\\frac{</m></choice><choice><math>x</math></choice></choiceInput>
<p name="p">$ci</p>
`);
            const stateVariables = await d.core.returnAllStateVariables(
                false,
                true,
            );
            const ci = stateVariables[await d.resolvePathToNodeIdx("ci")];
            expect(ci.stateValues.componentType).eq("math");
            expect(ci.stateValues.selectedValues[0].tree).eq("\uff3f");
            expect((await d.shown("p")).text).eq("\uff3f");
        },
    );

    it(
        "a slider's value is of its type, also before it is shown",
        { tags: principle("TYPES-2.1") },
        async () => {
            const d = await load(`
<booleanInput name="b"/>
<slider name="s" type="text"><text>a</text><text>b</text></slider>
<slider name="n" from="1" to="5"/>
<conditionalContent>
  <case condition="$b"><point extend="$s"/><point extend="$s.value"/></case>
</conditionalContent>
<p name="p1"><point extend="$n.value"/></p>
<p name="p2"><math extend="$n"/></p>
<p name="p3"><textList extend="$s.items"/></p>
`);
            expect(d.errors).eqls([
                e0065("point", "$s", "text"),
                e0065("point", "$s.value", "text"),
                e0065("point", "$n.value", "number"),
            ]);
            expect((await d.shown("p2")).text).eq("1");
            expect((await d.shown("p3")).text).eq("a, b");
        },
    );

    it(
        "an animateFromSequence of letters has a text value",
        { tags: principle("TYPES-2.1") },
        async () => {
            const d = await load(`
<animateFromSequence name="an" type="letters" from="a" to="e"/>
<p name="p1"><text extend="$an.value"/></p>
<p name="p2"><point extend="$an.value"/></p>
`);
            expect((await d.shown("p1")).text).eq("a");
            expect(d.errors).eqls([e0065("point", "$an.value", "text")]);
        },
    );

    it(
        "a tally's categories are of its values' type: numbers, else maths, else texts",
        { tags: [...principle("TYPES-2.1"), "internal"] },
        async () => {
            const d = await load(`
<mathList name="ml"/>
<tally name="numbers"><number>2</number><number>1</number><number>2</number></tally>
<tally name="maths"><math>2</math><math>1</math></tally>
<tally name="pieces">007 008 007</tally>
<tally name="empty">$ml</tally>
<p name="p1">$numbers.categories</p>
<p name="p2">$maths.categories</p>
<p name="p3">$pieces.categories</p>
<p name="p4"><point extend="$numbers.categories[1]"/></p>
<p name="p5"><text extend="$maths.categories[1]"/></p>
<p name="p6"><point extend="$empty.categories[1]"/></p>
`);
            expect((await d.shown("p1")).text).eq("1, 2");
            // A math's category is a math, as the values are (LISTS-2.5: number and
            // math are one type); text pieces with no `type` are maths (TYPES-2.6).
            expect((await d.shown("p2")).text).eq("1, 2");
            expect((await d.shown("p3")).text).eq("7, 8");
            const stateVariables = await d.core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["p2", "p3"]) {
                const p = stateVariables[await d.resolvePathToNodeIdx(name)];
                expect(
                    stateVariables[p.activeChildren[0].componentIdx]
                        .componentType,
                ).eq("mathList");
            }
            expect(
                stateVariables[
                    await d.resolvePathToNodeIdx("maths")
                ].stateValues.categories.map((c: any) => c.toString()),
            ).eqls(["1", "2"]);
            expect(d.errors).eqls([
                e0065("point", "$numbers.categories[1]", "number"),
            ]);
            // A math can be shown as a text; and the categories of a tally of a
            // math list with no values yet (#2594 item 8) are maths, so a
            // `<point>` of one is missing until it is a tuple, not an error.
        },
    );

    it(
        "a mix of numbers and texts is an error at load in a tally and in markers (TYPES-2.6)",
        { tags: principle("TYPES-2.6") },
        async () => {
            const d = await load(`
<p name="p1"><tally><number>1</number><text>a</text></tally></p>
<p name="p2"><tally>1 2 apple</tally></p>
<slider><markers><number>1</number><text>a</text></markers></slider>
`);
            expect(d.errors).eqls([
                "doenet-e0076: `<tally>` takes items of one type, but it has a `<number>` and a `<text>`. Give each type a `<tally>` of its own.",
                "doenet-e0076: `<markers>` takes items of one type, but it has a `<number>` and a `<text>`. Give each type a `<markers>` of its own.",
            ]);
            // Text written in a tally is cut into pieces and typed together: all
            // numbers or all texts, never a mix.
            expect((await d.shown("p2")).text).eq("1, 1, 1");
        },
    );

    it(
        "each component of a group in a tally or markers counts toward the one type (#2606 item 6)",
        { tags: ["internal"] },
        async () => {
            // A tally counts each component a `<group>` holds, so each is one
            // of its items, and a number beside a text, in the group or beside
            // it, is the mix error; a group of numbers beside a number is typed
            // as numbers at load.
            const d = await load(`
<p name="p1"><tally><group><number>1</number><text>a</text></group></tally></p>
<p name="p2"><tally><group><number>1</number><number>2</number></group><text>a</text></tally></p>
<slider><markers><group><number>1</number><text>a</text></group></markers></slider>
<tally name="t"><group><number>1</number><number>2</number></group><number>2</number></tally>
<p name="p3">$t.categories</p>
<p name="p4"><point extend="$t.categories[1]"/></p>
`);
            const mix = (tag: string) =>
                `doenet-e0076: \`<${tag}>\` takes items of one type, but it has a \`<number>\` and a \`<text>\`. Give each type a \`<${tag}>\` of its own.`;
            expect(d.errors).eqls([
                e0065("point", "$t.categories[1]", "number"),
                mix("tally"),
                mix("tally"),
                mix("markers"),
            ]);
            expect((await d.shown("p3")).text).eq("1, 2");
            expect(
                d.core.core._components[await d.resolvePathToNodeIdx("t")]
                    .doenetAttributes.propertyTypes,
            ).eqls({ categories: "number" });
        },
    );

    it(
        "a reference to a slider or a choiceInput is a value of its type in a sort, a shuffle and a repeat's for",
        { tags: principle("TYPES-2.1", "LISTS-2.5", "REPEATS-2.1") },
        async () => {
            const d = await load(`
<choiceInput name="c1" preselectChoice="1"><choice>10</choice></choiceInput>
<slider name="sl" initialValue="3"/>
<slider name="st" type="text"><text>x</text></slider>
<sort name="s1">$c1<number>9</number></sort>
<sort name="s2">$sl<number>2</number></sort>
<shuffle name="s3">$st<text>y</text></shuffle>
<choiceInput name="ci"><choice>x</choice></choiceInput>
<number name="n">1</number>
<repeat for="$ci $n" valueName="v"><p>$v</p></repeat>
`);
            // a choice input is named by its value's type (#2731 item 16)
            expect(d.errors).eqls([
                "doenet-e0076: `<sort>` takes items of one type, but it has a `<text>` and a `<number>`. Give each type a `<sort>` of its own.",
                "doenet-e0081: The `for` of a `<repeat>` holds items of one type, but it has a `<text>` and a `<number>`. Give each type a `<repeat>` of its own.",
            ]);
        },
    );

    it(
        "a graph's grid is not a property (TYPES-2.1)",
        { tags: principle("TYPES-2.1") },
        async () => {
            const d = await load(`
<graph name="g" grid="1 2"/>
<p name="p">$g.grid</p>
`);
            // a property its tag doesn't have: the error at load (DIAGNOSTICS-2.7)
            expect(d.warnings).eqls([]);
            expect(d.errors).eqls([
                "doenet-e0106: `$g.grid` names nothing: a `<graph>` has no property `grid`.",
            ]);
        },
    );

    it(
        "a select whose type names no type is an error at it, and reads the text as math (TYPES-2.5)",
        { tags: principle("TYPES-2.5") },
        async () => {
            const d = await load(`
<select name="s" type="banana" numToSelect="2">x+x y</select>
<p name="p">$s</p>
`);
            // A `type` naming no type is an error at the attribute
            // (`doenet-e0099`, TYPES-2.5), and the select is made as if it
            // weren't written.
            expect(d.errors.map((e) => e.split(":")[0])).eqls([
                "doenet-e0099",
            ]);
            expect(d.warnings).eqls([]);
            // both options are picked, as maths
            expect(["x + x, y", "y, x + x"]).toContain(
                (await d.shown("p")).text,
            );
        },
    );

    it("a select of options, which its type doesn't change, is not reported for it", async () => {
        const d = await load(`
<select name="s" type="banana"><option><math>x+x</math></option></select>
<select name="empty" type="banana"/>
<p name="p">$s</p>
`);
        expect(d.warnings).eqls([]);
        expect((await d.shown("p")).text).eq("x + x");
    });
});
