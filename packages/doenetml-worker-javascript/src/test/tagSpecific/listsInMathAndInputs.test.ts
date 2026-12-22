import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { besideTypedListTagDeprecations } from "../utils/diagnostics";
import {
    submitAnswer,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A math is one value; several values are a `<list>` (LISTS-1.7, #2709 items 2
 * and 3):
 *
 * - a list in a `<math>` outside brackets and function arguments is a type
 *   mismatch (VALUES-1.4, LISTS-1.7), the blank with `doenet-w0203`, decided at
 *   load from the tag, for every count (TYPES-2.1, LISTS-1.3); in brackets it is
 *   its items (LISTS-2.9), also inside an operation, and `$$f($l)` takes them as
 *   arguments;
 * - `<mathInput list>`, a literal attribute decided at load, takes a list:
 *   its value is a list of maths (REFERENCES-1.3), so `$mi[2]` is an item and
 *   `$mi.numItems` counts them, and it binds to a list, written as a whole
 *   (ACTIONS-1.4): any count when the list's entries are its own, the same count
 *   when they come from elsewhere, and none for a `<sequence>`, `<collect>`
 *   or fixed list (the input snaps back, INTERACTION-1.7);
 * - a plain `<mathInput>` refuses a list entered (a comma outside brackets)
 *   as invalid input, with an info (`doenet-i0066`), and one bound to a list
 *   is bound to a blank, with `w0203`; a `<textInput>` keeps commas as text.
 */
describe("A list in a math, and math inputs of one value or a list @group3", async () => {
    async function load(doenetML: string, initialState?: any) {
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
        const text = async (name: string) => (await sv(name)).text;
        const tree = async (name: string) => (await sv(name)).value.tree;
        // the deprecation of each typed list tag written is checked apart
        const codes = (type?: string) =>
            besideTypedListTagDeprecations(
                core.core!.diagnostics as any[],
                doenetML,
            )
                .filter(
                    (diagnostic: any) =>
                        diagnostic.type !== "accessibility" &&
                        (type === undefined || diagnostic.type === type),
                )
                .map((diagnostic: any) => diagnostic.code);
        const messages = (code: string) =>
            core
                .core!.diagnostics.filter(
                    (diagnostic: any) => diagnostic.code === code,
                )
                .map((diagnostic: any) => diagnostic.message);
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
            tree,
            codes,
            messages,
            type,
        };
    }

    for (const [count, items] of [
        ["no items", ""],
        ["one item", "5"],
        ["two items", "3 4"],
    ]) {
        it(
            `a list of ${count} in a math outside brackets is a mismatch`,
            { tags: principle("LISTS-1.3", "TYPES-2.1", "LISTS-1.7") },
            async () => {
                const { tree, codes, messages } = await load(`
    <list name="l">${items}</list>
    <function name="f" variables="a">2a</function>
    <math name="sum">$l + 1</math>
    <math name="bare">$l</math>
    <math name="times">2$l</math>
    <math name="inner">($l + 1)</math>
    `);
                expect(await tree("sum")).eqls(["+", "＿", 1]);
                expect(await tree("bare")).eq("＿");
                expect(await tree("times")).eqls(["*", 2, "＿"]);
                expect(await tree("inner")).eqls(["+", "＿", 1]);
                expect(codes("warning")).eqls(Array(4).fill("doenet-w0203"));
                expect(messages("doenet-w0203")[0]).eq(
                    "`$l` is a list, several values, and a math is one value, so it is a blank here. To use its items, write them in brackets, such as `($l)`, or give them to a function, such as `$$f($l)`; to use one item, write `$l[1]`.",
                );
            },
        );
    }

    it(
        "a list written in the math outside brackets is a mismatch, for every count",
        { tags: principle("LISTS-1.3", "TYPES-2.1", "LISTS-1.7") },
        async () => {
            const { tree, codes, messages } = await load(`
    <math name="one"><sequence length="1" /> + 1</math>
    <math name="none"><sequence length="0" /> + 1</math>
    <math name="between">5<sequence length="0" />1</math>
    <math name="list"><list>3 4</list> + 1</math>
    `);
            expect(await tree("one")).eqls(["+", "＿", 1]);
            expect(await tree("none")).eqls(["+", "＿", 1]);
            expect(await tree("between")).eqls(["*", 5, "＿", 1]);
            expect(await tree("list")).eqls(["+", "＿", 1]);
            expect(codes("warning")).eqls(Array(4).fill("doenet-w0203"));
            expect(messages("doenet-w0203")[0]).eq(
                "This `<sequence>` is a list, several values, and a math is one value, so it is a blank here. To use its items, write it in brackets, as a tuple, or give its items to a function; to use one item, write it outside the `<math>`, give it a name, and write that name followed by `[1]`.",
            );
        },
    );

    it(
        "in brackets, as function arguments, by index and in a sum, a list is fine",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { tree, text, codes, sv } = await load(`
    <list name="l">3 4</list>
    <list name="one">5</list>
    <point name="P" xs="1 2" />
    <function name="f" variables="a b">a + 10b</function>
    <math name="tuple">($l) + 1</math>
    <math name="oneItem">($one) + 1</math>
    <math name="set">{$l, 7}</math>
    <math name="spread">$$f($l)</math>
    <math name="entry">$l[1] + 1</math>
    <math name="property">($P.xs)</math>
    <math name="applied">g($l)</math>
    <point name="Q">($l, 7)</point>
    <p name="sum"><sum>$l</sum></p>
    <p name="product"><product>$l</product></p>
    `);
            expect(await tree("tuple")).eqls(["+", ["tuple", 3, 4], 1]);
            expect(await tree("oneItem")).eqls(["+", 5, 1]);
            expect(await tree("set")).eqls(["set", 3, 4, 7]);
            expect(await tree("spread")).eq(43);
            expect(await tree("entry")).eqls(["+", 3, 1]);
            expect(await tree("property")).eqls(["tuple", 1, 2]);
            expect(await tree("applied")).eqls(["apply", "g", ["tuple", 3, 4]]);
            expect((await sv("Q")).xs.map((x: any) => x.tree)).eqls([3, 4, 7]);
            expect(await text("sum")).eq("7");
            expect(await text("product")).eq("12");
            expect(codes("warning")).eqls([]);
        },
    );

    it(
        "a property holding several values and a collection are lists too",
        { tags: principle("LISTS-1.3", "LISTS-1.7") },
        async () => {
            const { tree, codes } = await load(`
    <point name="P" xs="1 2" />
    <sequence name="s" length="1" />
    <group name="g" hide><math>1</math><math>2</math></group>
    <collect name="c" componentType="math" from="$g" />
    <math name="property">$P.xs + 1</math>
    <math name="sequence">$s + 1</math>
    <math name="collect">$c + 1</math>
    <math name="latex" format="latex">\\frac{$s}{2}</math>
    <math name="latexSet" format="latex">\\{$s\\}</math>
    `);
            for (const name of ["property", "sequence", "collect"]) {
                expect(await tree(name), name).eqls(["+", "＿", 1]);
            }
            expect(await tree("latex")).eqls(["/", "＿", 2]);
            expect(await tree("latexSet")).eqls(["set", 1]);
            expect(codes("warning")).eqls(Array(4).fill("doenet-w0203"));
        },
    );

    it(
        "angle brackets are brackets too, in either spelling",
        { tags: principle("LISTS-1.7") },
        async () => {
            // LISTS-2.9, amended: `⟨$l⟩` and `\langle $l \rangle` hold the items; the
            // values they make are #2722's
            const { codes } = await load(`
    <list name="l">3 4</list>
    <math name="unicode">⟨$l⟩</math>
    <math name="latex" format="latex">\\langle $l \\rangle</math>
    <math name="leftRight" format="latex">\\left\\langle $l \\right\\rangle</math>
    <math name="outside" format="latex">\\langle $l \\rangle + $l</math>
    `);
            // only the list outside the brackets is a mismatch
            expect(codes("warning")).eqls(["doenet-w0203"]);
        },
    );

    it(
        "asList never changes what a list is: in brackets its items are separate entries",
        { tags: principle("LISTS-1.1", "LISTS-1.7") },
        async () => {
            // LISTS-2.9, LISTS-1.1: `asList` says only how a list is shown
            const { tree, text, codes } = await load(`
    <mathList name="l" asList="false">3 4</mathList>
    <function name="f" variables="a b">a - b</function>
    <math name="tuple">(<sequence length="3" asList="false"/>)</math>
    <math name="sum" simplify>sum(<sequence length="3" asList="false"/>)</math>
    <math name="ref">($l)</math>
    <math name="spread">$$f($l)</math>
    <math name="outside">$l + 1</math>
    <math name="writtenOutside"><sequence length="2" asList="false"/> + 1</math>
    <math name="repeatForSequence">(<repeatForSequence length="2" valueName="v" asList="false">$v</repeatForSequence>)</math>
    <p name="shown">$l</p>
    `);
            expect(await tree("tuple")).eqls(["tuple", 1, 2, 3]);
            expect(await tree("sum")).eq(6);
            expect(await tree("ref")).eqls(["tuple", 3, 4]);
            expect(await tree("spread")).eq(-1);
            expect(await tree("repeatForSequence")).eqls(["tuple", 1, 2]);
            // outside brackets, the mismatch, as any list
            expect(await tree("outside")).eqls(["+", "＿", 1]);
            expect(await tree("writtenOutside")).eqls(["+", "＿", 1]);
            expect(codes("warning")).eqls(Array(2).fill("doenet-w0203"));
            // shown outside a math as `asList` says: no commas
            expect(await text("shown")).eq("34");
        },
    );

    it(
        "a mathInput list is a list of maths (LISTS-1.2, DIAGNOSTICS-2.2)",
        { tags: principle("LISTS-1.2", "DIAGNOSTICS-2.2", "LISTS-1.7") },
        async () => {
            const { tree, text, codes, type, sv } = await load(`
    <mathInput list name="mi" />
    <p name="all">$mi</p>
    <p name="second">$mi[2]</p>
    <p name="n">$mi.numItems</p>
    <p name="sum"><sum>$mi</sum></p>
    <math name="tuple">($mi)</math>
    <math name="op">$mi + 1</math>
    <function name="f" variables="a b">a + 10b</function>
    <math name="spread">$$f($mi)</math>
    <list name="l">1 $mi</list>
    <p name="ln">$l.numItems</p>
    `);
            expect(await text("all")).eq("");
            expect(await text("n")).eq("0");
            expect(await tree("op")).eqls(["+", "＿", 1]);
            // the empty list is a blank argument, not a count (DIAGNOSTICS-2.4)
            expect(codes("info")).eqls([]);

            await type("mi", "3, 4");
            expect((await sv("mi")).value.tree).eqls(["list", 3, 4]);
            expect(await text("all")).eq("3, 4");
            expect(await text("second")).eq("4");
            expect(await text("n")).eq("2");
            expect(await text("sum")).eq("7");
            expect(await tree("tuple")).eqls(["tuple", 3, 4]);
            expect(await tree("op")).eqls(["+", "＿", 1]);
            expect(await tree("spread")).eq(43);
            expect(await text("ln")).eq("3");

            // one value, a tuple, is one item
            await type("mi", "(1, 2)");
            expect(await text("n")).eq("1");
            expect(await text("all")).eq("(1, 2)");

            // a mismatch only for `$mi + 1`, decided at load; the one value
            // `(1, 2)` given to a function of two is an info, as the input's
            // value decides the count (DIAGNOSTICS-2.2, #2794)
            expect(codes("warning")).eqls(["doenet-w0203"]);
            expect(codes("info")).eqls(["doenet-w0249"]);
        },
    );

    it(
        "a mathInput list bound to a list of its own entries takes any number of items, kept after a reload",
        { tags: principle("LISTS-1.7") },
        async () => {
            // literal pieces, or none, are the list's own entries (ACTIONS-1.4)
            const doenetML = `
    <list name="l">3 4</list>
    <mathList name="ml">1, 2</mathList>
    <list name="one">5</list>
    <mathList name="none" />
    <mathInput list name="mi">$l</mathInput>
    <mathInput list name="mi2" bindValueTo="$l" />
    <mathInput list name="mml">$ml</mathInput>
    <mathInput list name="mone">$one</mathInput>
    <mathInput list name="mnone" bindValueTo="$none" />
    <p name="pl">$l</p>
    <p name="nl">$l.numItems</p>
    <p name="pml">$ml</p>
    <p name="pone">$one</p>
    <p name="none2">$none[2]</p>
    <p name="nnone">$none.numItems</p>
    `;
            let loaded = await load(doenetML);
            expect(await loaded.text("pl")).eq("3, 4");

            // the same number of items
            await loaded.type("mi", "7, 8");
            expect(await loaded.text("pl")).eq("7, 8");
            expect(await loaded.tree("mi2")).eqls(["list", 7, 8]);

            // more, fewer and none
            await loaded.type("mi2", "1, 2, 3");
            expect(await loaded.text("pl")).eq("1, 2, 3");
            expect(await loaded.text("nl")).eq("3");
            expect(await loaded.tree("mi")).eqls(["list", 1, 2, 3]);
            await loaded.type("mi", "9");
            expect(await loaded.text("pl")).eq("9");
            expect(await loaded.text("nl")).eq("1");
            await loaded.type("mi", "");
            expect(await loaded.text("pl")).eq("");
            expect(await loaded.text("nl")).eq("0");
            await loaded.type("mi", "x, y");
            expect(await loaded.text("pl")).eq("x, y");

            await loaded.type("mml", "a, b, c");
            expect(await loaded.text("pml")).eq("a, b, c");

            // a list of one item becomes two items, not one item holding a list
            await loaded.type("mone", "7, 8");
            expect(await loaded.text("pone")).eq("7, 8");
            expect(await loaded.tree("mone")).eqls(["list", 7, 8]);

            // a list of none takes items
            await loaded.type("mnone", "u, v");
            expect(await loaded.text("none2")).eq("v");
            expect(await loaded.text("nnone")).eq("2");

            // kept through a reload
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.text("pl")).eq("x, y");
            expect(await loaded.text("nl")).eq("2");
            expect(await loaded.tree("mi")).eqls(["list", "x", "y"]);
            expect(await loaded.text("pml")).eq("a, b, c");
            expect(await loaded.text("pone")).eq("7, 8");
            expect(await loaded.text("nnone")).eq("2");
            expect(loaded.codes()).eqls([]);

            // and still takes another count after it
            await loaded.type("mi", "1");
            expect(await loaded.text("pl")).eq("1");
        },
    );

    it(
        "a mathInput list bound to a list whose entries come from elsewhere writes the same number of items, and snaps back for another",
        { tags: principle("INTERACTION-1.7", "LISTS-1.7") },
        async () => {
            // references, a property of several values, a mix of a reference
            // and a literal piece (ACTIONS-1.4); an extend of a list of its own
            // pieces is that list, which takes any count (ACTIONS-1.4, below)
            const doenetML = `
    <math name="a">1</math>
    <math name="b">2</math>
    <list name="refs">$a $b</list>
    <list name="mix">$a 5</list>
    <mathList name="l0">3 4</mathList>
    <mathList name="ext" extend="$l0" />
    <point name="P">(6, 7)</point>
    <mathInput list name="mrefs">$refs</mathInput>
    <mathInput list name="mmix">$mix</mathInput>
    <mathInput list name="mext" bindValueTo="$ext" />
    <mathInput list name="mxs">$P.xs</mathInput>
    <p name="prefs">$refs</p>
    <p name="pmix">$mix</p>
    <p name="pext">$ext</p>
    <p name="pl0">$l0</p>
    <p name="pxs">$P.xs</p>
    `;
            let loaded = await load(doenetML);

            // the same count writes each entry through where it comes from
            await loaded.type("mrefs", "x, y");
            expect(await loaded.text("a")).eq("x");
            expect(await loaded.text("b")).eq("y");
            await loaded.type("mmix", "z, 9");
            expect(await loaded.text("a")).eq("z");
            expect(await loaded.text("pmix")).eq("z, 9");
            await loaded.type("mext", "8, 9");
            expect(await loaded.text("pl0")).eq("8, 9");
            expect(await loaded.text("pext")).eq("8, 9");
            await loaded.type("mxs", "1, 2");
            expect(await loaded.text("pxs")).eq("1, 2");

            // another count snaps back, with no message (INTERACTION-1.7)
            await loaded.type("mrefs", "1, 2, 3");
            expect(await loaded.text("prefs")).eq("z, y");
            expect(await loaded.tree("mrefs")).eqls(["list", "z", "y"]);
            await loaded.type("mmix", "1");
            expect(await loaded.text("pmix")).eq("z, 9");
            expect(await loaded.tree("mmix")).eqls(["list", "z", 9]);
            await loaded.type("mxs", "1, 2, 3");
            expect(await loaded.text("pxs")).eq("1, 2");
            expect(await loaded.tree("mxs")).eqls(["list", 1, 2]);
            expect(loaded.codes()).eqls([]);

            // and after a reload
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.text("prefs")).eq("z, y");
            expect(await loaded.text("pext")).eq("8, 9");
        },
    );

    it(
        "a list whose whole content is one list passes a write as a whole to it (ACTIONS-1.4)",
        { tags: principle("LISTS-1.7") },
        async () => {
            const doenetML = `
    <mathInput list name="mi" prefill="1, 2" />
    <mathList name="wmi">$mi</mathList>
    <mathInput list name="iwmi">$wmi</mathInput>
    <mathList name="ml">1 2</mathList>
    <list name="lml">$ml</list>
    <mathInput list name="ilml">$lml</mathInput>
    <mathList name="ml2">1 2</mathList>
    <list name="ext" extend="$ml2" />
    <mathInput list name="iext">$ext</mathInput>
    <mathList name="ml3">1 2</mathList>
    <list name="a">$ml3</list>
    <list name="nest">$a</list>
    <mathInput list name="inest">$nest</mathInput>
    <sequence name="s" length="2" />
    <list name="ls">$s</list>
    <mathInput list name="ils">$ls</mathInput>
    <group name="g"><math>1</math><math>2</math></group>
    <collect name="c" componentType="math" from="$g" />
    <list name="lc">$c</list>
    <mathInput list name="ilc">$lc</mathInput>
    <mathInput list name="mj" prefill="1, 2" />
    <mathList name="mix">1 $mj</mathList>
    <mathInput list name="imix">$mix</mathInput>
    <p name="pwmi">$wmi</p>
    <p name="pml">$ml</p>
    <p name="plml">$lml</p>
    <integer name="nml">$ml.numItems</integer>
    <p name="pml2">$ml2</p>
    <p name="pext">$ext</p>
    <p name="pml3">$ml3</p>
    <p name="pa">$a</p>
    <p name="pnest">$nest</p>
    <p name="pls">$ls</p>
    <p name="plc">$lc</p>
    <p name="pmix">$mix</p>
    `;
            let loaded = await load(doenetML);

            // a `<mathInput list>` as the list: any count
            await loaded.type("iwmi", "5, 6, 7");
            expect(await loaded.tree("mi")).eqls(["list", 5, 6, 7]);
            expect(await loaded.text("pwmi")).eq("5, 6, 7");
            await loaded.type("iwmi", "8");
            expect(await loaded.tree("mi")).eqls(8);
            expect(await loaded.text("pwmi")).eq("8");

            // a list of its own pieces as the list, through a reference or an
            // extend, and nested: any count, which reaches that list
            await loaded.type("ilml", "3, 4, 5");
            expect(await loaded.text("pml")).eq("3, 4, 5");
            expect(await loaded.text("plml")).eq("3, 4, 5");
            expect((await loaded.sv("nml")).value).eq(3);
            await loaded.type("iext", "6");
            expect(await loaded.text("pml2")).eq("6");
            expect(await loaded.text("pext")).eq("6");
            await loaded.type("inest", "9, 8, 7");
            expect(await loaded.text("pml3")).eq("9, 8, 7");
            expect(await loaded.text("pa")).eq("9, 8, 7");
            expect(await loaded.text("pnest")).eq("9, 8, 7");

            // a `<sequence>` or a `<collect>` as the list takes no write: it
            // snaps back, for every count
            for (const [input, list] of [
                ["ils", "pls"],
                ["ilc", "plc"],
            ]) {
                for (const entry of ["7, 8", "7, 8, 9"]) {
                    await loaded.type(input, entry);
                    expect(await loaded.text(list)).eq("1, 2");
                    expect((await loaded.sv(input)).rawRendererValue).eq(
                        "1, 2",
                    );
                }
            }

            // anything beside the list: the count is fixed, written entry by
            // entry, and another count snaps back
            await loaded.type("imix", "4, 5, 6");
            expect(await loaded.text("pmix")).eq("4, 5, 6");
            expect(await loaded.tree("mj")).eqls(["list", 5, 6]);
            await loaded.type("imix", "4, 5");
            expect(await loaded.text("pmix")).eq("4, 5, 6");
            expect(await loaded.tree("imix")).eqls(["list", 4, 5, 6]);
            expect(loaded.codes()).eqls([]);

            // and after a reload
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.tree("mi")).eqls(8);
            expect(await loaded.text("pwmi")).eq("8");
            expect(await loaded.text("pml")).eq("3, 4, 5");
            expect((await loaded.sv("nml")).value).eq(3);
            expect(await loaded.text("pext")).eq("6");
            expect(await loaded.text("pml3")).eq("9, 8, 7");
            expect(await loaded.text("pnest")).eq("9, 8, 7");
            expect(await loaded.text("pls")).eq("1, 2");
            expect(await loaded.text("pmix")).eq("4, 5, 6");

            // and they still take any count after the reload
            await loaded.type("ilml", "1");
            expect(await loaded.text("pml")).eq("1");
            await loaded.type("iwmi", "1, 2, 3, 4");
            expect(await loaded.tree("mi")).eqls(["list", 1, 2, 3, 4]);
        },
    );

    it(
        "a list whose whole content is one list written in it passes a write as a whole to it (ACTIONS-1.4)",
        { tags: principle("LISTS-1.7") },
        async () => {
            const doenetML = `
    <list name="w"><mathList name="ml">1 2</mathList></list>
    <mathInput list name="iw">$w</mathInput>
    <mathList name="ml2">1 2</mathList>
    <list name="we"><mathList extend="$ml2" /></list>
    <mathInput list name="iwe">$we</mathInput>
    <list name="wn"><list><mathList name="ml3">1 2</mathList></list></list>
    <mathInput list name="iwn">$wn</mathInput>
    <list name="wc" copy="$w" />
    <mathInput list name="iwc">$wc</mathInput>
    <mathInput list name="mj" prefill="1, 2" />
    <list name="wf"><mathList name="mix">1 $mj</mathList></list>
    <mathInput list name="iwf">$wf</mathInput>
    <repeat name="r" for="1 2"><list name="rw"><mathList name="rml">1 2</mathList></list><mathInput list name="riw">$rw</mathInput><p name="rpml">$rml</p></repeat>
    <p name="pml">$ml</p>
    <p name="pml2">$ml2</p>
    <p name="pml3">$ml3</p>
    <p name="pwc">$wc</p>
    <p name="pmix">$mix</p>
    `;
            let loaded = await load(doenetML);

            // written, extended, nested: any count, which reaches that list
            await loaded.type("iw", "5, 6, 7");
            expect(await loaded.text("pml")).eq("5, 6, 7");
            await loaded.type("iwe", "8");
            expect(await loaded.text("pml2")).eq("8");
            await loaded.type("iwn", "3, 4, 5");
            expect(await loaded.text("pml3")).eq("3, 4, 5");
            // a copy has its own list
            await loaded.type("iwc", "9");
            expect(await loaded.text("pwc")).eq("9");
            expect(await loaded.text("pml")).eq("5, 6, 7");
            // in a repeat, each iteration its own
            await loaded.type("r[1].riw", "4, 3, 2");
            expect(await loaded.text("r[1].rpml")).eq("4, 3, 2");
            expect(await loaded.text("r[2].rpml")).eq("1, 2");

            // a list written with other entries keeps its rule: the count is
            // fixed, and another count snaps back
            await loaded.type("iwf", "4, 5");
            expect(await loaded.text("pmix")).eq("1, 1, 2");
            await loaded.type("iwf", "4, 5, 6");
            expect(await loaded.text("pmix")).eq("4, 5, 6");
            expect(await loaded.tree("mj")).eqls(["list", 5, 6]);
            expect(loaded.codes()).eqls([]);

            // and after a reload
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.text("pml")).eq("5, 6, 7");
            expect(await loaded.text("pml2")).eq("8");
            expect(await loaded.text("pml3")).eq("3, 4, 5");
            expect(await loaded.text("pwc")).eq("9");
            expect(await loaded.text("r[1].rpml")).eq("4, 3, 2");
            expect(await loaded.text("pmix")).eq("4, 5, 6");
            await loaded.type("iw", "1");
            expect(await loaded.text("pml")).eq("1");
        },
    );

    it(
        "a list whose whole content shows one list passes a write to the list shown now (ACTIONS-1.4)",
        { tags: principle("LISTS-2.4", "LISTS-1.7") },
        async () => {
            // `<list>$cc</list>` of a `<conditionalContent>` showing one list is
            // that list (CHOICES-1.8, LISTS-2.4): the write goes to the list shown now,
            // whose own rule decides the count; a case showing nothing is no
            // list, so the count is fixed (none), and another snaps back. The
            // same for a one-pick `<select>`, a `<group>` of one list and a
            // `<conditionalContent>` written as the whole content
            const doenetML = `
    <mathInput name="n" prefill="1" />
    <mathList name="m1">1 2</mathList>
    <mathInput list name="mi" prefill="3, 4, 5" />
    <sequence name="s" length="2" />
    <conditionalContent name="cc">
      <case condition="$n=1">$m1</case>
      <case condition="$n=2">$mi</case>
      <case condition="$n=3">$s</case>
    </conditionalContent>
    <list name="w">$cc</list>
    <mathInput list name="iw">$w</mathInput>
    <list name="ww"><conditionalContent><case condition="$n=1"><mathList name="m2">6 7</mathList></case></conditionalContent></list>
    <mathInput list name="iww">$ww</mathInput>
    <select name="sel"><option><mathList name="m3">1 2</mathList></option></select>
    <list name="wsel">$sel</list>
    <mathInput list name="isel">$wsel</mathInput>
    <mathList name="m4">1 2</mathList>
    <group name="g">$m4</group>
    <list name="wg">$g</list>
    <mathInput list name="ig">$wg</mathInput>
    <p name="pw">$w</p>
    <p name="pww">$ww</p>
    <p name="pm1">$m1</p>
    <p name="pmi">$mi</p>
    <p name="pm2">$m2</p>
    <p name="pm3">$m3</p>
    <p name="pm4">$m4</p>
    `;
            let loaded = await load(doenetML);

            // the case shows `m1`: any count, which reaches it
            await loaded.type("iw", "5, 6, 7");
            expect(await loaded.text("pm1")).eq("5, 6, 7");
            expect(await loaded.text("pw")).eq("5, 6, 7");
            // the case shows `mi`: any count, which reaches it
            await loaded.type("n", "2");
            expect(await loaded.text("pw")).eq("3, 4, 5");
            await loaded.type("iw", "8");
            expect(await loaded.text("pmi")).eq("8");
            expect(await loaded.text("pm1")).eq("5, 6, 7");
            // the case shows a sequence: snaps back
            await loaded.type("n", "3");
            await loaded.type("iw", "9, 9, 9");
            expect(await loaded.text("pw")).eq("1, 2");
            expect(await loaded.tree("iw")).eqls(["list", 1, 2]);
            // no case shown: another count snaps back
            await loaded.type("n", "4");
            await loaded.type("iw", "1");
            expect(await loaded.text("pw")).eq("");
            // back to `m1`
            await loaded.type("n", "1");
            expect(await loaded.text("pw")).eq("5, 6, 7");

            // written, a one-pick select, a group of one list
            await loaded.type("iww", "1, 2, 3");
            expect(await loaded.text("pm2")).eq("1, 2, 3");
            await loaded.type("isel", "4");
            expect(await loaded.text("pm3")).eq("4");
            await loaded.type("ig", "3, 2, 1");
            expect(await loaded.text("pm4")).eq("3, 2, 1");
            expect(loaded.codes()).eqls([]);

            // and after a reload, following the case still
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.text("pw")).eq("5, 6, 7");
            expect(await loaded.text("pmi")).eq("8");
            expect(await loaded.text("pm2")).eq("1, 2, 3");
            expect(await loaded.text("pm3")).eq("4");
            expect(await loaded.text("pm4")).eq("3, 2, 1");
            await loaded.type("iw", "2");
            expect(await loaded.text("pm1")).eq("2");
            await loaded.type("n", "2");
            await loaded.type("iw", "6, 6");
            expect(await loaded.text("pmi")).eq("6, 6");
            expect(await loaded.text("pm1")).eq("2");
        },
    );

    it(
        "a list holding a select of two, or a group of several, has its count fixed (CHOICES-1.8, LISTS-1.3, LISTS-2.4)",
        { tags: principle("LISTS-1.3", "LISTS-2.4", "LISTS-1.7") },
        async () => {
            // a `<select numToSelect="2">` is a collection, not a one-shown-thing,
            // and a `<group>` of two lists holds several: the list's entries come
            // from elsewhere, written entry by entry (ACTIONS-1.4), and another
            // count snaps back. A group of one list is that list (LISTS-2.4): a
            // write is passed through to it, which takes any count
            const doenetML = `
    <mathList name="sel"><select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></mathList>
    <mathInput list name="isel">$sel</mathInput>
    <list name="g2"><group><mathList name="a">1 2</mathList><mathList name="b">3</mathList></group></list>
    <mathInput list name="ig2">$g2</mathInput>
    <list name="g1"><group><mathList name="c">1 2</mathList></group></list>
    <mathInput list name="ig1">$g1</mathInput>
    <p name="psel">$sel</p>
    <p name="pa">$a</p>
    <p name="pb">$b</p>
    <p name="pc">$c</p>
    `;
            let loaded = await load(doenetML);
            const picked = await loaded.text("psel");
            expect(picked.split(", ").sort()).eqls(["1", "2"]);

            // another count snaps back
            await loaded.type("isel", "7, 8, 9");
            expect(await loaded.text("psel")).eq(picked);
            expect((await loaded.sv("isel")).rawRendererValue).eq(picked);
            await loaded.type("ig2", "7");
            expect(await loaded.text("pa")).eq("1, 2");
            expect(await loaded.text("pb")).eq("3");
            await loaded.type("ig2", "4, 5, 6, 7");
            expect(await loaded.text("pa")).eq("1, 2");
            expect(await loaded.text("pb")).eq("3");
            // a group of one list passes the write through: any count
            await loaded.type("ig1", "7, 8, 9");
            expect(await loaded.text("pc")).eq("7, 8, 9");
            expect(loaded.codes()).eqls([]);

            // and after a reload
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.text("psel")).eq(picked);
            expect(await loaded.text("pa")).eq("1, 2");
            expect(await loaded.text("pc")).eq("7, 8, 9");
            await loaded.type("isel", "7");
            expect(await loaded.text("psel")).eq(picked);
            await loaded.type("ig2", "1, 2");
            expect(await loaded.text("pa")).eq("1, 2");
            expect(await loaded.text("pb")).eq("3");
            await loaded.type("ig1", "1");
            expect(await loaded.text("pc")).eq("1");
        },
    );

    it(
        "a list with a component written in it has its count fixed, though it shows nothing (ACTIONS-1.4)",
        { tags: principle("LISTS-1.7") },
        async () => {
            // an empty `<group>`, two of them, a `<conditionalContent>` showing
            // nothing or a `<select>` of no options gives the list no entries,
            // but they are written in it: a write changes values, never adds or
            // removes a written component, so another count snaps back. A list
            // of its own text, or of nothing, takes any count (ACTIONS-1.4)
            const doenetML = `
    <mathList name="g1"><group/></mathList>
    <mathInput list name="ig1">$g1</mathInput>
    <mathList name="g2"><group/><group/></mathList>
    <mathInput list name="ig2">$g2</mathInput>
    <boolean name="b">false</boolean>
    <mathList name="cc"><conditionalContent><case condition="$b"><mathList>1 2</mathList></case></conditionalContent></mathList>
    <mathInput list name="icc">$cc</mathInput>
    <mathList name="se"><select/></mathList>
    <mathInput list name="ise">$se</mathInput>
    <mathList name="t">1 2</mathList>
    <mathInput list name="it">$t</mathInput>
    <mathList name="e"/>
    <mathInput list name="ie">$e</mathInput>
    <p name="pg1">$g1</p>
    <p name="pg2">$g2</p>
    <p name="pcc">$cc</p>
    <p name="pse">$se</p>
    <p name="pt">$t</p>
    <p name="pe">$e</p>
    `;
            const fixed = ["g1", "g2", "cc", "se"];
            let loaded = await load(doenetML);
            for (const name of fixed) {
                await loaded.type(`i${name}`, "7, 8, 9");
                expect(await loaded.text(`p${name}`)).eq("");
                expect((await loaded.sv(`i${name}`)).rawRendererValue).eq("");
            }
            await loaded.type("it", "7, 8, 9");
            expect(await loaded.text("pt")).eq("7, 8, 9");
            await loaded.type("ie", "4, 5");
            expect(await loaded.text("pe")).eq("4, 5");

            // and after a reload
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            for (const name of fixed) {
                expect(await loaded.text(`p${name}`)).eq("");
                await loaded.type(`i${name}`, "1");
                expect(await loaded.text(`p${name}`)).eq("");
            }
            expect(await loaded.text("pt")).eq("7, 8, 9");
            expect(await loaded.text("pe")).eq("4, 5");
            await loaded.type("it", "1");
            expect(await loaded.text("pt")).eq("1");
            await loaded.type("ie", "1, 2, 3");
            expect(await loaded.text("pe")).eq("1, 2, 3");
        },
    );

    it(
        "a select written with copy of a one-pick select shows one, as its source does (CHOICES-1.8)",
        { tags: principle("LISTS-1.7") },
        async () => {
            // `<select copy="$s"/>` with no `numToSelect` of its own picks as `s`
            // does, one: an index after it reaches into the pick, a function
            // takes the list it shows as arguments, and a list holding it passes
            // a write through to the list it shows
            const doenetML = `
    <select name="s"><option><mathList name="m">1 2</mathList></option></select>
    <select name="c" copy="$s" />
    <function name="f" variables="a b">a+b</function>
    <p name="pidx">$c[2]</p>
    <math name="fs">$$f($s)</math>
    <math name="fc">$$f($c)</math>
    <list name="w"><select copy="$s" /></list>
    <mathInput list name="iw">$w</mathInput>
    <p name="pw">$w</p>
    <p name="pm">$m</p>
    `;
            let loaded = await load(doenetML);
            expect(await loaded.text("pidx")).eq("2");
            expect(await loaded.tree("fs")).eq(3);
            expect(await loaded.tree("fc")).eq(3);
            expect(loaded.codes()).eqls([]);

            // the copy has its own list: any count, which reaches it
            await loaded.type("iw", "5, 6, 7");
            expect(await loaded.text("pw")).eq("5, 6, 7");
            expect(await loaded.text("pm")).eq("1, 2");

            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.text("pw")).eq("5, 6, 7");
            await loaded.type("iw", "8");
            expect(await loaded.text("pw")).eq("8");
        },
    );

    it(
        "a write through a select reached by a reference follows what the load read it as (CHOICES-1.8, ACTIONS-1.4)",
        { tags: principle("LISTS-1.3", "LISTS-1.7") },
        async () => {
            // a `<select>` whose `numToSelect` is a reference is a collection
            // (LISTS-1.3), though it picks one now: a list holding a reference to
            // it has its count fixed, written entry by entry (ACTIONS-1.4). So is
            // a copy of it with no `numToSelect` of its own, and a group holding
            // a reference to it. A select that picks one by its tag stands for
            // its pick (CHOICES-1.8), so a list holding a reference to it passes the
            // write to the list it shows (ACTIONS-1.4), with any count
            const doenetML = `
    <number name="n">1</number>
    <select name="sel" numToSelect="$n"><option><mathList>1 2</mathList></option></select>
    <list name="w">$sel</list>
    <mathInput list name="iw">$w</mathInput>
    <select name="c" copy="$sel" />
    <list name="wc">$c</list>
    <mathInput list name="iwc">$wc</mathInput>
    <list name="wg"><group>$sel</group></list>
    <mathInput list name="iwg">$wg</mathInput>
    <select name="one"><option><mathList>1 2</mathList></option></select>
    <list name="w1">$one</list>
    <mathInput list name="iw1">$w1</mathInput>
    <select name="lit" numToSelect="1"><option><mathList>1 2</mathList></option></select>
    <list name="w2">$lit</list>
    <mathInput list name="iw2">$w2</mathInput>
    <p name="pw">$w</p>
    <p name="pwc">$wc</p>
    <p name="pwg">$wg</p>
    <p name="pw1">$w1</p>
    <p name="pw2">$w2</p>
    `;
            let loaded = await load(doenetML);
            expect(await loaded.text("pw")).eq("1, 2");

            // another count snaps back
            await loaded.type("iw", "7, 8, 9");
            expect(await loaded.text("pw")).eq("1, 2");
            expect((await loaded.sv("iw")).rawRendererValue).eq("1, 2");
            await loaded.type("iwg", "7");
            expect(await loaded.text("pwg")).eq("1, 2");
            await loaded.type("iwc", "7, 8, 9");
            expect(await loaded.text("pwc")).eq("1, 2");
            // the same count is written entry by entry, through the reference
            await loaded.type("iw", "5, 6");
            expect(await loaded.text("pw")).eq("5, 6");
            expect(await loaded.text("pwg")).eq("5, 6");

            // a select that picks one by its tag takes any count
            await loaded.type("iw1", "7, 8, 9");
            expect(await loaded.text("pw1")).eq("7, 8, 9");
            await loaded.type("iw2", "7, 8, 9");
            expect(await loaded.text("pw2")).eq("7, 8, 9");
            // (the select's variants can't be counted, `numToSelect` being a
            // reference: an info)
            expect(loaded.codes()).eqls(["doenet-i0023"]);

            // and after a reload
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.text("pw")).eq("5, 6");
            await loaded.type("iw", "1");
            expect(await loaded.text("pw")).eq("5, 6");
            expect(await loaded.text("pw1")).eq("7, 8, 9");
            await loaded.type("iw1", "1");
            expect(await loaded.text("pw1")).eq("1");
        },
    );

    it(
        "a group holding one list and a setup is passed a write, as the load reads it (ACTIONS-1.4, LISTS-2.4)",
        { tags: principle("LISTS-2.4", "LISTS-1.7") },
        async () => {
            // a `<setup>`, blank text and a comment aren't counted: the group
            // holds one list and stands for it, so the write goes to that list,
            // which takes any count. Also through a reference to the group, and
            // for the option of a one-pick select
            const doenetML = `
    <list name="gs"><group><mathList name="a">1 2</mathList><setup><number name="k">3</number></setup></group></list>
    <mathInput list name="igs">$gs</mathInput>
    <group name="g"><mathList name="b">1 2</mathList><setup><number name="k2">3</number></setup></group>
    <list name="rg">$g</list>
    <mathInput list name="irg">$rg</mathInput>
    <list name="gc"><group>
        <!-- a comment -->
        <mathList name="d">1 2</mathList>
    </group></list>
    <mathInput list name="igc">$gc</mathInput>
    <list name="so"><select><option><mathList name="e">1 2</mathList><setup><number name="k3">3</number></setup></option></select></list>
    <mathInput list name="iso">$so</mathInput>
    <p name="pa">$a</p>
    <p name="pe">$e</p>
    <p name="pb">$b</p>
    <p name="pd">$d</p>
    `;
            let loaded = await load(doenetML);
            await loaded.type("igs", "7, 8, 9");
            expect(await loaded.text("pa")).eq("7, 8, 9");
            await loaded.type("irg", "4, 5, 6");
            expect(await loaded.text("pb")).eq("4, 5, 6");
            await loaded.type("igc", "3");
            expect(await loaded.text("pd")).eq("3");
            await loaded.type("iso", "5, 6, 7");
            expect(await loaded.text("pe")).eq("5, 6, 7");
            expect(loaded.codes()).eqls([]);

            // and after a reload
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.text("pa")).eq("7, 8, 9");
            expect(await loaded.text("pb")).eq("4, 5, 6");
            expect(await loaded.text("pd")).eq("3");
            expect(await loaded.text("pe")).eq("5, 6, 7");
            await loaded.type("igs", "1");
            expect(await loaded.text("pa")).eq("1");
        },
    );

    it(
        "a mathInput list bound to a sequence, a collect or a fixed list snaps back",
        { tags: principle("INTERACTION-1.7", "LISTS-1.7") },
        async () => {
            const { text, tree, type, codes, sv } = await load(`
    <sequence name="s" length="2" />
    <group name="g"><math>1</math><math>2</math></group>
    <collect name="c" componentType="math" from="$g" />
    <mathList name="f" fixed>3 4</mathList>
    <mathList name="m" maxNumber="2">5 6</mathList>
    <mathInput list name="ms">$s</mathInput>
    <mathInput list name="mc">$c</mathInput>
    <mathInput list name="mf">$f</mathInput>
    <mathInput list name="mm">$m</mathInput>
    <p name="ps">$s</p>
    <p name="pc">$c</p>
    <p name="pf">$f</p>
    <p name="pm">$m</p>
    `);
            for (const [input, list, before] of [
                ["ms", "ps", "1, 2"],
                ["mc", "pc", "1, 2"],
                ["mf", "pf", "3, 4"],
            ]) {
                await type(input, "7, 8");
                expect(await text(list)).eq(before);
                await type(input, "7, 8, 9");
                expect(await text(list)).eq(before);
                expect(await tree(input)).eqls([
                    "list",
                    ...before.split(", ").map(Number),
                ]);
                // the field shows the list again, not what was entered
                expect((await sv(input)).rawRendererValue).eq(before);
            }

            // more items than `maxNumber` would be kept only in part: refused
            await type("mm", "7, 8, 9");
            expect(await text("pm")).eq("5, 6");
            await type("mm", "7");
            expect(await text("pm")).eq("7");
            expect(codes()).eqls([]);
        },
    );

    it(
        "a mathInput list bound to another list input writes back every item",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { tree, type, codes } = await load(`
    <mathInput list name="mi" prefill="1, 2" />
    <mathInput list name="mi2">$mi</mathInput>
    <mathInput list name="mi3" bindValueTo="$mi" />
    `);
            // every item is written back to a list input, not only the last
            await type("mi2", "3, 4");
            expect(await tree("mi")).eqls(["list", 3, 4]);
            await type("mi3", "5, 6");
            expect(await tree("mi")).eqls(["list", 5, 6]);
            expect(await tree("mi2")).eqls(["list", 5, 6]);
            // its items are another input's value, from elsewhere: another
            // count snaps back
            await type("mi2", "1, 2, 3");
            expect(await tree("mi")).eqls(["list", 5, 6]);
            expect(await tree("mi2")).eqls(["list", 5, 6]);
            expect(codes()).eqls([]);
        },
    );

    it(
        "a mathInput list keeps what is entered after a reload",
        { tags: principle("LISTS-1.7") },
        async () => {
            const doenetML = `
    <mathInput list name="mi" />
    <p name="n">$mi.numItems</p>
    `;
            let loaded = await load(doenetML);
            await loaded.type("mi", "x, y, z");
            expect(await loaded.text("n")).eq("3");
            await loaded.core.saveImmediately();
            loaded = await load(doenetML, loaded.scoreState.state);
            expect(await loaded.text("n")).eq("3");
            expect((await loaded.sv("mi")).value.tree).eqls([
                "list",
                "x",
                "y",
                "z",
            ]);
        },
    );

    it(
        "an extend or copy of a mathInput list is one too",
        { tags: principle("REFERENCES-1.9", "COPIES-1.1", "LISTS-1.7") },
        async () => {
            const { text, type } = await load(`
    <mathInput list name="mi" prefill="1, 2" />
    <mathInput name="e" extend="$mi" />
    <mathInput name="c" copy="$mi" />
    <mathInput name="e2" extend="$e" />
    <p name="pe">$e</p>
    <p name="pc">$c</p>
    <p name="ne">$e2.numItems</p>
    `);
            expect(await text("pe")).eq("1, 2");
            expect(await text("pc")).eq("1, 2");
            expect(await text("ne")).eq("2");
            // the extend is the same input (REFERENCES-1.9); the copy is its own (COPIES-1.1)
            await type("e2", "x, y, z");
            expect(await text("pe")).eq("x, y, z");
            expect(await text("ne")).eq("3");
            expect(await text("pc")).eq("1, 2");
        },
    );

    it(
        "list is literal: a reference there is an error, and false is a plain input",
        { tags: principle("TYPES-2.5", "LISTS-1.7") },
        async () => {
            const { codes, sv, type } = await load(`
    <boolean name="b">true</boolean>
    <mathInput list="$b" name="ref" />
    <mathInput list="false" name="plain" />
    `);
            expect(codes("error")).eqls(["doenet-e0090"]);
            await type("plain", "1, 2");
            expect((await sv("plain")).value.tree).eq("＿");
        },
    );

    it(
        "a plain mathInput refuses a list entered, with an info while it is there",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { tree, codes, messages, type } = await load(`
    <mathInput name="mi" />
    <math name="m">$mi + 1</math>
    `);
            await type("mi", "1, 2");
            expect(await tree("mi")).eq("＿");
            expect(await tree("m")).eqls(["+", "＿", 1]);
            expect(codes()).eqls(["doenet-i0066"]);
            expect(messages("doenet-i0066")[0]).eq(
                "What was entered in this `<mathInput>` is a list, items separated by a comma outside brackets, and a `<mathInput>` takes one value, so it is refused. To take a list, write `<mathInput list>`; for one value made of several, such as a point, the reader writes it in brackets, `(1, 2)`.",
            );

            // one value made of several, in brackets, is taken, and the info goes
            await type("mi", "(1, 2)");
            expect(await tree("mi")).eqls(["tuple", 1, 2]);
            expect(codes()).eqls([]);

            await type("mi", "\\{1, 2\\}");
            expect(await tree("mi")).eqls(["set", 1, 2]);
            await type("mi", "[1, 2)");
            expect(await tree("mi")).eqls([
                "interval",
                ["tuple", 1, 2],
                ["tuple", true, false],
            ]);
            expect(codes()).eqls([]);
        },
    );

    it(
        "a math with a comma for a plain mathInput is an error at load, and a list entered is still refused",
        { tags: principle("LISTS-1.7") },
        async () => {
            // A math holding a comma is an error at load (#2709 item 1,
            // `doenet-e0098`): a `prefill` suggesting `<mathInput list>`, a
            // `<math>` suggesting a `<list>`. So the inputs start blank, and a
            // list entered is still refused (LISTS-1.7).
            const { tree, codes, type, messages } = await load(`
    <mathInput name="mi" prefill="1, 2" />
    <p><math name="m">1, 2</math></p>
    <mathInput name="bound" bindValueTo="$m" />
    `);
            expect(codes()).eqls(["doenet-e0098", "doenet-e0098"]);
            expect(messages("doenet-e0098")[0]).eq(
                '`prefill` on a `<mathInput>` is one value, so it can\'t hold several values separated by commas (`prefill="1, 2"`). For an input that takes a list, write `<mathInput list>`.',
            );
            expect(await tree("mi")).eq("＿");
            expect(await tree("bound")).eq("＿");
            await type("mi", "3, 4");
            expect(await tree("mi")).eq("＿");
            await type("bound", "3, 4");
            expect(await tree("bound")).eq("＿");
            expect(codes()).eqls([
                "doenet-e0098",
                "doenet-e0098",
                "doenet-i0066",
                "doenet-i0066",
            ]);
        },
    );

    it(
        "a plain mathInput bound to a list is bound to a blank",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { tree, codes, messages } = await load(`
    <list name="l">3 4</list>
    <mathInput name="mi">$l</mathInput>
    <mathInput name="mi2" bindValueTo="$l" />
    `);
            expect(await tree("mi")).eq("＿");
            expect(await tree("mi2")).eq("＿");
            expect(codes()).eqls(["doenet-w0203", "doenet-w0203"]);
            expect(messages("doenet-w0203")[0]).eq(
                "A `<mathInput>` holds one math, and `$l` is a list, so it is bound to a blank. To edit a list, write `<mathInput list>$l</mathInput>`.",
            );
        },
    );

    it(
        "a textInput keeps commas as text",
        { tags: principle("LISTS-1.7") },
        async () => {
            const { core, resolvePathToNodeIdx, sv, codes } = await load(`
    <textInput name="ti" />
    <text name="t">$ti</text>
    `);
            await updateTextInputValue({
                text: "red, green",
                componentIdx: await resolvePathToNodeIdx("ti"),
                core,
            });
            expect((await sv("t")).value).eq("red, green");
            expect(codes()).eqls([]);
        },
    );

    it(
        "an answer comparing a list adds a mathInput list",
        { tags: [...principle("LISTS-1.7"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx, sv } = await load(`
    <answer name="a"><mathList>1 2</mathList></answer>
    `);
            const input = (await sv("a")).inputChildren[0];
            expect(input.componentType).eq("_mathListInput");
            const inputIdx = input.componentIdx;
            await updateMathInputValue({
                latex: "1, 2",
                componentIdx: inputIdx,
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            expect((await sv("a")).creditAchieved).eq(1);
        },
    );
});
