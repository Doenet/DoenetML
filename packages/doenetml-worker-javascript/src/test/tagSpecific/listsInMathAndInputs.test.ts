import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    submitAnswer,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A math is one value; several values are a `<list>` (D81, #2709 items 2
 * and 3):
 *
 * - a list in a `<math>` outside brackets and function arguments is a type
 *   mismatch (D47, D81 item 5), the blank with `doenet-w0203`, decided at
 *   load from the tag, for every count (TYPE-1, COLL-1); in brackets it is
 *   its items (D82), also inside an operation, and `$$f($l)` takes them as
 *   arguments;
 * - `<mathInput list>`, a literal attribute decided at load, takes a list:
 *   its value is a list of maths (REF-1a), so `$mi[2]` is an item and
 *   `$mi.numItems` counts them, and it binds to a list;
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
        const codes = (type?: string) =>
            core
                .core!.diagnostics.filter(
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
        it(`a list of ${count} in a math outside brackets is a mismatch`, async () => {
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
        });
    }

    it("a list written in the math outside brackets is a mismatch, for every count", async () => {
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
    });

    it("in brackets, as function arguments, by index and in a sum, a list is fine", async () => {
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
    });

    it("a property holding several values and a collection are lists too", async () => {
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
    });

    it("a mathInput list is a list of maths", async () => {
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

        // a mismatch only for `$mi + 1`, decided at load
        expect(codes("warning")).eqls(["doenet-w0203"]);
        expect(codes("info")).eqls([]);
    });

    it("a mathInput list bound to a list writes back the same number of items", async () => {
        const doenetML = `
    <list name="l">3 4</list>
    <mathInput list name="mi">$l</mathInput>
    <mathInput list name="mi2" bindValueTo="$l" />
    <p name="pl">$l</p>
    <p name="pmi">$mi</p>
    `;
        let loaded = await load(doenetML);
        expect(await loaded.text("pmi")).eq("3, 4");

        await loaded.type("mi", "7, 8");
        expect(await loaded.text("pl")).eq("7, 8");
        expect(await loaded.text("pmi")).eq("7, 8");
        expect((await loaded.sv("mi2")).value.tree).eqls(["list", 7, 8]);

        // another number of items is refused for now (#2689), and the input
        // shows the list's items again
        await loaded.type("mi2", "1, 2, 3");
        expect(await loaded.text("pl")).eq("7, 8");
        expect((await loaded.sv("mi2")).value.tree).eqls(["list", 7, 8]);

        // and after a reload
        await loaded.core.saveImmediately();
        loaded = await load(doenetML, loaded.scoreState.state);
        expect(await loaded.text("pl")).eq("7, 8");
        expect(await loaded.text("pmi")).eq("7, 8");
        expect(loaded.codes()).eqls([]);
    });

    it("a mathInput list bound to a list of one item, or to another list input", async () => {
        const { text, tree, type, codes } = await load(`
    <list name="one">5</list>
    <mathInput list name="b">$one</mathInput>
    <p name="po">$one</p>
    <p name="pn">$one.numItems</p>
    <mathInput list name="mi" prefill="1, 2" />
    <mathInput list name="mi2">$mi</mathInput>
    <mathInput list name="mi3" bindValueTo="$mi" />
    `);
        await type("b", "7");
        expect(await text("po")).eq("7");

        // two items are another count, refused: the one item does not
        // become a list of two
        await type("b", "7, 8");
        expect(await text("po")).eq("7");
        expect(await text("pn")).eq("1");
        expect(await tree("b")).eq(7);

        // every item is written back to a list input, not only the last
        await type("mi2", "3, 4");
        expect(await tree("mi")).eqls(["list", 3, 4]);
        await type("mi3", "5, 6");
        expect(await tree("mi")).eqls(["list", 5, 6]);
        expect(await tree("mi2")).eqls(["list", 5, 6]);
        expect(codes()).eqls([]);
    });

    it("a mathInput list keeps what is entered after a reload", async () => {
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
    });

    it("an extend or copy of a mathInput list is one too", async () => {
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
        // the extend is the same input (REF-7); the copy is its own (CPY-1)
        await type("e2", "x, y, z");
        expect(await text("pe")).eq("x, y, z");
        expect(await text("ne")).eq("3");
        expect(await text("pc")).eq("1, 2");
    });

    it("list is literal: a reference there is an error, and false is a plain input", async () => {
        const { codes, sv, type } = await load(`
    <boolean name="b">true</boolean>
    <mathInput list="$b" name="ref" />
    <mathInput list="false" name="plain" />
    `);
        expect(codes("error")).eqls(["doenet-e0090"]);
        await type("plain", "1, 2");
        expect((await sv("plain")).value.tree).eq("＿");
    });

    it("a plain mathInput refuses a list entered, with an info while it is there", async () => {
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
    });

    it("a plain mathInput whose value is a list still refuses another list entered", async () => {
        // A math holding a comma is #2709 item 1 (PR H), so such a value
        // can reach a plain input; the entry is still refused (D81 item 3).
        const { tree, codes, type } = await load(`
    <mathInput name="mi" prefill="1, 2" />
    <math name="m">1, 2</math>
    <mathInput name="bound" bindValueTo="$m" />
    `);
        await type("mi", "3, 4");
        expect(await tree("mi")).eq("＿");
        await type("bound", "3, 4");
        expect(await tree("bound")).eq("＿");
        expect(await tree("m")).eq("＿");
        expect(codes()).eqls(["doenet-i0066", "doenet-i0066"]);
    });

    it("a plain mathInput bound to a list is bound to a blank", async () => {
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
    });

    it("a textInput keeps commas as text", async () => {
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
    });

    it("an answer comparing a list adds a mathInput list", async () => {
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
    });
});
