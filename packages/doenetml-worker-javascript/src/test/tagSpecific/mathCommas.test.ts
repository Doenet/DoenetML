import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { updateMathInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A math is one value (D81 item 1, #2709 item 1): a comma outside brackets
 * in any math the author writes is `doenet-e0098` at load, decided from the
 * text (TYPE-1). In a list since #2708; here every other place:
 *
 * - a `<math>` anywhere: the error in its place where its parent shows a
 *   child's error (a `<p>`, a section, the document), a blank elsewhere (an
 *   award, a `<when>`, a `<point>`, a `<setup>`), so the rest of that tag
 *   still works (DIAG-5); the message suggests a `<list>`;
 * - a math attribute (`prefill`, `x`, `assumptions`, also on a tag made
 *   with `extend`): a blank, naming the attribute, suggesting the fix that
 *   fits it;
 * - what a tag's sugar makes a math of (`<mathInput>1, 2</mathInput>`,
 *   `<function>`, `newValue` for a math target): a blank, naming the tag
 *   (and, for `newValue`, the attribute).
 *
 * Commas inside brackets are one value; `<m>`, texts and a `<mathInput
 * list>`'s own content and `prefill` keep theirs.
 */
describe("A comma in an authored math @group3", async () => {
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = async () =>
            await core.returnAllStateVariables(false, true);
        async function sv(name: string) {
            return (await stateVariables())[await resolvePathToNodeIdx(name)];
        }
        const diagnostics = () =>
            core.core!.diagnostics.filter(
                (diagnostic: any) => diagnostic.type !== "accessibility",
            );
        const codes = () => diagnostics().map((d: any) => d.code);
        const messages = () => diagnostics().map((d: any) => d.message);
        async function type(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        return { core, sv, codes, messages, diagnostics, type };
    }

    it("a math written with a comma outside brackets is an error suggesting a list", async () => {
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
    });

    it("commas inside brackets are one value, and a reference among the text is opaque", async () => {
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
        for (const name of ["m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8"]) {
            expect((await sv(name)).componentType, name).eq("math");
            expect((await sv(name)).stateValues.value.tree[0], name).not.eq(
                "list",
            );
        }
    });

    it("written beside a reference, in LaTeX, or as a thousands separator", async () => {
        const { codes, messages } = await load(`
<math name="a">x</math>
<p><math>$a, 2</math></p>
<p><math format="latex">\\frac{1}{2}, 3</math></p>
<p><math>1,000</math></p>
`);
        expect(codes()).eqls(["doenet-e0098", "doenet-e0098", "doenet-e0098"]);
        expect(messages()[0]).toContain("`<list>$a, 2</list>`");
    });

    it("where its parent can't show the error, the math is a blank and the rest works", async () => {
        const { sv, codes } = await load(`
<setup><math name="m">1, 2</math><math name="n">3</math></setup>
<p name="p">$m $n</p>
<graph name="g"><point name="P"><math>1, 2</math></point><point name="Q">(3, 4)</point></graph>
<mathInput name="mi"/>
<answer name="ans"><award><when>$mi = <math>1, 2</math></when></award></answer>
`);
        expect(codes()).eqls(["doenet-e0098", "doenet-e0098", "doenet-e0098"]);
        expect((await sv("p")).stateValues.text).eq("＿ 3");
        expect((await sv("g")).componentType).eq("graph");
        expect((await sv("Q")).stateValues.xs.map((x: any) => x.tree)).eqls([
            3, 4,
        ]);
        expect((await sv("ans")).componentType).eq("answer");
    });

    it("an attribute holding one math is a blank, naming the attribute and the fix", async () => {
        const { sv, codes, messages } = await load(`
<mathInput name="mi" prefill="1, 2"/>
<point name="P" x="1, 2" y="3"/>
<math name="m" simplify assumptions="x > 0, y > 0">sqrt(x^2)</math>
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
        expect(messages()[2]).toContain(
            "To give several, join them with `and`, as `x > 0 and y > 0`.",
        );
        expect((await sv("mi")).stateValues.value.tree).eq("＿");
        expect((await sv("mi2")).stateValues.value.tree).eq("＿");
        expect((await sv("P")).stateValues.xs[0].tree).eq("＿");
    });

    it("what a tag's sugar makes a math of names the tag", async () => {
        const { sv, codes, messages } = await load(`
<mathInput name="mi">1, 2</mathInput>
<function name="f">x, y</function>
<math name="x">3</math>
<updateValue name="u" target="$x" newValue="1, 2"/>
`);
        expect(codes()).eqls(["doenet-e0098", "doenet-e0098", "doenet-e0098"]);
        expect(messages()[0]).eq(
            "A `<mathInput>` holds one value, so what is written in it can't be several values separated by commas (`1, 2`). For an input that takes a list, write `<mathInput list>`.",
        );
        expect(messages()[1]).toContain("`<list>x, y</list>`");
        expect(messages()[2]).toContain('(`newValue="1, 2"`)');
        expect((await sv("mi")).stateValues.value.tree).eq("＿");
        expect((await sv("x")).stateValues.value.tree).eq(3);
    });

    // D85 item 1: `newValue` for a list target is a list, not one math
    it("newValue for a list target keeps its commas", async () => {
        const { core, sv, codes } = await load(`
<mathInput list name="mi"/>
<updateValue name="u" target="$mi" newValue="4, 5"/>
<point name="P"/>
<updateValue name="v" target="$P.xs" newValue="1, 2"/>
<mathList name="l">3</mathList>
<updateValue target="$l" newValue="1, 2"/>
`);
        expect(codes()).eqls([]);
        for (const name of ["u", "v"]) {
            await core.requestAction({
                componentIdx: (await sv(name)).componentIdx,
                actionName: "updateValue",
                args: {},
            });
        }
        expect((await sv("mi")).stateValues.numItems).eq(2);
        expect((await sv("P")).stateValues.xs.map((x: any) => x.tree)).eqls([
            1, 2,
        ]);
    });

    // one cause, one diagnostic (DIAG-5): the math is the error, and the
    // award comparing it with a plain input isn't also `doenet-w0221`
    it("a math with a comma in an award with a plain input is reported once", async () => {
        const { codes } = await load(`
<math name="m">1, 2</math>
<answer><mathInput/><award><math>1, 2</math></award></answer>
<answer><mathInput/><award>$m</award></answer>
`);
        expect(codes()).eqls(["doenet-e0098", "doenet-e0098"]);
    });

    it("a mathInput list keeps its own commas; m, text and textList are not maths", async () => {
        const { sv, codes } = await load(`
<mathInput list name="l1" prefill="1, 2"/>
<mathInput list name="l2">3, 4</mathInput>
<m>1, 2</m>
<text name="t">a, b</text>
<textList name="tl">a, b</textList>
<textInput name="ti" prefill="a, b"/>
`);
        expect(codes()).eqls([]);
        expect((await sv("l1")).stateValues.numItems).eq(2);
        expect((await sv("l2")).stateValues.numItems).eq(2);
        expect((await sv("t")).stateValues.value).eq("a, b");
    });

    it("the error is reported once, in a repeat's template too", async () => {
        const { codes } = await load(`
<repeat for="1 2" valueName="v"><p><math>$v, 1</math></p></repeat>
<repeat for="1 2" valueName="v"><mathInput prefill="$v, 1"/></repeat>
`);
        expect(codes()).eqls(["doenet-e0098", "doenet-e0098"]);
    });

    // F's "found here" (#2733): a `<mathInput list>` bound to a `<math>` of
    // one value wrote a list into it. A math is one value (D81), so several
    // items can't be written there: the input snaps back (INT-1), as an
    // `<updateValue>` of a math given several values can't apply (D85).
    it("a mathInput list bound to a math of one value takes one item, never several", async () => {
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
    });
});
