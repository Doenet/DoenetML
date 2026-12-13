import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { updateValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A `<list>` with no `type` and nothing written in it, written directly as
 * an item of a `<list>` or typed list, takes that list's type (D46 part 1
 * item 16's amendment, #2735), so that ACTIONS-1.4's idiom of appending to a list
 * of references works: through other such lists, math when every list in
 * the chain is so, never through a reference (TYPES-2.1), and not in other
 * surroundings.
 */
describe("an empty <list> takes the type of the list it is in @group3", async () => {
    async function load(doenetML: string, initialState?: string) {
        const created = await createTestCore({ doenetML, initialState });
        const { core, resolvePathToNodeIdx } = created;
        async function component(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)];
        }
        async function textOf(name: string) {
            return (await component(name)).stateValues.text;
        }
        async function typeOf(name: string) {
            return (await component(name)).componentType;
        }
        return {
            ...created,
            component,
            textOf,
            typeOf,
            diagnostics: getDiagnosticsByType(core),
        };
    }

    function codes(records: { code?: string }[]) {
        return records.map((record) => record.code);
    }

    it(
        "an empty <list> among references to texts is a list of texts, also after a reload",
        { tags: principle("LISTS-1.8") },
        async () => {
            const doenetML = `
    <text name="a">x</text><text name="b">y</text>
    <p name="p"><list name="l">$a $b <list name="l2"/></list></p>
    `;
            const { core, typeOf, textOf, diagnostics, scoreState } =
                await load(doenetML);
            expect(await typeOf("l")).eq("textList");
            expect(await typeOf("l2")).eq("textList");
            expect(await textOf("p")).eq("x, y");
            expect(codes(diagnostics.errors)).eqls([]);
            expect(codes(diagnostics.warnings)).eqls([]);

            await core.saveImmediately();
            const reloaded = await load(doenetML, scoreState.state);
            expect(await reloaded.typeOf("l2")).eq("textList");
            expect(await reloaded.textOf("p")).eq("x, y");
        },
    );

    // ACTIONS-1.4's idiom: an `<updateValue>` appends to `$l2`, a list of
    // texts by this rule (ACTIONS-1.4, #2689).
    it(
        "an <updateValue> appends to the empty <list>, live and after a reload (#2689)",
        { tags: principle("LISTS-1.8") },
        async () => {
            const doenetML = `
    <text name="a">x</text><text name="b">y</text>
    <p name="p"><list name="l">$a $b <list name="l2"/></list></p>
    <updateValue name="u" target="$l2" newValue="$l2 z"/>
    `;
            const { core, resolvePathToNodeIdx, textOf, scoreState } =
                await load(doenetML);
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("u"),
                core,
            });
            expect(await textOf("p")).eq("x, y, z");

            await core.saveImmediately();
            const reloaded = await load(doenetML, scoreState.state);
            expect(await reloaded.textOf("p")).eq("x, y, z");
        },
    );

    it(
        "an empty <list> takes the type of a typed list or a <list> with type, also two deep",
        { tags: principle("LISTS-1.8") },
        async () => {
            const { typeOf, textOf, diagnostics } = await load(`
    <p name="p1"><textList name="t">a b <list name="t1"/></textList></p>
    <p name="p2"><numberList name="n">1 2 <list name="n1"><list name="n2"/></list></numberList></p>
    <p name="p3"><booleanList name="b">true <list name="b1"/></booleanList></p>
    <p name="p4"><pointList name="q">(1,2) <list name="q1"><list name="q2"> </list></list></pointList></p>
    <p name="p5"><list name="lt" type="text"><list name="lt1"/></list></p>
    <p name="p6"><list name="lb" type="boolean"><list name="lb1"><list name="lb2"/></list></list></p>
    `);
            expect(await typeOf("t1")).eq("textList");
            expect(await typeOf("n1")).eq("numberList");
            expect(await typeOf("n2")).eq("numberList");
            expect(await typeOf("b1")).eq("booleanList");
            expect(await typeOf("q1")).eq("pointList");
            expect(await typeOf("q2")).eq("pointList");
            expect(await typeOf("lt")).eq("textList");
            expect(await typeOf("lt1")).eq("textList");
            expect(await typeOf("lb")).eq("booleanList");
            expect(await typeOf("lb1")).eq("booleanList");
            expect(await typeOf("lb2")).eq("booleanList");
            expect(await textOf("p1")).eq("a, b");
            expect(await textOf("p2")).eq("1, 2");
            expect(await textOf("p3")).eq("true");
            expect(codes(diagnostics.errors)).eqls([]);
            expect(codes(diagnostics.warnings)).eqls([]);
        },
    );

    it(
        "an empty <list> takes the type of a <list> of texts it is in, also two deep and reached first through a reference",
        { tags: principle("LISTS-1.8") },
        async () => {
            const { typeOf, diagnostics } = await load(`
    <text name="a">x</text>
    <list name="first">$k2</list>
    <list name="k">$a <list name="k1"><list name="k2"/></list></list>
    `);
            expect(await typeOf("k")).eq("textList");
            expect(await typeOf("k1")).eq("textList");
            expect(await typeOf("k2")).eq("textList");
            expect(await typeOf("first")).eq("textList");
            expect(codes(diagnostics.errors)).eqls([]);
            expect(codes(diagnostics.warnings)).eqls([]);
        },
    );

    it(
        "when every list in the chain is empty and untyped, they are lists of maths",
        { tags: principle("LISTS-1.8") },
        async () => {
            const { typeOf, diagnostics } = await load(`
    <list name="m"><list name="m1"/></list>
    <list name="n"><list name="n1"><list name="n2"/></list></list>
    <list name="e"/>
    `);
            for (const name of ["m", "m1", "n", "n1", "n2", "e"]) {
                expect(await typeOf(name)).eq("mathList");
            }
            expect(codes(diagnostics.errors)).eqls([]);
            expect(codes(diagnostics.warnings)).eqls([]);
        },
    );

    it(
        "not through a reference: e0076 suggests writing type on the empty <list>",
        { tags: principle("TYPES-2.1", "LISTS-1.8") },
        async () => {
            const { typeOf, diagnostics } = await load(`
    <text name="a">x</text><text name="b">y</text>
    <list name="l">$a $b $e</list>
    <list name="lt" type="text">$a $e</list>
    <list name="e"/>
    `);
            expect(await typeOf("e")).eq("mathList");
            expect(await typeOf("l")).eq("_error");
            expect(await typeOf("lt")).eq("_error");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0076",
                "doenet-e0076",
            ]);
            expect(diagnostics.errors[0].message).eq(
                '`<list>` takes items of one type, but it has a `<text>` and a `<math>`. Give each type a `<list>` of its own. `$e` is an empty `<list>` with no `type`, so a list of `<math>`s: an empty `<list>` takes the type of a list it is written in, not of one that names it. To give it `<text>`s, write `type="text"` on it.',
            );
            expect(diagnostics.errors[1].message).eq(
                '`<list>` takes items of one type, but it has `type="text"` and a `<math>`. Give each type a `<list>` of its own. `$e` is an empty `<list>` with no `type`, so a list of `<math>`s: an empty `<list>` takes the type of a list it is written in, not of one that names it. To give it `<text>`s, write `type="text"` on it.',
            );
        },
    );

    it(
        "no suggestion for a reference to an empty <list> that took the type of the list it is in",
        { tags: principle("LISTS-1.8") },
        async () => {
            const { typeOf, diagnostics } = await load(`
    <text name="a">x</text>
    <list name="l">$a <list name="l2"/></list>
    <list name="o">$l2 <math>1</math></list>
    `);
            expect(await typeOf("l2")).eq("textList");
            expect(await typeOf("o")).eq("_error");
            expect(codes(diagnostics.errors)).eqls(["doenet-e0076"]);
            expect(diagnostics.errors[0].message).eq(
                "`<list>` takes items of one type, but it has a `<text>` and a `<math>`. Give each type a `<list>` of its own.",
            );
        },
    );

    it(
        "a written type always wins, and a list with content decides by its content",
        { tags: principle("LISTS-1.8") },
        async () => {
            const { typeOf, diagnostics } = await load(`
    <text name="a">x</text>
    <list name="l" type="text"><list name="l1" type="math"/></list>
    <list name="k">$a <list name="k1" type="math"/></list>
    <list name="s">$a <list name="s1"><sequence length="0"/></list></list>
    `);
            expect(await typeOf("l")).eq("_error");
            expect(await typeOf("k")).eq("_error");
            expect(await typeOf("s")).eq("_error");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0076",
                "doenet-e0076",
                "doenet-e0076",
            ]);
            expect(diagnostics.errors[0].message).eq(
                '`<list>` takes items of one type, but it has `type="text"` and a `<math>`. Give each type a `<list>` of its own.',
            );
            expect(diagnostics.errors[1].message).eq(
                "`<list>` takes items of one type, but it has a `<text>` and a `<math>`. Give each type a `<list>` of its own.",
            );
        },
    );

    it(
        "an empty <list> in a list of objects is an empty list of objects, of their type where it is named",
        { tags: principle("LISTS-1.8") },
        async () => {
            const { typeOf, textOf, diagnostics } = await load(`
    <p name="p"><list name="l"><atom symbol="N"/><list name="l1"/></list></p>
    <p name="pa"><list name="a">$l1 <atom symbol="H"/></list></p>
    <list name="m">$l1 <math>1</math></list>
    <sort name="s">$l1 <math>1</math></sort>
    <list name="c"><p>hi</p><list name="c1"/></list>
    <list name="n">$c1 <math>1</math></list>
    `);
            expect(await typeOf("l")).eq("list");
            expect(await typeOf("l1")).eq("list");
            expect(await textOf("p")).eq("N");
            expect(await typeOf("a")).eq("list");
            expect(await textOf("pa")).eq("H");
            expect(await typeOf("m")).eq("_error");
            expect(await typeOf("c1")).eq("list");
            expect(await typeOf("n")).eq("_error");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0076",
                "doenet-e0076",
                "doenet-e0076",
            ]);
            expect(diagnostics.errors[0].message).eq(
                "`<list>` takes items of one type, but it has a `<atom>` and a `<math>`. Give each type a `<list>` of its own.",
            );
            // (the `<list>`s are checked before the `<sort>`)
            expect(diagnostics.errors[1].message).contain(
                "a `<p>` and a `<math>`",
            );
            expect(diagnostics.errors[2].message).eq(
                "`<sort>` takes items of one type, but it has a `<atom>` and a `<math>`. Give each type a `<sort>` of its own.",
            );
            expect(codes(diagnostics.warnings)).eqls([]);
        },
    );

    it(
        "not in other surroundings: a <sort>, a <shuffle>, a <group> in a list, a <math>, a <tally>",
        { tags: principle("LISTS-1.8") },
        async () => {
            const { typeOf, diagnostics } = await load(`
    <text name="a">x</text>
    <sort name="s"><list name="s1"/></sort>
    <math name="m"><list name="m1"/></math>
    <tally name="t"><list name="t1"/></tally>
    <sort name="sa">$a <list name="sa1"/></sort>
    <shuffle name="ha">$a <list name="ha1"/></shuffle>
    <list name="g">$a <group><list/></group></list>
    `);
            expect(await typeOf("s1")).eq("mathList");
            expect(await typeOf("m1")).eq("mathList");
            expect(await typeOf("t1")).eq("mathList");
            // beside a text, still a list of maths: not written directly in a
            // list, so it takes no type from the items around it
            expect(await typeOf("sa1")).eq("mathList");
            expect(await typeOf("ha1")).eq("mathList");
            expect(await typeOf("g")).eq("_error");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0076",
                "doenet-e0076",
                "doenet-e0076",
            ]);
            expect(diagnostics.errors.map((error) => error.message)).eqls([
                "`<list>` takes items of one type, but it has a `<text>` and a `<math>`. Give each type a `<list>` of its own.",
                "`<sort>` takes items of one type, but it has a `<text>` and a `<math>`. Give each type a `<sort>` of its own.",
                "`<shuffle>` takes items of one type, but it has a `<text>` and a `<math>`. Give each type a `<shuffle>` of its own.",
            ]);
        },
    );
});
