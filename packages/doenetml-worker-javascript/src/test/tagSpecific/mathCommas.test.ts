import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import { besideTypedListTagDeprecations } from "../utils/diagnostics";
import { updateMathInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A math is one value (LISTS-1.7, #2709 item 1): a comma outside brackets
 * in any math the author writes is `doenet-e0098` at load, decided from the
 * text (TYPES-2.1). In a list since #2708; here every other place:
 *
 * - a `<math>` anywhere: the error in its place where its parent shows a
 *   child's error (a `<p>`, a section, the document), a blank elsewhere (an
 *   award, a `<when>`, a `<point>`, a `<setup>`), so the rest of that tag
 *   still works (DIAGNOSTICS-2.5); the message suggests a `<list>`;
 * - a math attribute (`prefill`, `x`, `assumptions`, also on a tag made
 *   with `extend`): a blank, naming the attribute, suggesting the fix that
 *   fits it;
 * - what a tag's sugar makes a math of (`<mathInput>1, 2</mathInput>`,
 *   `<function>`, `newValue` for a math target): a blank, naming the tag
 *   (and, for `newValue`, the attribute);
 * - the content of a `<number>`/`<integer>` (one number: a `<list>` in its
 *   place, or the number without a thousands separator), and of a
 *   `<point>`, `<vector>` or `<interval>` and their `coords` (one object:
 *   brackets), placed as a `<math>` is.
 *
 * Commas inside brackets are one value; `<m>`, texts and a `<mathInput
 * list>`'s own content and `prefill` keep theirs.
 */
describe("A comma in an authored math @group3", async () => {
    async function load(doenetML: string, initialState?: any) {
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML, initialState },
        );
        const stateVariables = async () =>
            await core.returnAllStateVariables(false, true);
        async function sv(name: string) {
            return (await stateVariables())[await resolvePathToNodeIdx(name)];
        }
        // the deprecation of each typed list tag written is checked apart
        const diagnostics = () =>
            besideTypedListTagDeprecations(
                core.core!.diagnostics as any[],
                doenetML,
            ).filter((diagnostic: any) => diagnostic.type !== "accessibility");
        const codes = () => diagnostics().map((d: any) => d.code);
        const messages = () => diagnostics().map((d: any) => d.message);
        async function type(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        async function reload() {
            await core.saveImmediately();
            return await load(doenetML, scoreState.state);
        }
        return { core, sv, codes, messages, diagnostics, type, reload };
    }

    it(
        "a math written with a comma outside brackets is an error suggesting a list",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { sv, codes, messages, diagnostics } = await load(`
<p name="p"><math name="m">1, 2</math></p>
<p name="q">rest</p>
`);
            expect(codes()).eqls(["doenet-e0098"]);
            expect(messages()[0]).eq(
                "A `<math>` is one value, so it can't hold several values separated by commas. For several values, write a `<list>`, as `<list>1, 2</list>`; for one value such as a tuple, put it in brackets.",
            );
            expect((diagnostics()[0] as any).position.start.line).eq(2);
            expect((await sv("m")).componentType).eq("_error");
            expect((await sv("q")).stateValues.text).eq("rest");
        },
    );

    it(
        "commas inside brackets are one value, and a reference among the text is opaque",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { sv, codes } = await load(`
<math name="m1">(1, 2)</math>
<math name="m2">[1, 2)</math>
<math name="m3">{1, 2}</math>
<math name="m4">f(1, 2)</math>
<math name="m5">⟨1, 2⟩</math>
<math name="m6" format="latex">\\{1, 2\\}</math>
<math name="m7" format="latex">\\left(1, 2\\right)</math>
<math name="m8" format="latex">\\langle 1, 2 \\rangle</math>
<math name="m9" format="latex">x_{1, 2}</math>
<math name="m10">(1, 2</math>
<math name="a">(1, 2)</math>
<math name="m11">$a</math>
<math name="m12" format="latex">\\int x\\,dx</math>
`);
            expect(codes()).eqls([]);
            // `\,` is a thin space in LaTeX, not a comma
            expect((await sv("m12")).componentType).eq("math");
            for (const name of [
                "m1",
                "m2",
                "m3",
                "m4",
                "m5",
                "m6",
                "m7",
                "m8",
            ]) {
                expect((await sv(name)).componentType, name).eq("math");
                expect((await sv(name)).stateValues.value.tree[0], name).not.eq(
                    "list",
                );
            }
        },
    );

    it(
        "written beside a reference, in LaTeX, or as a thousands separator",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { codes, messages } = await load(`
<math name="a">x</math>
<p><math>$a, 2</math></p>
<p><math format="latex">\\frac{1}{2}, 3</math></p>
<p><math>1,000</math></p>
`);
            expect(codes()).eqls([
                "doenet-e0098",
                "doenet-e0098",
                "doenet-e0098",
            ]);
            expect(messages()[0]).toContain("`<list>$a, 2</list>`");
        },
    );

    it(
        "where its parent can't show the error, the math is a blank and the rest works",
        { tags: principle("DIAGNOSTICS-2.5", "LISTS-1.7") },
        async () => {
            const { sv, codes } = await load(`
<setup><math name="m">1, 2</math><math name="n">3</math></setup>
<p name="p">$m $n</p>
<graph name="g"><point name="P"><math>1, 2</math></point><point name="Q">(3, 4)</point></graph>
<mathInput name="mi"/>
<answer name="ans"><award><when>$mi = <math>1, 2</math></when></award></answer>
`);
            expect(codes()).eqls([
                "doenet-e0098",
                "doenet-e0098",
                "doenet-e0098",
            ]);
            expect((await sv("p")).stateValues.text).eq("＿ 3");
            expect((await sv("g")).componentType).eq("graph");
            expect((await sv("Q")).stateValues.xs.map((x: any) => x.tree)).eqls(
                [3, 4],
            );
            expect((await sv("ans")).componentType).eq("answer");
        },
    );

    it(
        "an attribute holding one math is a blank, naming the attribute and the fix",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { sv, codes, messages } = await load(`
<mathInput name="mi" prefill="1, 2"/>
<point name="P" x="1, 2" y="3"/>
<math name="m" simplify assumptions="x > 0, y < 1">sqrt(x^2)</math>
<math name="m2" extend="$m" assumptions="x > 0, y > 0"/>
<mathInput name="mi2" extend="$mi" prefill="3, 4"/>
`);
            expect(codes()).eqls([
                "doenet-e0098",
                "doenet-e0098",
                "doenet-e0098",
                "doenet-e0098",
                "doenet-e0098",
            ]);
            expect(messages()[0]).eq(
                '`prefill` on a `<mathInput>` is one value, so it can\'t hold several values separated by commas (`prefill="1, 2"`). For an input that takes a list, write `<mathInput list>`.',
            );
            expect(messages()[1]).eq(
                '`x` on a `<point>` is one value, so it can\'t hold several values separated by commas (`x="1, 2"`). Write one value, or put a tuple in brackets, as `(1, 2)`.',
            );
            // the suggestion quotes the assumptions written, joined with `and`
            expect(messages()[2]).eq(
                '`assumptions` on a `<math>` is one value, so it can\'t hold several values separated by commas (`assumptions="x > 0, y < 1"`). To give several, join them with `and`, as `assumptions="x > 0 and y < 1"`.',
            );
            expect(messages()[3]).toContain(
                'as `assumptions="x > 0 and y > 0"`.',
            );
            expect((await sv("mi")).stateValues.value.tree).eq("＿");
            expect((await sv("mi2")).stateValues.value.tree).eq("＿");
            expect((await sv("P")).stateValues.xs[0].tree).eq("＿");
        },
    );

    it(
        "what a tag's sugar makes a math of names the tag",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { sv, codes, messages } = await load(`
<mathInput name="mi">1, 2</mathInput>
<function name="f">x, y</function>
<math name="x">3</math>
<updateValue name="u" target="$x" newValue="1, 2"/>
`);
            expect(codes()).eqls([
                "doenet-e0098",
                "doenet-e0098",
                "doenet-e0098",
            ]);
            expect(messages()[0]).eq(
                "A `<mathInput>` holds one value, so what is written in it can't be several values separated by commas (`1, 2`). For an input that takes a list, write `<mathInput list>`.",
            );
            expect(messages()[1]).toContain("`<list>x, y</list>`");
            expect(messages()[2]).toContain('(`newValue="1, 2"`)');
            expect((await sv("mi")).stateValues.value.tree).eq("＿");
            expect((await sv("x")).stateValues.value.tree).eq(3);
        },
    );

    // ACTIONS-1.4: `newValue` for a list target is a list, not one math
    // The target decides how `newValue` is read (ACTIONS-1.3): a `<mathInput list>`
    // takes what is typed into it (INTERACTION-1.7), a list target's `newValue`
    // is built as a list (ACTIONS-1.4), and a math target's (`$P.xs` too,
    // one tuple) is one math, where a top-level comma is the error
    it(
        "newValue for a list target keeps its commas",
        { tags: [...principle("LISTS-1.7"), "internal"] },
        async () => {
            const { core, sv, codes } = await load(`
<mathInput list name="mi"/>
<updateValue name="u" target="$mi" newValue="4, 5"/>
<point name="P"/>
<updateValue name="v" target="$P.xs" newValue="(1, 2)"/>
<mathList name="l">3</mathList>
<updateValue name="w" target="$l" newValue="1, 2"/>
`);
            expect(codes()).eqls([]);
            for (const name of ["u", "v", "w"]) {
                await core.requestAction({
                    componentIdx: (await sv(name)).componentIdx,
                    actionName: "updateValue",
                    args: {},
                });
            }
            expect((await sv("mi")).stateValues.numItems).eq(2);
            expect((await sv("P")).stateValues.xs.map((x: any) => x.tree)).eqls(
                [1, 2],
            );
            expect(
                (await sv("l")).stateValues.maths.map((x: any) => x.tree),
            ).eqls([1, 2]);
        },
    );

    // A wrapper standing for one `<mathInput list>` (LISTS-2.4, ACTIONS-1.3), and its
    // `value`, is the input: `newValue` is what is typed into it (INTERACTION-1.7),
    // its commas kept (LISTS-1.7), as for `$mi`, live and after a
    // reload. A plain `<mathInput>` through the same wrappers is one math.
    const wrappedInputs = (list: string) => `
<group name="g"><mathInput${list} name="gi"/></group>
<updateValue name="ug" target="$g" newValue="4, 5"/>
<booleanInput name="b" prefill="true"/>
<conditionalContent name="cc"><case condition="$b"><mathInput${list} name="ci"/></case></conditionalContent>
<updateValue name="ucc" target="$cc" newValue="4, 5"/>
<select name="s"><option><mathInput${list} name="si"/></option></select>
<updateValue name="us" target="$s" newValue="4, 5"/>
<repeatForSequence name="r" length="1"><mathInput${list} name="t"/></repeatForSequence>
<updateValue name="ur" target="$r[1].t" newValue="4, 5"/>
<mathInput${list} name="mi"/>
<updateValue name="uv" target="$mi.value" newValue="4, 5"/>
`;
    const wrappedNames: [string, string][] = [
        ["ug", "gi"],
        ["ucc", "ci"],
        ["us", "s.si"],
        ["ur", "r[1].t"],
        ["uv", "mi"],
    ];

    it(
        "newValue for a mathInput list through a wrapper or its value keeps its commas",
        { tags: principle("LISTS-2.4", "LISTS-1.7") },
        async () => {
            const { core, sv, codes, reload } = await load(
                wrappedInputs(" list"),
            );
            expect(codes()).eqls([]);
            for (const [update] of wrappedNames) {
                await core.requestAction({
                    componentIdx: (await sv(update)).componentIdx,
                    actionName: "updateValue",
                    args: {},
                });
            }
            for (const [, input] of wrappedNames) {
                expect((await sv(input)).stateValues.value.tree).eqls([
                    "list",
                    4,
                    5,
                ]);
            }
            const reloaded = await reload();
            expect(reloaded.codes()).eqls([]);
            for (const [, input] of wrappedNames) {
                expect((await reloaded.sv(input)).stateValues.value.tree).eqls([
                    "list",
                    4,
                    5,
                ]);
            }
        },
    );

    it(
        "newValue for a plain mathInput through a wrapper or its value is one math",
        { tags: principle("LISTS-2.4", "LISTS-1.7") },
        async () => {
            const { core, sv, codes } = await load(wrappedInputs(""));
            expect(codes()).eqls(Array(5).fill("doenet-e0098"));
            for (const [update] of wrappedNames) {
                await core.requestAction({
                    componentIdx: (await sv(update)).componentIdx,
                    actionName: "updateValue",
                    args: {},
                });
            }
            for (const [, input] of wrappedNames) {
                expect((await sv(input)).stateValues.value.tree).eq("＿");
            }
        },
    );

    it(
        "newValue for a math target, a point's xs among them, is one math",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { codes, messages } = await load(`
<point name="P"/>
<updateValue target="$P.xs" newValue="1, 2"/>
<math name="m">3</math>
<updateValue target="$m" newValue="1, 2"/>
`);
            expect(codes()).eqls(["doenet-e0098", "doenet-e0098"]);
            expect(messages()[0]).contains("`newValue`");
            expect(messages()[0]).contains("`(1, 2)`");
        },
    );

    // one cause, one diagnostic (DIAGNOSTICS-2.5): the math is the error, and the
    // award comparing it with a plain input isn't also `doenet-w0221`
    it(
        "a math with a comma in an award with a plain input is reported once",
        { tags: principle("DIAGNOSTICS-2.4", "LISTS-1.7") },
        async () => {
            const { codes } = await load(`
<math name="m">1, 2</math>
<answer><mathInput/><award><math>1, 2</math></award></answer>
<answer><mathInput/><award>$m</award></answer>
`);
            expect(codes()).eqls(["doenet-e0098", "doenet-e0098"]);
        },
    );

    it(
        "a mathInput list keeps its own commas; m, text and textList are not maths",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { sv, codes } = await load(`
<mathInput list name="l1" prefill="1, 2"/>
<mathInput list name="l2">3, 4</mathInput>
<m>1, 2</m>
<text name="t">a, b</text>
<textList name="tl">a, b</textList>
<textInput name="ti" prefill="a, b"/>
<math name="x">1</math><math name="y">2</math>
<mathInput list name="l3" bindValueTo="$x, $y"/>
<mathInput name="l4" extend="$l1" prefill="5, 6" bindValueTo="$x, $y"/>
<mathInput list name="l5" copy="$l1" bindValueTo="$x, $y"/>
`);
            // also on a list input made with `extend` or `copy`
            expect(codes()).eqls([]);
            expect((await sv("l3")).stateValues.numItems).eq(2);
            expect((await sv("l1")).stateValues.numItems).eq(2);
            expect((await sv("l2")).stateValues.numItems).eq(2);
            expect((await sv("t")).stateValues.value).eq("a, b");
        },
    );

    it(
        "the error is reported once, in a repeat's template too",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { codes } = await load(`
<repeat for="1 2" valueName="v"><p><math>$v, 1</math></p></repeat>
<repeat for="1 2" valueName="v"><mathInput prefill="$v, 1"/></repeat>
`);
            expect(codes()).eqls(["doenet-e0098", "doenet-e0098"]);
        },
    );

    // F's "found here" (#2733): a `<mathInput list>` bound to a `<math>` of
    // one value wrote a list into it. A math is one value (LISTS-1.7), so several
    // items can't be written there: the input snaps back (INTERACTION-1.7), as an
    // `<updateValue>` of a math given several values can't apply (ACTIONS-1.4).
    it(
        "a mathInput list bound to a math of one value takes one item, never several",
        { tags: principle("INTERACTION-1.7", "LISTS-1.7") },
        async () => {
            const { sv, type } = await load(`
<math name="m">1</math>
<mathInput list name="mi" bindValueTo="$m"/>
<math name="n">1</math>
<mathInput list name="mi2">$n</mathInput>
<mathInput list name="own">1, 2</mathInput>
<math name="x">1</math><math name="y">2</math>
<mathInput list name="two">$x, $y</mathInput>
<mathInput list name="one" prefill="1"/>
<mathInput list name="toList" bindValueTo="$one"/>
<mathInput list name="labeled"><label>L</label>1</mathInput>
<mathInput list name="one2" prefill="1"/>
<mathInput list name="labeledToList"><label>L</label>$one2</mathInput>
`);
            await type("mi", "1, 2");
            expect((await sv("m")).stateValues.value.tree).eq(1);
            expect((await sv("mi")).stateValues.value.tree).eq(1);
            await type("mi", "5");
            expect((await sv("m")).stateValues.value.tree).eq(5);
            await type("mi2", "1, 2");
            expect((await sv("n")).stateValues.value.tree).eq(1);
            // its own content takes any count
            await type("own", "1, 2, 3");
            expect((await sv("own")).stateValues.numItems).eq(3);
            // a label is not content: its own content still
            await type("labeled", "1, 2");
            expect((await sv("labeled")).stateValues.numItems).eq(2);
            // bound to two maths, two items go to them
            await type("two", "3, 4");
            expect((await sv("x")).stateValues.value.tree).eq(3);
            expect((await sv("y")).stateValues.value.tree).eq(4);
            // bound to a list input, it is that list, which takes any count
            await type("toList", "5, 6, 7");
            expect((await sv("one")).stateValues.numItems).eq(3);
            await type("labeledToList", "8, 9");
            expect((await sv("one2")).stateValues.numItems).eq(2);
        },
    );

    // A number is one number (#2748 change 2): its content with a comma is
    // `doenet-e0098`, suggesting a `<list>` in its place, or the number
    // without the comma where it may be a thousands separator
    it(
        "a number or integer written with a comma is an error suggesting a list in its place",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { sv, codes, messages } = await load(`
<p name="p1"><number name="n1">1, 2</number></p>
<p name="p2"><number>1,000</number> <integer>-12,345</integer></p>
<graph><integer name="i">3,4</integer></graph>
<p name="p3"><number name="ok1">(1,2)</number> <number name="ok2">1.5</number></p>
`);
            expect(codes()).eqls([
                "doenet-e0098",
                "doenet-e0098",
                "doenet-e0098",
                "doenet-e0098",
            ]);
            expect(messages()[0]).eq(
                'A `<number>` is one number, so it can\'t hold several values separated by commas (`1, 2`). For several numbers, write a `<list>` in place of the `<number>`, as `<list>1, 2</list>`, or `<list type="number">1, 2</list>`.',
            );
            expect(messages()[1]).toContain(
                "For the number 1000, write it without the comma, as `<number>1000</number>`.",
            );
            expect(messages()[2]).toContain("as `<integer>-12345</integer>`");
            expect(messages()[3]).toContain("`<list>3,4</list>`");
            expect(messages()[3]).not.toContain("without the comma");
            // the error in its place in a `<p>`; a blank in a `<graph>`
            expect((await sv("p1")).stateValues.text).eq("");
            expect((await sv("i")).componentType).eq("integer");
            expect((await sv("i")).stateValues.value).toBeNaN();
            expect((await sv("ok2")).stateValues.value).eq(1.5);
        },
    );

    // A point, a vector and an interval are one object (#2748 change 2):
    // their content or `coords` with a comma outside brackets is
    // `doenet-e0098`, suggesting brackets
    it(
        "a point, vector or interval written with a comma is an error suggesting brackets",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { sv, codes, messages } = await load(`
<graph name="g">
  <point name="P1">1, 2</point>
  <point name="P2" coords="3, 4"/>
  <vector name="v1">1, 2</vector>
  <vector name="v2" head="1, 2"/>
  <point name="P3">(1,2),(3,4)</point>
  <point name="ok1">(1,2)</point>
  <point name="ok2" xs="1 2"/>
  <vector name="ok3">(1,2)</vector>
</graph>
<p name="p"><point>1, 2</point> <interval name="i1">1, 2</interval> <interval name="ok4">[1,2)</interval></p>
<point name="Q">(5,6)</point><point name="Q2" copy="$Q" coords="7, 8"/>
<vector name="w">(1,1)</vector>
<vector name="w2" extend="$w" head="1, 2"/><vector name="w3" copy="$w" tail="3, 4"/>
`);
            // the blank `head`/`tail` beside the other, of two coordinates, is
            // also the vector's dimension mismatch (`doenet-w0008`), as on main
            // the point of one coordinate holding a list was
            expect(codes()).eqls([
                ...Array(10).fill("doenet-e0098"),
                "doenet-w0008",
                "doenet-w0008",
            ]);
            expect(messages()).toContain(
                "A `<point>` holds one value, so what is written in it can't be several values separated by commas (`1, 2`). Write one value, or put a tuple in brackets, as `(1, 2)`.",
            );
            expect(messages()).toContain(
                '`coords` on a `<point>` is one value, so it can\'t hold several values separated by commas (`coords="3, 4"`). Write one value, or put a tuple in brackets, as `(1, 2)`.',
            );
            expect(messages()).toContain(
                "A `<vector>` holds one value, so what is written in it can't be several values separated by commas (`1, 2`). Write one value, or put a tuple in brackets, as `(1, 2)`.",
            );
            expect(
                messages().some((m: string) =>
                    m.startsWith("`head` on a `<vector>`"),
                ),
            ).eq(true);
            expect(
                messages().some((m: string) =>
                    m.startsWith("A `<interval>` holds one value"),
                ),
            ).eq(true);
            // a blank in a `<graph>`, which stays
            expect((await sv("g")).componentType).eq("graph");
            expect(
                (await sv("P1")).stateValues.xs.map((x: any) => x.tree),
            ).eqls(["＿"]);
            // the error in its place in a `<p>`
            expect((await sv("p")).stateValues.text.trim()).eq("[1, 2)");
            // brackets are one value
            expect(
                (await sv("ok1")).stateValues.xs.map((x: any) => x.tree),
            ).eqls([1, 2]);
            expect(
                (await sv("ok2")).stateValues.xs.map((x: any) => x.tree),
            ).eqls([1, 2]);
            expect(
                (await sv("ok3")).stateValues.displacement.map(
                    (x: any) => x.tree,
                ),
            ).eqls([1, 2]);
            expect(
                (await sv("Q2")).stateValues.xs.map((x: any) => x.tree),
            ).eqls(["＿"]);
            // a point attribute on a tag made with `extend` or `copy` too
            expect(messages()).toContain(
                '`tail` on a `<vector>` is one value, so it can\'t hold several values separated by commas (`tail="3, 4"`). Write one value, or put a tuple in brackets, as `(1, 2)`.',
            );
            expect(
                (await sv("w2")).stateValues.head.map((x: any) => x.tree),
            ).eqls(["＿"]);
        },
    );

    // A `<math>` is one value, so an answer reading one in error gets a
    // plain input, also through a bare reference to one shown as the error
    it(
        "a bare reference in an answer to a math or number shown as the error gets a plain input",
        { tags: [...principle("LISTS-1.7"), "internal"] },
        async () => {
            const { sv, codes } = await load(`
<math name="m">1, 2</math>
<number name="n">1, 2</number>
<answer name="a1">$m</answer>
<answer name="a2"><award>$n</award></answer>
`);
            expect(codes()).eqls(["doenet-e0098", "doenet-e0098"]);
            for (const name of ["a1", "a2"]) {
                const answer = await sv(name);
                expect(answer.stateValues.inputChildren.length, name).eq(1);
            }
        },
    );

    // A reference to a point or vector shown as the error is missing
    // (DIAGNOSTICS-2.5, VALUES-1.2): typed as a `<point>`, it would be one at the origin,
    // drawn in a graph
    it(
        "a bare reference to a point or vector shown as the error is a blank, not drawn",
        { tags: [...principle("VALUES-1.2", "LISTS-1.7"), "internal"] },
        async () => {
            const { sv, codes } = await load(`
<p><point name="P">1, 2</point> <vector name="v">1, 2</vector></p>
<p name="q">$P</p>
<graph name="g">$P $v</graph>
`);
            expect(codes()).eqls(["doenet-e0098", "doenet-e0098"]);
            expect((await sv("q")).stateValues.text).eq("＿");
            const graph = await sv("g");
            const children = graph.activeChildren.map(
                (child: any) => child.componentType,
            );
            expect(children).not.toContain("point");
            expect(children).not.toContain("vector");
        },
    );
});
